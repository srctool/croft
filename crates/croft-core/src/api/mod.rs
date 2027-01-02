// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The plugin API router (L2-4b): one handler per namespace, every call checked first.
//!
//! A call arrives with an [`Origin`] the host stamped (which sprout, in which field, from a view
//! or its sidecar, about which project), never one the sprout wrote. The router refuses what
//! can't be called from a sprout (a method that goes the other way), asks the broker whether the
//! sprout may call at all, and then hands the call to its namespace. `fs` stays with
//! namespaces nobody serves yet answer `-32601`.
//!
//! The in-host namespaces here (`commands`, `projects`, `events`, `settings`, `storage`,
//! `tools`, `jobs`) take no manifest permission: each works on the sprout's own things only
//! (its topics, its settings, its folders, its jobs), and that is enforced in the handler.
//! Whatever must reach a sprout (an event, a changed setting, a cancelled job) leaves as a
//! [`Notice`] for the host to deliver, so the core stays free of windows and processes.

mod ask;
mod b64;
mod commands;
mod companions_api;
mod desktop;
mod events;
mod fields_api;
mod fs;
mod http;
mod images;
mod jobs;
mod live;
mod openers;
mod parts_api;
mod process;
mod projects;
mod providers;
mod secrets;
mod settings;
mod storage;
mod streams;
mod switchers;
mod terminal;
mod tools;
mod ui;
mod workbench;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

use serde_json::{Value, json};
use tokio::sync::broadcast;

use crate::broker::{Broker, Context};
use crate::paths::Paths;
use crate::projects::Project;
use crate::sprouts::Sprouts;

pub use ask::Asker;
pub use desktop::{Desktop, OsDesktop};
pub use jobs::Job;
pub use openers::{Handoff, Picker};
pub use projects::{FolderPicker, ProjectOpener};
pub use providers::Provider;
pub use secrets::{Keychain, MemoryVault, StoreError, Vault};
pub use switchers::Switcher;
pub use ui::{Clipboard, MemoryClipboard, Presenter};

/// What a cache may grow to before the oldest files go (`storage`, FR-40).
pub const CACHE_CAP: u64 = 200 * 1024 * 1024;

/// A JSON-RPC error, with the stable code Croft's errors carry.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct CallError {
    pub code: i32,
    pub message: String,
    pub detail: &'static str,
}

/// Which half of a sprout is calling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Endpoint {
    View,
    Sidecar,
}

/// Who is calling, and about what. The host fills it in from where the call came from.
#[derive(Debug, Clone, Copy)]
pub struct Origin<'a> {
    pub field: &'a str,
    pub sprout: &'a str,
    pub endpoint: Endpoint,
    /// The project the call is about; `None` when no project is open.
    pub project: Option<&'a Project>,
    /// Every project open in the window, the active one included.
    pub open: &'a [Project],
}

/// Where a call moves the focus (`companions.dock`, `companions.openWorkbench`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Focus {
    /// Nowhere: the focus stays.
    None,
    /// To the sprout that was focused before the caller.
    Previous,
    /// To this sprout.
    Sprout(String),
}

/// Something for a sprout (or the shell) that a call or the host caused.
#[derive(Debug, Clone, PartialEq)]
pub enum Notice {
    /// A notification for one sprout in one field: `events.event`, `settings.changed`,
    /// `jobs.cancel`. The shell hands it to the sprout's views and its sidecar.
    Deliver {
        field: String,
        sprout: String,
        method: &'static str,
        params: Value,
        /// The sprout that caused it (the publisher of an event), when one did.
        from: Option<String>,
    },
    /// The jobs in the status area changed; read them with [`Api::jobs`].
    JobsChanged,
    /// A sprout registered a command; read them with [`Api::commands`].
    CommandsChanged,
    /// A sprout reported or lost the items of a switcher; read them with [`Api::switchers`].
    SwitchersChanged { field: String },
    /// A sprout showed or hid its companion (`companions.show`, `companions.hide`): the shell reads
    /// the field's companions again.
    CompanionsChanged { field: String, focus: Focus },
    /// Something for the shell to draw that needs no answer: `notify`, `progress`, `badge` or
    /// `statusItem`, with the call's params.
    Ui {
        field: String,
        sprout: String,
        kind: &'static str,
        params: Value,
    },
}

/// Runs a command that another half of the host or a sprout owns (`commands.execute`).
pub trait Runner: Send + Sync + 'static {
    /// # Errors
    ///
    /// Whatever the owner answers; `-32004` when it can't be reached.
    fn execute(&self, field: &str, owner: &str, id: &str, args: &Value)
    -> Result<Value, CallError>;
}

pub(crate) fn fail(code: i32, detail: &'static str, message: impl Into<String>) -> CallError {
    CallError {
        code,
        message: message.into(),
        detail,
    }
}

pub(crate) fn invalid(detail: &'static str, message: impl Into<String>) -> CallError {
    fail(-32602, detail, message)
}

pub(crate) fn denied(detail: &'static str, message: impl Into<String>) -> CallError {
    fail(-32000, detail, message)
}

pub(crate) fn missing(detail: &'static str, message: impl Into<String>) -> CallError {
    fail(-32002, detail, message)
}

/// A string parameter that must be there and not empty.
pub(crate) fn text<'a>(params: &'a Value, key: &str) -> Result<&'a str, CallError> {
    params
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| invalid("croft-api-call-invalid", format!("`{key}` is missing.")))
}

#[derive(Default)]
pub(crate) struct State {
    /// `(field, command id)` to the sprout that registered it and its title.
    pub commands: BTreeMap<(String, String), (String, String)>,
    /// `(field, sprout)` to the topics it listens to.
    pub subscriptions: BTreeMap<(String, String), BTreeSet<String>>,
    pub jobs: BTreeMap<String, Job>,
    pub next_job: u64,
    /// Running `fs.watch`es, by watch id.
    pub watches: BTreeMap<String, fs::Watch>,
    pub next_watch: u64,
    /// The URLs `fs.streamUrl` handed out, by token.
    pub tokens: BTreeMap<String, fs::StreamToken>,
    /// What a hand-off gave each sprout, by `(field, sprout)`: the addresses and whether it may
    /// write them (ADR-67). Gone when the sprout is turned off or uninstalled.
    pub handed: BTreeMap<(String, String), BTreeMap<String, bool>>,
    /// Open `streams`, by id.
    pub streams: BTreeMap<String, streams::Stream>,
    pub next_stream: u64,
    /// The file tree's selection, per field and project.
    pub selections: BTreeMap<(String, String), Vec<String>>,
    /// Kinds sprouts added to a project, per project.
    pub kinds: BTreeMap<String, BTreeSet<String>>,
    /// What sprouts reported for their switchers, by `(field, sprout, switcher id)`.
    pub switchers: BTreeMap<(String, String, String), switchers::Switcher>,
    /// The commands whose menu item a sprout checked (`commands.setChecked`), by `(field, sprout, command)`.
    pub checked: BTreeSet<(String, String, String)>,
    /// The folders a sprout that needs no project opened, by `(field, sprout)`: hidden projects that
    /// only that sprout sees. The last one is the sprout's active project.
    pub hidden: BTreeMap<(String, String), Vec<crate::projects::Project>>,
}

/// The plugin API of one running Croft.
pub struct Api {
    pub(crate) paths: Paths,
    pub(crate) broker: Arc<Broker>,
    pub(crate) state: Mutex<State>,
    notices: broadcast::Sender<Notice>,
    pub(crate) cache_cap: u64,
    /// The versions the image cache is making (`fs.imageUrl`).
    pub(crate) images: Arc<crate::images::Queue>,
    runner: Mutex<Option<Arc<dyn Runner>>>,
    asker: Mutex<Option<Arc<dyn Asker>>>,
    provider: Mutex<Option<Arc<dyn Provider>>>,
    handoff: Mutex<Option<Arc<dyn Handoff>>>,
    opener: Mutex<Option<Arc<dyn ProjectOpener>>>,
    picker: Mutex<Option<Arc<dyn Picker>>>,
    folder_picker: Mutex<Option<Arc<dyn FolderPicker>>>,
    presenter: Mutex<Option<Arc<dyn Presenter>>>,
    clipboard: Mutex<Option<Arc<dyn Clipboard>>>,
    vault: Mutex<Arc<dyn Vault>>,
    /// Programs, terminals and requests in flight.
    live: Arc<Mutex<live::Live>>,
    desktop: Mutex<Arc<dyn Desktop>>,
    /// Rung when a stream gets data, room or is closed.
    streams_changed: Condvar,
}

impl Api {
    #[must_use]
    pub fn new(paths: Paths, broker: Arc<Broker>) -> Self {
        let (notices, _) = broadcast::channel(256);
        Self {
            paths,
            broker,
            state: Mutex::new(State::default()),
            notices,
            cache_cap: CACHE_CAP,
            images: Arc::new(crate::images::Queue::default()),
            runner: Mutex::new(None),
            asker: Mutex::new(None),
            provider: Mutex::new(None),
            handoff: Mutex::new(None),
            opener: Mutex::new(None),
            picker: Mutex::new(None),
            folder_picker: Mutex::new(None),
            presenter: Mutex::new(None),
            clipboard: Mutex::new(None),
            vault: Mutex::new(Arc::new(Keychain)),
            live: Arc::default(),
            desktop: Mutex::new(Arc::new(OsDesktop)),
            streams_changed: Condvar::new(),
        }
    }

    /// A different cache cap, for tests.
    #[must_use]
    pub const fn with_cache_cap(mut self, bytes: u64) -> Self {
        self.cache_cap = bytes;
        self
    }

    /// Who runs the commands sprouts and the host own.
    pub fn set_runner(&self, runner: Arc<dyn Runner>) {
        *self
            .runner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(runner);
    }

    /// What `fs.delete` and `fs.reveal` ask of the desktop; the OS's by default.
    pub fn set_desktop(&self, desktop: Arc<dyn Desktop>) {
        *self
            .desktop
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = desktop;
    }

    pub(crate) fn runner(&self) -> Option<Arc<dyn Runner>> {
        self.runner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// What the host delivers: events, changed settings, cancelled jobs.
    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<Notice> {
        self.notices.subscribe()
    }

    pub(crate) fn notify(&self, notice: Notice) {
        // Nobody listening is fine: a headless core, or a test.
        let _ = self.notices.send(notice);
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Forgets everything a sprout left in a field: its commands, topics and jobs. The host
    /// calls it when the sprout is turned off, uninstalled or its sidecar is gone.
    pub fn forget(&self, field: &str, sprout: &str) {
        self.openers_forget(field, sprout);
        self.switchers_forget(field, sprout);
        self.checked_forget(field, sprout);
        // The folders it opened itself go with it.
        self.lock()
            .hidden
            .remove(&(field.to_owned(), sprout.to_owned()));
        {
            // What the sprout started stops with it.
            let mut live = self.live();
            live.processes.retain(|_, p| {
                let mine = p.is(field, sprout);
                if mine {
                    p.kill();
                }
                !mine
            });
            live.terminals.retain(|_, t| {
                let mine = t.is(field, sprout);
                if mine {
                    t.kill();
                }
                !mine
            });
            let (f, s) = (field.to_owned(), sprout.to_owned());
            let cancelled: Vec<_> = live
                .requests
                .keys()
                .filter(|(kf, ks, _)| *kf == f && *ks == s)
                .cloned()
                .collect();
            for key in cancelled {
                if let Some(cancel) = live.requests.remove(&key) {
                    let _ = cancel.send(());
                }
            }
        }
        let had_jobs;
        let had_commands;
        {
            let mut state = self.lock();
            state.watches.retain(|_, w| !w.is(field, sprout));
            state.tokens.retain(|_, t| !t.is(sprout));
            state.streams.retain(|_, s| !s.is(field, sprout));
            state
                .subscriptions
                .remove(&(field.to_owned(), sprout.to_owned()));
            let before = state.commands.len();
            state
                .commands
                .retain(|(f, _), (owner, _)| !(f == field && owner == sprout));
            had_commands = state.commands.len() != before;
            let before = state.jobs.len();
            state
                .jobs
                .retain(|_, job| !(job.field == field && job.sprout == sprout));
            had_jobs = state.jobs.len() != before;
        }
        if had_jobs {
            self.notify(Notice::JobsChanged);
        }
        if had_commands {
            self.notify(Notice::CommandsChanged);
        }
    }

    /// Whether the sprout works with no project of Croft's: it says `needsProject = false`. Such a
    /// sprout sees only the folders it opened itself, as hidden projects (one kind of field,
    /// plans/v0.12.md); a sprout whose manifest can't be read is taken to need a project.
    pub(crate) fn is_projectless(&self, sprout: &str) -> bool {
        let sprouts = Sprouts::new(self.paths.clone());
        sprouts
            .get(sprout)
            .and_then(|s| sprouts.manifest(&s))
            .is_ok_and(|m| !crate::dock::needs_project(&m))
    }

    pub(crate) fn live(&self) -> MutexGuard<'_, live::Live> {
        self.live
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Whether the sprout may call at all: it is installed and on in the field, and its
    /// permissions can be read. Every call asks, so no call path exists without a check.
    fn admit(&self, origin: &Origin<'_>, method: &str) -> Result<Vec<Value>, CallError> {
        let permissions = Sprouts::new(self.paths.clone())
            .permissions(origin.field, origin.sprout)
            .map(|parts| {
                parts
                    .into_iter()
                    .map(|(_, value)| value)
                    .collect::<Vec<_>>()
            });
        permissions.map_err(|_| {
            self.broker
                .record_refusal(&self.context(origin, &[]), method);
            // The core's words can name a file on this device; a view never gets them (ADR-58).
            denied(
                "croft-api-call-denied",
                "Croft couldn't check what this sprout may do.",
            )
        })
    }

    pub(crate) fn context<'c>(
        &self,
        origin: &'c Origin<'_>,
        permissions: &'c [Value],
    ) -> Context<'c> {
        Context {
            sprout: origin.sprout,
            field: origin.field,
            project: origin.project.map(|p| p.id.as_str()),
            permissions,
        }
    }

    /// Answers one call from a sprout.
    ///
    /// # Errors
    ///
    /// `-32601` for a method a sprout can't call or nobody serves yet, `-32000` when the
    /// broker or the namespace refuses, `-32602` for parameters that break the contract, and the
    /// namespace's own codes.
    pub fn call(
        &self,
        origin: &Origin<'_>,
        method: &str,
        params: &Value,
    ) -> Result<Value, CallError> {
        self.call_with_id(origin, method, params, None)
    }

    /// [`Self::call`] with the id the caller gave the request, which `http.cancel` names.
    ///
    /// # Errors
    ///
    /// As [`Self::call`].
    pub fn call_with_id(
        &self,
        origin: &Origin<'_>,
        method: &str,
        params: &Value,
        request_id: Option<&str>,
    ) -> Result<Value, CallError> {
        let Some((namespace, _)) = method.split_once('.') else {
            return Err(not_served(method));
        };
        if !SERVED.contains(&method) {
            return Err(not_served(method));
        }
        let permissions = self.admit(origin, method)?;
        // A sprout that needs no project sees none of Croft's: only the folders it opened itself,
        // as hidden projects, and everything that works on a project works on those.
        let general = self.is_projectless(origin.sprout);
        let hidden: Vec<crate::projects::Project> = if general {
            self.lock()
                .hidden
                .get(&(origin.field.to_owned(), origin.sprout.to_owned()))
                .cloned()
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let own = Origin {
            field: origin.field,
            sprout: origin.sprout,
            endpoint: origin.endpoint,
            project: named_in(&hidden, params).or_else(|| hidden.last()),
            open: &hidden,
        };
        let origin = if general { &own } else { origin };
        let result = match namespace {
            "fs" => self.fs(origin, &permissions, method, params),
            "streams" => self.streams(origin, &permissions, method, params),
            "commands" => self.commands(origin, method, params),
            "projects" => self.projects(origin, &permissions, method, params),
            "companions" => self.companions_call(origin, method, params),
            "events" => self.events(origin, method, params),
            "settings" => self.settings(origin, method, params),
            "storage" => self.storage(origin, method),
            "tools" => self.tools(origin, params),
            "fields" => self.fields_call(origin),
            "parts" => self.parts_call(origin),
            "jobs" => self.jobs(origin, method, params),
            "process" => self.process(origin, &permissions, method, params),
            "terminal" => self.terminal(origin, &permissions, method, params),
            "http" => self.http(origin, &permissions, method, params, request_id),
            "secrets" => self.secrets(origin, &permissions, method, params),
            "workbench" => self.workbench(origin, method, params),
            "providers" => self.providers(origin, method, params),
            "switchers" => self.switchers_call(origin, method, params),
            "openers" => self.openers(origin, &permissions, params),
            "ui" => self.ui(origin, &permissions, method, params),
            "clipboard" => self.clipboard_call(origin, &permissions, method, params),
            _ => Err(not_served(method)),
        };
        if result
            .as_ref()
            .is_err_and(|e| e.code == -32000 && !matches!(namespace, "fs" | "streams"))
        {
            self.broker
                .record_refusal(&self.context(origin, &permissions), method);
        }
        result
    }
}

/// The hidden project a call names, if it names one the sprout has open: by the address in `uri`
/// (or the first of `uris`), by `from`, or by `projectId`. A sprout may have several folders open
/// in a general field, and a call on a folder it opened earlier must reach that folder, not only
/// the one opened last.
fn named_in<'a>(
    hidden: &'a [crate::projects::Project],
    params: &Value,
) -> Option<&'a crate::projects::Project> {
    let named = ["uri", "from"]
        .iter()
        .filter_map(|key| params.get(*key).and_then(Value::as_str))
        .chain(
            params
                .get("uris")
                .and_then(Value::as_array)
                .and_then(|list| list.first())
                .and_then(Value::as_str),
        )
        .find_map(|text| text.parse::<crate::address::Address>().ok())
        .map(|address| address.project().to_owned())
        .or_else(|| {
            params
                .get("projectId")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })?;
    hidden.iter().find(|p| p.id == named)
}

pub(crate) fn not_served(method: &str) -> CallError {
    fail(
        -32601,
        "croft-api-call-notServed",
        format!("`{method}` isn't available to a sprout here."),
    )
}

/// The sprout-to-host methods of the namespaces this router serves. A method the schema has
/// the other way round (`lifecycle.saveState`, `jobs.cancel`) is not in the list, so a sprout
/// can't call the host's own half.
const SERVED: &[&str] = &[
    "commands.register",
    "commands.execute",
    "projects.list",
    "projects.active",
    "projects.roots",
    "projects.selection",
    "projects.setSelection",
    "projects.addKind",
    "projects.open",
    "projects.worktrees",
    "projects.close",
    "companions.show",
    "companions.hide",
    "companions.dock",
    "companions.openWorkbench",
    "events.subscribe",
    "events.unsubscribe",
    "events.publish",
    "fs.list",
    "fs.read",
    "fs.write",
    "process.spawn",
    "process.write",
    "process.kill",
    "process.closeStdin",
    "terminal.open",
    "terminal.write",
    "terminal.resize",
    "terminal.close",
    "http.request",
    "http.cancel",
    "secrets.get",
    "secrets.set",
    "secrets.delete",
    "fs.stat",
    "fs.delete",
    "fs.rename",
    "fs.copyTo",
    "fs.watch",
    "fs.unwatch",
    "fs.streamUrl",
    "fs.imageUrl",
    "fs.localPath",
    "fs.reveal",
    "streams.open",
    "streams.write",
    "streams.close",
    "streams.read",
    "settings.get",
    "storage.path",
    "storage.cachePath",
    "storage.usage",
    "tools.ensure",
    "fields.current",
    "parts.list",
    "jobs.start",
    "jobs.update",
    "jobs.finish",
    "workbench.setLayout",
    "workbench.current",
    "providers.call",
    "commands.setChecked",
    "switchers.setItems",
    "switchers.setCurrent",
    "providers.available",
    "providers.extensions",
    "openers.open",
    "ui.notify",
    "ui.quickPick",
    "ui.input",
    "ui.confirm",
    "ui.progress",
    "ui.badge",
    "ui.statusItem",
    "ui.setFullScreen",
    "ui.setTabs",
    "ui.openWindow",
    "ui.resourceMenu",
    "clipboard.write",
    "clipboard.read",
];

/// A project as the schema's `Project` has it.
pub(crate) fn project_json(project: &Project, added: Option<&BTreeSet<String>>) -> Value {
    let mut kinds = project.kinds.clone();
    for kind in added.into_iter().flatten() {
        if !kinds.contains(kind) {
            kinds.push(kind.clone());
        }
    }
    json!({ "id": project.id, "name": project.name, "kinds": kinds })
}
