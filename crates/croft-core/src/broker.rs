// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The permission broker (FR-41, FR-42; Security and Permissions): what a sprout declared ×
//! what the user granted × whether the project is trusted. Every API call is checked here.
//!
//! A call is allowed, denied, or waits for the user's answer to a prompt (H18). Grants kept
//! "always" and trusted projects live in `trust.toml`; denials and the user's answers go to the
//! audit log, which never holds a call's content, a path or a file name.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use croft_protocol::manifest::is_shell_or_interpreter;
use serde_json::{Value, json};
use thiserror::Error;
use tokio::sync::oneshot;
use toml_edit::{Array, ArrayOfTables, DocumentMut, Item, Table, value};

use crate::atomic;
use crate::paths::Paths;

/// The audit log is rotated once, at this size.
const LOG_LIMIT: u64 = 1024 * 1024;

/// File types that run when the OS opens them: they ask every time (ADR-67).
const RUNNABLE: &[&str] = &[
    "apk",
    "app",
    "appimage",
    "applescript",
    "bash",
    "bat",
    "cmd",
    "com",
    "command",
    "cpl",
    "deb",
    "desktop",
    "dmg",
    "exe",
    "fish",
    "hta",
    "jar",
    "js",
    "jse",
    "lnk",
    "msi",
    "pif",
    "pkg",
    "pl",
    "ps1",
    "py",
    "rb",
    "reg",
    "rpm",
    "run",
    "scpt",
    "scr",
    "sh",
    "terminal",
    "tool",
    "url",
    "vbs",
    "workflow",
    "wsf",
    "wsh",
    "zsh",
];

#[derive(Debug, Error)]
pub enum BrokerError {
    #[error("couldn't read or write Croft's list of permissions: {0}")]
    Io(#[from] io::Error),
    #[error("Croft's list of permissions (trust.toml) is damaged: {0}")]
    Damaged(String),
}

impl BrokerError {
    /// The stable error code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Io(_) => "croft-broker-trust-io",
            Self::Damaged(_) => "croft-broker-trust-damaged",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Read,
    Write,
}

/// The grant that "whole computer" access is kept under (`fs = { read = ["computer"] }`): the user
/// accepted it when installing the sprout, and Settings › Permissions can take it back. It
/// belongs to no project.
pub const COMPUTER: &str = "fs.computer";

/// Where a file call goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Project,
    /// The sprout's own storage.
    Storage,
    /// A canonical path outside both.
    Path(PathBuf),
}

/// What a call wants to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    Fs(Access, Target),
    /// `fs.localPath` (ADR-64).
    FsDirect,
    /// `openers.open` with `target: "system"` (ADR-67). `executable`: the file has the OS's
    /// executable bit.
    SystemOpen {
        name: String,
        executable: bool,
    },
    Process(String),
    /// `process.spawn` of a program kept in the sprout's own storage (`process = ["storage"]`).
    ProcessStorage,
    /// `process.spawn` with a `cwdPath` outside the open project: the canonical folder. Always
    /// asks, once per folder, because a sprout names a folder only at run time.
    ProcessCwd(PathBuf),
    /// `projects.open` of a folder that isn't a project of the field yet: the canonical folder.
    /// Asks once per folder: it grants access to a place the sprout was never given.
    ProjectsOpen(PathBuf),
    /// `fs.copyTo`: the canonical destination file in another project. Always asks, every time:
    /// the sprout is given no write access there.
    FsCopy(PathBuf),
    Terminal,
    Network(String),
    Secret(String),
    ClipboardRead,
    ClipboardWrite,
}

impl Request {
    /// The permission's name in the manifest.
    #[must_use]
    pub const fn permission(&self) -> &'static str {
        match self {
            Self::Fs(Access::Read, _) => "fs.read",
            Self::Fs(Access::Write, _) => "fs.write",
            Self::FsDirect => "fs.direct",
            Self::SystemOpen { .. } => "system.open",
            Self::Process(_) | Self::ProcessStorage => "process",
            Self::ProcessCwd(_) => "process.cwd",
            Self::ProjectsOpen(_) => "projects.open",
            Self::FsCopy(_) => "fs.copy",
            Self::Terminal => "terminal",
            Self::Network(_) => "network",
            Self::Secret(_) => "secrets",
            Self::ClipboardRead => "clipboard.read",
            Self::ClipboardWrite => "clipboard.write",
        }
    }

    /// The program or host, which is all the log and a grant ever name.
    fn subject(&self) -> Option<String> {
        match self {
            Self::Process(program) => Some(program.clone()),
            Self::ProcessCwd(folder) | Self::ProjectsOpen(folder) | Self::FsCopy(folder) => {
                Some(folder.display().to_string())
            }
            Self::Network(host) => Some(host.to_ascii_lowercase()),
            _ => None,
        }
    }

    /// The key a run-time grant is kept under.
    #[must_use]
    pub fn grant_key(&self) -> String {
        match self.subject() {
            Some(subject) => format!("{}:{subject}", self.permission()),
            None => self.permission().to_owned(),
        }
    }

    /// Whether the user's "always" never covers it.
    fn asks_every_time(&self) -> bool {
        match self {
            Self::FsCopy(_) => true,
            Self::SystemOpen { name, executable } => {
                // Windows drops trailing dots and spaces from a name before running it.
                let name = name.trim_end_matches(['.', ' ']);
                *executable
                    || name.rsplit_once('.').is_some_and(|(_, extension)| {
                        RUNNABLE.contains(&extension.to_ascii_lowercase().as_str())
                    })
            }
            _ => false,
        }
    }
}

/// Who is calling.
#[derive(Debug, Clone, Copy)]
pub struct Context<'a> {
    pub sprout: &'a str,
    pub field: &'a str,
    /// The project the call is about; `None` when no project is open.
    pub project: Option<&'a str>,
    /// The manifest permissions of the sprout's parts that are on.
    pub permissions: &'a [Value],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// The sprout didn't declare it.
    Undeclared,
    /// The project isn't trusted (or there is none), so nothing runs in it.
    Untrusted,
    /// The user said no.
    Refused,
    /// The permissions couldn't be read, so nothing is allowed.
    Unreadable,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{message}")]
pub struct Denial {
    pub reason: Reason,
    pub message: String,
}

impl Denial {
    /// The JSON-RPC code (FR-41).
    #[must_use]
    pub const fn code(&self) -> i32 {
        -32000
    }

    /// The stable error code.
    #[must_use]
    pub const fn detail(&self) -> &'static str {
        "croft-broker-call-denied"
    }

    fn new(reason: Reason, request: &Request) -> Self {
        let message = match reason {
            Reason::Undeclared => {
                format!("This sprout didn't ask for `{}`.", request.permission())
            }
            Reason::Untrusted => "Trust this folder before a sprout can run programs in it.".into(),
            Reason::Refused => "You didn't allow that.".into(),
            Reason::Unreadable => "Croft couldn't check what this sprout may do.".into(),
        };
        Self { reason, message }
    }
}

/// A question for the user (H18).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
    pub id: u32,
    pub sprout: String,
    pub project: Option<String>,
    pub permission: &'static str,
    /// The program, host or file name.
    pub subject: Option<String>,
    /// Only "once" or "no": an executable or script type.
    pub once_only: bool,
}

#[derive(Debug)]
pub enum Check {
    Allowed,
    Denied(Denial),
    /// Show the prompt; `reply` gets the outcome once [`Broker::answer`] is called.
    Waiting {
        prompt: Prompt,
        reply: oneshot::Receiver<Result<(), Denial>>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Once,
    /// Until Croft quits.
    Session,
    Always,
    No,
}

/// A run-time permission the user chose to keep.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Grant {
    pub sprout: String,
    /// Empty when it was given with no project open.
    pub project: String,
    /// [`Request::grant_key`].
    pub what: String,
}

#[derive(Debug, Default)]
struct Trust {
    projects: BTreeSet<String>,
    grants: BTreeSet<Grant>,
}

struct Pending {
    field: String,
    grant: Grant,
    request: Request,
    reply: oneshot::Sender<Result<(), Denial>>,
}

#[derive(Default)]
struct State {
    session: BTreeSet<Grant>,
    pending: BTreeMap<u32, Pending>,
    next: u32,
}

/// One per process; every API call asks it.
pub struct Broker {
    paths: Paths,
    state: Mutex<State>,
}

/// Whether any part declares `value` in the list at `pointer`.
fn declares(permissions: &[Value], pointer: &str, value: &str) -> bool {
    listed(permissions, pointer).any(|item| item == value)
}

fn listed<'a>(permissions: &'a [Value], pointer: &'a str) -> impl Iterator<Item = &'a str> {
    permissions
        .iter()
        .filter_map(move |p| p.pointer(pointer))
        .filter_map(Value::as_array)
        .flatten()
        .filter_map(Value::as_str)
}

fn flagged(permissions: &[Value], pointer: &str) -> bool {
    permissions
        .iter()
        .any(|p| p.pointer(pointer).and_then(Value::as_bool) == Some(true))
}

/// Whether `path` is below a named scope. `~/` in a scope is the user's home.
fn below_named(permissions: &[Value], pointer: &str, path: &Path) -> bool {
    if path.components().any(|c| c == Component::ParentDir) {
        return false;
    }
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" });
    listed(permissions, pointer)
        .filter(|scope| *scope != "project" && *scope != "storage")
        .any(|scope| {
            let root = match (scope.strip_prefix("~/"), &home) {
                (Some(rest), Some(home)) => Path::new(home).join(rest),
                _ => PathBuf::from(scope),
            };
            root.is_absolute() && path.starts_with(root)
        })
}

/// The rules that need no grant: allowed, denied, or `None` for "only if the user says so".
fn rule(
    context: &Context<'_>,
    request: &Request,
    trusted: bool,
    computer: bool,
) -> Option<Result<(), Reason>> {
    let permissions = context.permissions;
    // Declared, and accepted at install and not taken back since: every folder and disk.
    let everywhere = |pointer: &str| computer && declares(permissions, pointer, "computer");
    let declared = |yes: bool| Some(if yes { Ok(()) } else { Err(Reason::Undeclared) });
    match request {
        Request::Fs(access, target) => {
            let pointer = match access {
                Access::Read => "/fs/read",
                Access::Write => "/fs/write",
            };
            declared(match target {
                Target::Project => declares(permissions, pointer, "project") || everywhere(pointer),
                Target::Storage => declares(permissions, pointer, "storage"),
                Target::Path(path) => below_named(permissions, pointer, path),
            })
        }
        Request::FsDirect => declared(declares(permissions, "/fs/direct", "project")),
        Request::Secret(name) => declared(declares(permissions, "/secrets", name)),
        Request::ClipboardRead => declared(declares(permissions, "/clipboard", "read")),
        Request::ClipboardWrite => declared(declares(permissions, "/clipboard", "write")),
        Request::SystemOpen { .. } => {
            (!flagged(permissions, "/system/open")).then_some(Err(Reason::Undeclared))
        }
        Request::Terminal => match (flagged(permissions, "/terminal"), trusted) {
            (false, _) => Some(Err(Reason::Undeclared)),
            (true, false) => Some(Err(Reason::Untrusted)),
            (true, true) => Some(Ok(())),
        },
        Request::ProcessStorage => {
            // Shown at install and never asked at run time: declared or not.
            if !declares(permissions, "/process", "storage") {
                Some(Err(Reason::Undeclared))
            } else if !trusted {
                Some(Err(Reason::Untrusted))
            } else {
                Some(Ok(()))
            }
        }
        Request::ProcessCwd(_) => {
            // The sprout must be allowed to run programs at all; the folder itself is the
            // user's call, asked once per folder.
            listed(permissions, "/process")
                .next()
                .is_none()
                .then_some(Err(Reason::Undeclared))
        }
        // No declaration: the user's answer is the only rule.
        // With whole-computer access a folder opens with no question; without it, or when it was
        // taken back, the user is asked as before.
        Request::ProjectsOpen(_) => everywhere("/fs/read").then_some(Ok(())),
        Request::FsCopy(_) => None,
        Request::Process(program) => {
            if listed(permissions, "/process").next().is_none() {
                Some(Err(Reason::Undeclared))
            } else if !trusted {
                Some(Err(Reason::Untrusted))
            } else if declares(permissions, "/process", program) {
                Some(Ok(()))
            } else {
                // A shell or interpreter needs the flag shown at install; a prompt can't add it.
                is_shell_or_interpreter(program).then_some(Err(Reason::Undeclared))
            }
        }
        Request::Network(host) => {
            let host = host.to_ascii_lowercase();
            if listed(permissions, "/network")
                .any(|named| named == "*" || named.eq_ignore_ascii_case(&host))
            {
                Some(Ok(()))
            } else if declares(permissions, "/network", "user-approved") {
                matches!(host.as_str(), "localhost" | "127.0.0.1" | "::1" | "[::1]")
                    .then_some(Ok(()))
            } else {
                Some(Err(Reason::Undeclared))
            }
        }
    }
}

impl Broker {
    #[must_use]
    pub fn new(paths: Paths) -> Self {
        Self {
            paths,
            state: Mutex::default(),
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        // The maps stay consistent whatever panicked while holding the lock.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Checks one call. A denial is logged.
    pub fn check(&self, context: &Context<'_>, request: &Request) -> Check {
        let mut state = self.state();
        let Ok((_, trust)) = self.load() else {
            return self.deny(context, request, Reason::Unreadable);
        };
        let trusted = context.project.is_some_and(|p| trust.projects.contains(p));
        let computer = trust.grants.contains(&Grant {
            sprout: context.sprout.to_owned(),
            project: String::new(),
            what: COMPUTER.to_owned(),
        });
        match rule(context, request, trusted, computer) {
            Some(Ok(())) => Check::Allowed,
            Some(Err(reason)) => self.deny(context, request, reason),
            None => {
                let grant = Grant {
                    sprout: context.sprout.to_owned(),
                    project: context.project.unwrap_or_default().to_owned(),
                    what: request.grant_key(),
                };
                let once_only = request.asks_every_time();
                if !once_only && (state.session.contains(&grant) || trust.grants.contains(&grant)) {
                    return Check::Allowed;
                }
                state.next = state.next.wrapping_add(1);
                let id = state.next;
                let (reply, receiver) = oneshot::channel();
                let prompt = Prompt {
                    id,
                    sprout: context.sprout.to_owned(),
                    project: context.project.map(str::to_owned),
                    permission: request.permission(),
                    subject: match request {
                        Request::SystemOpen { name, .. } => Some(name.clone()),
                        _ => request.subject(),
                    },
                    once_only,
                };
                state.pending.insert(
                    id,
                    Pending {
                        field: context.field.to_owned(),
                        grant,
                        request: request.clone(),
                        reply,
                    },
                );
                Check::Waiting {
                    prompt,
                    reply: receiver,
                }
            }
        }
    }

    fn deny(&self, context: &Context<'_>, request: &Request, reason: Reason) -> Check {
        let outcome = match reason {
            Reason::Undeclared => "denied-undeclared",
            Reason::Untrusted => "denied-untrusted",
            Reason::Refused => "refused",
            Reason::Unreadable => "denied-unreadable",
        };
        self.record(
            context.sprout,
            context.field,
            context.project,
            request.permission(),
            request.subject().as_deref(),
            outcome,
        );
        Check::Denied(Denial::new(reason, request))
    }

    /// The user's answer. `false` when the prompt is no longer waiting.
    ///
    /// # Errors
    ///
    /// "Always" that can't be saved; the call is then denied.
    pub fn answer(&self, id: u32, answer: Answer) -> Result<bool, BrokerError> {
        let Some(pending) = self.state().pending.remove(&id) else {
            return Ok(false);
        };
        let answer = match answer {
            Answer::Session | Answer::Always if pending.request.asks_every_time() => Answer::Once,
            other => other,
        };
        let saved = match answer {
            Answer::Always => self.change(|trust| {
                trust.grants.insert(pending.grant.clone());
            }),
            Answer::Session => {
                self.state().session.insert(pending.grant.clone());
                Ok(())
            }
            Answer::Once | Answer::No => Ok(()),
        };
        let outcome = match answer {
            _ if saved.is_err() => "denied-unreadable",
            Answer::Once => "allowed-once",
            Answer::Session => "allowed-session",
            Answer::Always => "allowed-always",
            Answer::No => "refused",
        };
        let project = Some(pending.grant.project.as_str()).filter(|p| !p.is_empty());
        self.record(
            &pending.grant.sprout,
            &pending.field,
            project,
            pending.request.permission(),
            pending.request.subject().as_deref(),
            outcome,
        );
        let result = match (&saved, answer) {
            (Err(_), _) => Err(Denial::new(Reason::Unreadable, &pending.request)),
            (_, Answer::No) => Err(Denial::new(Reason::Refused, &pending.request)),
            _ => Ok(()),
        };
        // The caller may have given up; the answer still counts.
        let _ = pending.reply.send(result);
        saved.map(|()| true)
    }

    /// Drops a prompt nobody will answer: its `reply` then fails, which the caller treats as no.
    pub fn cancel(&self, id: u32) {
        self.state().pending.remove(&id);
    }

    /// Logs a refusal decided outside the permission table, like an address outside the project.
    pub fn record_refusal(&self, context: &Context<'_>, method: &str) {
        self.record(
            context.sprout,
            context.field,
            context.project,
            method,
            None,
            "denied-address",
        );
    }

    /// Appends to the audit log. A log that can't be written never changes a decision.
    fn record(
        &self,
        sprout: &str,
        field: &str,
        project: Option<&str>,
        permission: &str,
        subject: Option<&str>,
        outcome: &str,
    ) {
        let at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let line = json!({
            "at": at, "sprout": sprout, "field": field, "project": project,
            "permission": permission, "subject": subject, "outcome": outcome,
        });
        let path = self.paths.logs().join("audit.log");
        let write = || -> io::Result<()> {
            fs::create_dir_all(self.paths.logs())?;
            if fs::metadata(&path).is_ok_and(|m| m.len() >= LOG_LIMIT) {
                fs::rename(&path, path.with_extension("log.1"))?;
            }
            let mut file = OpenOptions::new().create(true).append(true).open(&path)?;
            writeln!(file, "{line}")
        };
        let _ = write();
    }

    /// Whether the user trusts this project's folder.
    #[must_use]
    pub fn is_trusted(&self, project: &str) -> bool {
        self.load()
            .is_ok_and(|(_, trust)| trust.projects.contains(project))
    }

    /// # Errors
    ///
    /// `trust.toml` can't be read or written.
    pub fn set_trusted(&self, project: &str, trusted: bool) -> Result<(), BrokerError> {
        self.change(|trust| {
            if trusted {
                trust.projects.insert(project.to_owned());
            } else {
                trust.projects.remove(project);
            }
        })
    }

    /// The user accepted whole-computer access for the sprout (at install, or after an update that
    /// added it). Kept until [`Self::revoke`] takes it back.
    ///
    /// # Errors
    ///
    /// `trust.toml` can't be read or written.
    pub fn allow_computer(&self, sprout: &str) -> Result<(), BrokerError> {
        self.change(|trust| {
            trust.grants.insert(Grant {
                sprout: sprout.to_owned(),
                project: String::new(),
                what: COMPUTER.to_owned(),
            });
        })
    }

    /// The grants kept "always", sorted.
    ///
    /// # Errors
    ///
    /// `trust.toml` can't be read.
    pub fn grants(&self) -> Result<Vec<Grant>, BrokerError> {
        Ok(self.load()?.1.grants.into_iter().collect())
    }

    /// # Errors
    ///
    /// `trust.toml` can't be read or written.
    pub fn revoke(&self, sprout: &str, project: &str, what: &str) -> Result<(), BrokerError> {
        let gone = |g: &Grant| g.sprout == sprout && g.project == project && g.what == what;
        self.state().session.retain(|g| !gone(g));
        self.change(|trust| trust.grants.retain(|g| !gone(g)))
    }

    /// Removes every grant of a sprout that is uninstalled.
    ///
    /// # Errors
    ///
    /// `trust.toml` can't be read or written.
    pub fn forget_sprout(&self, sprout: &str) -> Result<(), BrokerError> {
        self.state().session.retain(|g| g.sprout != sprout);
        self.change(|trust| trust.grants.retain(|g| g.sprout != sprout))
    }

    /// `trust.toml`, which also holds the pinned signing keys (`package::TrustStore`).
    fn load(&self) -> Result<(DocumentMut, Trust), BrokerError> {
        let doc = match fs::read_to_string(self.paths.trust_file()) {
            Ok(text) => text
                .parse::<DocumentMut>()
                .map_err(|e| BrokerError::Damaged(e.to_string()))?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => DocumentMut::new(),
            Err(e) => return Err(e.into()),
        };
        let mut trust = Trust::default();
        if let Some(projects) = doc.get("trusted_projects").and_then(Item::as_array) {
            trust.projects = projects
                .iter()
                .filter_map(|p| p.as_str().map(str::to_owned))
                .collect();
        }
        if let Some(grants) = doc.get("grants").and_then(Item::as_array_of_tables) {
            let text = |t: &Table, key| t.get(key).and_then(Item::as_str).map(str::to_owned);
            trust.grants = grants
                .iter()
                .filter_map(|t| {
                    Some(Grant {
                        sprout: text(t, "sprout")?,
                        project: text(t, "project")?,
                        what: text(t, "what")?,
                    })
                })
                .collect();
        }
        Ok((doc, trust))
    }

    fn change(&self, edit: impl FnOnce(&mut Trust)) -> Result<(), BrokerError> {
        // Held so two changes can't overwrite each other.
        let _state = self.state();
        let (mut doc, mut trust) = self.load()?;
        edit(&mut trust);
        doc["trusted_projects"] = value(trust.projects.iter().collect::<Array>());
        let mut grants = ArrayOfTables::new();
        for grant in &trust.grants {
            let mut table = Table::new();
            table["sprout"] = value(&grant.sprout);
            table["project"] = value(&grant.project);
            table["what"] = value(&grant.what);
            grants.push(table);
        }
        doc["grants"] = Item::ArrayOfTables(grants);
        atomic::write(&self.paths.trust_file(), doc.to_string().as_bytes())?;
        Ok(())
    }
}
