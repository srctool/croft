// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Sidecars: the helper process a sprout may ship (FR-26, FR-12; ADR-5, ADR-6, ADR-66).
//!
//! One task per sidecar owns its process. It starts the process on the first call, speaks the
//! plugin API with it (JSON-RPC 2.0 over stdio, `Content-Length` framing), answers the sidecar's
//! own calls through the [`Host`] (which is where the permission broker sits), stops it after
//! five idle minutes unless the sprout asked for `keepAlive`, and restarts it with a growing
//! delay when it dies. After too many crashes in a row it gives up and waits for the user: the
//! recovery panel offers Restart, Show log and Turn off.
//!
//! The process gets a cleaned environment: only what a program needs to find its files and its
//! language, never a token that happens to be set in the shell Croft was started from.

use std::collections::{HashMap, VecDeque};
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::future::Future;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::pin::Pin;
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use croft_protocol::codec::MessageCodec;
use croft_protocol::framing::{DEFAULT_MAX_FRAME_LEN, FrameEncoder};
use croft_protocol::handshake::{
    self, CancelParams, IdRef, InitializeParams, ProgressParams, SproutInfo, methods,
};
use croft_protocol::{ErrorCode, Id, Message, Notification, Request, Response, RpcError};
use futures_util::StreamExt;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, Command};
use tokio::sync::{broadcast, mpsc, oneshot, watch};
use tokio::task::JoinHandle;
use tokio::time::Instant;
use tokio_util::codec::FramedRead;

use crate::address::LOCAL;
use crate::api::{Api, Endpoint, Origin};
use crate::installer::current_target;
use crate::paths::Paths;
use crate::projects::Project;
use crate::sprouts::Sprouts;

/// The log is rotated once, at this size.
const LOG_LIMIT: u64 = 1024 * 1024;

/// Which sidecar: a sprout runs one per field.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Key {
    pub field: String,
    pub sprout: String,
}

impl Key {
    #[must_use]
    pub fn new(field: &str, sprout: &str) -> Self {
        Self {
            field: field.to_owned(),
            sprout: sprout.to_owned(),
        }
    }
}

/// How to start one sidecar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spec {
    pub key: Key,
    pub version: String,
    pub program: PathBuf,
    pub args: Vec<String>,
    /// The sprout's own folder.
    pub cwd: PathBuf,
    /// Keeps running while its views are hidden: never stopped for being idle.
    pub keep_alive: bool,
    /// BCP 47, passed in `initialize`.
    pub locale: String,
    /// Where its standard error goes (Show log).
    pub log: PathBuf,
}

/// The delays and limits, so tests can shorten them.
#[derive(Debug, Clone, Copy)]
pub struct Timing {
    /// FR-26: a sidecar nobody calls for this long is stopped.
    pub idle: Duration,
    /// The wait before the first restart; it doubles each time.
    pub backoff_first: Duration,
    pub backoff_max: Duration,
    /// Crashes in a row before Croft stops trying and shows the recovery panel.
    pub max_restarts: u32,
    /// A run this long counts as healthy: the next crash starts the count again.
    pub stable_after: Duration,
    /// How long `initialize` may take.
    pub handshake: Duration,
    /// How long `shutdown` and `exit` may take before the process is killed.
    pub grace: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            idle: Duration::from_secs(5 * 60),
            backoff_first: Duration::from_secs(1),
            backoff_max: Duration::from_secs(30),
            max_restarts: 5,
            stable_after: Duration::from_secs(60),
            handshake: Duration::from_secs(10),
            grace: Duration::from_secs(2),
        }
    }
}

/// What the recovery panel and the status bar show (FR-12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Not running; the next call starts it.
    Sleeping,
    Running,
    /// It died and Croft will start it again after `delay`.
    Restarting {
        attempt: u32,
        delay: Duration,
    },
    /// It died too often: Restart, Show log or Turn off.
    Crashed,
    /// The user turned it off.
    Off,
}

/// Why the process before a new one ended: what the sprout lost with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum After {
    /// It was stopped for being idle.
    Idle,
    /// It died.
    Crash,
    /// It was restarted on purpose, or turned off and on again.
    Restart,
}

impl After {
    /// The name in the `sidecar.restarted` event's payload.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Crash => "crash",
            Self::Restart => "restart",
        }
    }
}

/// What a sidecar did that something else cares about.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// A process started after an earlier one in this run ended: whatever the sprout kept in the
    /// sidecar's memory (an open repository) is gone, so its views are told.
    Restarted {
        key: Key,
        after: After,
    },
    Status {
        key: Key,
        status: Status,
    },
    /// `events.publish`: for the sprout's views.
    Published {
        key: Key,
        topic: String,
        payload: Value,
    },
    /// `$/progress`, passed through.
    Progress {
        key: Key,
        params: Value,
    },
}

type Reply = Result<Value, RpcError>;
type Pending<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// What a sidecar may ask of the host: the plugin API (ADR-6). The answer comes from the broker's
/// checks; the sidecar never touches the OS on its own.
pub trait Host: Send + Sync + 'static {
    fn call<'a>(&'a self, from: &'a Key, method: &'a str, params: Value) -> Pending<'a, Reply>;
}

type ProjectOf = Box<dyn Fn(&Key) -> Option<Project> + Send + Sync>;

/// The host's API for a sidecar: the plugin API router, so a sidecar's call is checked like a
/// view's (ADR-6). `project` says which project a sidecar is working in.
pub struct BrokeredHost {
    api: Arc<Api>,
    project: ProjectOf,
}

impl BrokeredHost {
    pub fn new(
        api: Arc<Api>,
        project: impl Fn(&Key) -> Option<Project> + Send + Sync + 'static,
    ) -> Self {
        Self {
            api,
            project: Box::new(project),
        }
    }
}

impl Host for BrokeredHost {
    fn call<'a>(&'a self, from: &'a Key, method: &'a str, params: Value) -> Pending<'a, Reply> {
        Box::pin(async move {
            let api = Arc::clone(&self.api);
            let project = (self.project)(from);
            let (key, method) = (from.clone(), method.to_owned());
            // File calls block; keep them off the task that reads the sidecar's pipe.
            tokio::task::spawn_blocking(move || {
                let open: Vec<Project> = project.iter().cloned().collect();
                api.call(
                    &Origin {
                        field: &key.field,
                        sprout: &key.sprout,
                        endpoint: Endpoint::Sidecar,
                        project: project.as_ref(),
                        open: &open,
                    },
                    &method,
                    &params,
                )
                .map_err(|e| {
                    RpcError::with_message(ErrorCode::from_code(i64::from(e.code)), e.message)
                        .with_data_code(e.detail, None)
                })
            })
            .await
            .unwrap_or_else(|_| Err(RpcError::new(ErrorCode::InternalError)))
        })
    }
}

fn unavailable(code: &str, message: &str) -> RpcError {
    RpcError::with_message(ErrorCode::NotAvailable, message).with_data_code(code, None)
}

// --- Starting one ---------------------------------------------------------------------------

/// What a program is given of the environment Croft runs in: where to find programs, files and
/// the user's language and time zone. Nothing else, so a token in the shell stays there.
#[must_use]
pub fn clean_env<I>(vars: I) -> Vec<(OsString, OsString)>
where
    I: IntoIterator<Item = (OsString, OsString)>,
{
    const KEEP: &[&str] = &[
        "PATH",
        "HOME",
        "USER",
        "LOGNAME",
        "LANG",
        "LANGUAGE",
        "TZ",
        "TMPDIR",
        "TEMP",
        "TMP",
        // Windows programs don't start without these.
        "SYSTEMROOT",
        "WINDIR",
        "COMSPEC",
        "PATHEXT",
        "USERPROFILE",
        "APPDATA",
        "LOCALAPPDATA",
        "PROGRAMDATA",
    ];
    vars.into_iter()
        .filter(|(name, _)| {
            let name = name.to_string_lossy().to_ascii_uppercase();
            KEEP.contains(&name.as_str()) || name.starts_with("LC_")
        })
        .collect()
}

/// A command line split into words: spaces separate, double quotes group. No shell is involved,
/// so nothing else (`$`, `;`, `|`) means anything.
pub(crate) fn split_command(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let (mut quoted, mut started) = (false, false);
    for c in line.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                started = true;
            }
            c if c.is_whitespace() && !quoted => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            c => {
                word.push(c);
                started = true;
            }
        }
    }
    if started {
        words.push(word);
    }
    words
}

/// The program of a sprout that is in a folder of its own: a path stays inside it.
fn inside(dir: &Path, program: &str) -> Option<PathBuf> {
    let relative = Path::new(program);
    // On Windows `/bin/x` isn't "absolute" (no drive) but still leaves the folder.
    if relative.components().any(|c| {
        matches!(
            c,
            Component::ParentDir | Component::Prefix(_) | Component::RootDir
        )
    }) {
        return None;
    }
    // A bare name (`node`) is looked up on PATH; anything with a folder is the sprout's own.
    Some(if relative.components().count() > 1 {
        dir.join(relative)
    } else {
        relative.to_path_buf()
    })
}

/// How to start a sprout's sidecar in a field, from its manifest (`[sidecar]`).
///
/// # Errors
///
/// `-32004` when the sprout isn't installed or on in the field, or declares no sidecar for this
/// machine (ADR-66).
pub fn spec_for(
    sprouts: &Sprouts,
    paths: &Paths,
    field: &str,
    id: &str,
    locale: &str,
) -> Result<Spec, RpcError> {
    spec_for_target(sprouts, paths, field, id, locale, current_target())
}

/// [`spec_for`] for another machine's target triple.
///
/// # Errors
///
/// As [`spec_for`].
pub fn spec_for_target(
    sprouts: &Sprouts,
    paths: &Paths,
    field: &str,
    id: &str,
    locale: &str,
    target: &str,
) -> Result<Spec, RpcError> {
    let none = || unavailable("croft-sidecars-spec-none", "This sprout has no sidecar.");
    let sprout = sprouts.get(id).map_err(|_| none())?;
    let on = sprouts
        .enabled_in(field)
        .map_err(|_| none())?
        .into_iter()
        .any(|enabled| enabled.id == id && !enabled.parts.is_empty());
    if !on {
        return Err(unavailable(
            "croft-sidecars-spec-off",
            "This sprout is off here.",
        ));
    }
    let manifest = sprouts.manifest(&sprout).map_err(|_| none())?;
    // FR-28: an extension whose interface version no installed sprout provides doesn't start.
    if manifest.get("kind").and_then(Value::as_str) == Some("extension")
        && let Some(extends) = manifest.get("extends").and_then(Value::as_str)
        && let Ok(status) = crate::providers::extension_status(sprouts, extends)
        && let Some(message) = status.message()
    {
        return Err(unavailable("croft-sidecars-spec-extension", &message));
    }
    let declared = manifest.get("sidecar").ok_or_else(none)?;
    let line = match declared.get("command") {
        Some(Value::String(line)) => line.as_str(),
        Some(Value::Object(by_target)) => by_target
            .get(target)
            .and_then(Value::as_str)
            .ok_or_else(|| {
                unavailable(
                    "croft-sidecars-spec-target",
                    "This sprout has no sidecar for this computer.",
                )
            })?,
        _ => return Err(none()),
    };
    let mut words = split_command(line).into_iter();
    let program = words
        .next()
        .and_then(|program| inside(&sprout.dir, &program))
        .ok_or_else(|| {
            unavailable(
                "croft-sidecars-spec-program",
                "This sprout's sidecar command isn't valid.",
            )
        })?;
    let log = paths
        .logs()
        .join(format!("sidecar-{}.log", id.replace(['/', '\\'], "_")));
    Ok(Spec {
        key: Key::new(field, id),
        version: sprout.version,
        program,
        args: words.collect(),
        cwd: sprout.dir,
        keep_alive: declared
            .get("keepAlive")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        locale: locale.to_owned(),
        log,
    })
}

// --- The log --------------------------------------------------------------------------------

/// A sidecar's standard error, kept in one file that is rotated once (never grows without end).
struct Log {
    path: PathBuf,
}

impl Log {
    fn line(&self, text: &str) {
        let append = || -> std::io::Result<()> {
            if let Some(dir) = self.path.parent() {
                fs::create_dir_all(dir)?;
            }
            if fs::metadata(&self.path).is_ok_and(|m| m.len() >= LOG_LIMIT) {
                fs::rename(&self.path, self.path.with_extension("log.1"))?;
            }
            let mut file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.path)?;
            writeln!(file, "{text}")
        };
        // A log that can't be written must not take the sidecar down with it.
        let _ = append();
    }
}

// --- The task that owns a process -----------------------------------------------------------

enum Cmd {
    Call(Queued),
    Cancel(u64),
    Restart,
    /// Start a sidecar that isn't running; a running one is left alone.
    Start,
    TurnOff,
    Stop,
}

struct Queued {
    token: u64,
    method: String,
    params: Option<Value>,
    reply: oneshot::Sender<Reply>,
}

enum Phase {
    Sleeping,
    Start,
    Backoff(Instant),
    GaveUp,
    Off,
}

/// What an idle command asks for.
enum Next {
    Stay,
    Start,
    Off,
    Quit,
}

enum Ended {
    Crashed(String),
    Idle,
    Restart,
    TurnOff,
    Stop,
}

struct Actor {
    spec: Spec,
    host: Arc<dyn Host>,
    timing: Timing,
    events: broadcast::Sender<Event>,
    status: watch::Sender<Status>,
    rx: mpsc::UnboundedReceiver<Cmd>,
    /// Whether a view of the sprout is live (shown or hidden, not frozen): then the sidecar is
    /// not stopped for being idle, because its views may hold what it holds.
    views: watch::Receiver<bool>,
    /// Why the process before this one ended; `None` before the first.
    after: Option<After>,
    log: Log,
    wire: i64,
}

/// A call waiting for the sidecar's answer.
struct InFlight {
    token: u64,
    reply: oneshot::Sender<Reply>,
}

fn rejected(status: Status) -> RpcError {
    match status {
        Status::Off => unavailable(
            "croft-sidecars-call-off",
            "This sprout's helper is turned off.",
        ),
        _ => unavailable(
            "croft-sidecars-call-crashed",
            "This sprout's helper stopped working.",
        ),
    }
}

impl Actor {
    fn set(&self, status: Status) {
        self.status.send_replace(status);
        // Nobody may be listening yet.
        let _ = self.events.send(Event::Status {
            key: self.spec.key.clone(),
            status,
        });
    }

    /// The phases a sidecar goes through; a process lives inside `Phase::Start`.
    async fn run(mut self) {
        let mut phase = Phase::Sleeping;
        let mut waiting: VecDeque<Queued> = VecDeque::new();
        let mut attempts = 0_u32;
        loop {
            match phase {
                Phase::Sleeping | Phase::GaveUp | Phase::Off => {
                    let Some(cmd) = self.rx.recv().await else {
                        return;
                    };
                    match self.idle_cmd(cmd, &phase, &mut waiting) {
                        Next::Stay => {}
                        Next::Start => {
                            attempts = 0;
                            phase = Phase::Start;
                        }
                        Next::Off => phase = Phase::Off,
                        Next::Quit => return,
                    }
                }
                Phase::Backoff(until) => {
                    tokio::select! {
                        cmd = self.rx.recv() => {
                            let Some(cmd) = cmd else { return };
                            match self.idle_cmd(cmd, &phase, &mut waiting) {
                                Next::Stay => {}
                                Next::Start => { attempts = 0; phase = Phase::Start; }
                                Next::Off => phase = Phase::Off,
                                Next::Quit => return,
                            }
                        }
                        () = tokio::time::sleep_until(until) => phase = Phase::Start,
                    }
                }
                Phase::Start => {
                    let began = Instant::now();
                    let ended = self.session(&mut waiting).await;
                    match ended {
                        Ended::Stop => return,
                        Ended::Idle => {
                            attempts = 0;
                            self.after = Some(After::Idle);
                            self.set(Status::Sleeping);
                            phase = Phase::Sleeping;
                        }
                        Ended::Restart => {
                            attempts = 0;
                            self.after = Some(After::Restart);
                            phase = Phase::Start;
                        }
                        Ended::TurnOff => {
                            self.after = Some(After::Restart);
                            self.set(Status::Off);
                            phase = Phase::Off;
                        }
                        Ended::Crashed(why) => {
                            self.after = Some(After::Crash);
                            self.log.line(&format!("-- stopped: {why}"));
                            if began.elapsed() >= self.timing.stable_after {
                                attempts = 0;
                            }
                            attempts += 1;
                            if attempts > self.timing.max_restarts {
                                self.set(Status::Crashed);
                                for queued in waiting.drain(..) {
                                    let _ = queued.reply.send(Err(rejected(Status::Crashed)));
                                }
                                phase = Phase::GaveUp;
                            } else {
                                let delay = self
                                    .timing
                                    .backoff_first
                                    .saturating_mul(2_u32.saturating_pow(attempts - 1))
                                    .min(self.timing.backoff_max);
                                self.set(Status::Restarting {
                                    attempt: attempts,
                                    delay,
                                });
                                phase = Phase::Backoff(Instant::now() + delay);
                            }
                        }
                    }
                }
            }
        }
    }

    /// A command while no process runs.
    fn idle_cmd(&self, cmd: Cmd, phase: &Phase, waiting: &mut VecDeque<Queued>) -> Next {
        match cmd {
            Cmd::Call(queued) => match phase {
                Phase::Off => {
                    let _ = queued.reply.send(Err(rejected(Status::Off)));
                    Next::Stay
                }
                Phase::GaveUp => {
                    let _ = queued.reply.send(Err(rejected(Status::Crashed)));
                    Next::Stay
                }
                // In a backoff the call waits for the restart that is already coming.
                Phase::Backoff(_) => {
                    waiting.push_back(queued);
                    Next::Stay
                }
                Phase::Sleeping | Phase::Start => {
                    waiting.push_back(queued);
                    Next::Start
                }
            },
            Cmd::Cancel(token) => {
                if let Some(at) = waiting.iter().position(|q| q.token == token)
                    && let Some(queued) = waiting.remove(at)
                {
                    let _ = queued.reply.send(Err(RpcError::new(ErrorCode::Cancelled)));
                }
                Next::Stay
            }
            Cmd::Restart => Next::Start,
            // A restart is already coming in a backoff; every other idle state starts now.
            Cmd::Start => match phase {
                Phase::Backoff(_) => Next::Stay,
                _ => Next::Start,
            },
            Cmd::TurnOff => {
                for queued in waiting.drain(..) {
                    let _ = queued.reply.send(Err(rejected(Status::Off)));
                }
                self.set(Status::Off);
                Next::Off
            }
            Cmd::Stop => Next::Quit,
        }
    }

    fn spawn(&self) -> std::io::Result<Child> {
        let mut command = Command::new(&self.spec.program);
        command
            .args(&self.spec.args)
            .current_dir(&self.spec.cwd)
            .env_clear()
            .envs(clean_env(std::env::vars_os()))
            .env("CROFT_SPROUT_ID", &self.spec.key.sprout)
            .env("CROFT_API_VERSION", croft_protocol::API_VERSION)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            // A sidecar must not outlive Croft.
            .kill_on_drop(true);
        command.spawn()
    }

    /// One process, from start to end.
    #[allow(clippy::too_many_lines)]
    async fn session(&mut self, waiting: &mut VecDeque<Queued>) -> Ended {
        let mut child = match self.spawn() {
            Ok(child) => child,
            Err(error) => return Ended::Crashed(format!("couldn't start: {}", error.kind())),
        };
        let pid = child.id().unwrap_or(0);
        self.log.line(&format!("-- started (pid {pid})"));
        let (Some(stdin), Some(stdout), Some(stderr)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            return Ended::Crashed("no pipes".into());
        };
        let log_path = self.spec.log.clone();
        let errors = tokio::spawn(async move {
            let log = Log { path: log_path };
            let mut lines = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                log.line(&line);
            }
        });
        let writer = Writer::start(stdin);
        let mut frames = FramedRead::new(stdout, MessageCodec::new(DEFAULT_MAX_FRAME_LEN));
        let encoder = FrameEncoder::new(DEFAULT_MAX_FRAME_LEN);
        let send = |message: &Message| -> Result<(), RpcError> {
            let framed = encoder.frame(&message.to_vec()).map_err(|_| {
                RpcError::with_message(ErrorCode::InvalidParams, "That message is too large.")
            })?;
            writer.send(framed);
            Ok(())
        };

        // initialize, then initialized.
        let init = InitializeParams {
            api_version: croft_protocol::api_version(),
            sprout: SproutInfo {
                id: self.spec.key.sprout.clone(),
                version: self.spec.version.clone(),
            },
            field: IdRef {
                id: self.spec.key.field.clone(),
            },
            device: IdRef { id: LOCAL.into() },
            locale: self.spec.locale.clone(),
            theme: json!({}),
        };
        let _ = send(&Message::Request(init.into_request(0)));
        let handshake = tokio::time::timeout(self.timing.handshake, async {
            while let Some(frame) = frames.next().await {
                match frame {
                    Ok(Ok(Message::Response(Response {
                        id: Some(Id::Number(0)),
                        outcome,
                    }))) => return outcome.map_err(|e| e.message),
                    Ok(_) => {}
                    Err(error) => return Err(error.code().to_owned()),
                }
            }
            Err("closed during initialize".to_owned())
        })
        .await;
        match handshake {
            Ok(Ok(_)) => {}
            Ok(Err(why)) => {
                return Self::kill(child, errors, format!("initialize failed: {why}")).await;
            }
            Err(_) => return Self::kill(child, errors, "initialize timed out".into()).await,
        }
        let _ = send(&Message::Notification(handshake::initialized()));
        self.set(Status::Running);
        if let Some(after) = self.after {
            let _ = self.events.send(Event::Restarted {
                key: self.spec.key.clone(),
                after,
            });
        }

        let (replies_tx, mut replies) = mpsc::unbounded_channel::<Response>();
        let mut pending: HashMap<Id, InFlight> = HashMap::new();
        let mut by_token: HashMap<u64, Id> = HashMap::new();
        let mut host_calls = 0_usize;
        let mut last = Instant::now();

        let call = |this: &mut Self,
                    queued: Queued,
                    pending: &mut HashMap<Id, InFlight>,
                    by_token: &mut HashMap<u64, Id>| {
            this.wire += 1;
            let id = Id::Number(this.wire);
            let request = Request::new(id.clone(), queued.method, queued.params);
            match send(&Message::Request(request)) {
                Ok(()) => {
                    by_token.insert(queued.token, id.clone());
                    pending.insert(
                        id,
                        InFlight {
                            token: queued.token,
                            reply: queued.reply,
                        },
                    );
                }
                Err(error) => {
                    let _ = queued.reply.send(Err(error));
                }
            }
        };
        while let Some(queued) = waiting.pop_front() {
            call(self, queued, &mut pending, &mut by_token);
        }

        let ended = loop {
            let idle_for = !self.spec.keep_alive
                && pending.is_empty()
                && host_calls == 0
                && !*self.views.borrow();
            tokio::select! {
                cmd = self.rx.recv() => {
                    last = Instant::now();
                    match cmd {
                        None | Some(Cmd::Stop) => break Ended::Stop,
                        Some(Cmd::Restart) => break Ended::Restart,
                        // Already running: nothing to start.
                        Some(Cmd::Start) => {}
                        Some(Cmd::TurnOff) => break Ended::TurnOff,
                        Some(Cmd::Call(queued)) => call(self, queued, &mut pending, &mut by_token),
                        Some(Cmd::Cancel(token)) => {
                            if let Some(id) = by_token.remove(&token)
                                && let Some(flight) = pending.remove(&id)
                            {
                                let _ = send(&Message::Notification(
                                    CancelParams { id }.into_notification(),
                                ));
                                let _ = flight.reply.send(Err(RpcError::new(ErrorCode::Cancelled)));
                            }
                        }
                    }
                }
                frame = frames.next() => {
                    last = Instant::now();
                    match frame {
                        None => break Ended::Crashed("closed its output".into()),
                        Some(Err(error)) => break Ended::Crashed(error.code().to_owned()),
                        Some(Ok(Err(bad))) => {
                            let _ = send(&Message::Response(bad.into_response()));
                        }
                        Some(Ok(Ok(Message::Response(response)))) => {
                            if let Some(id) = response.id
                                && let Some(flight) = pending.remove(&id)
                            {
                                by_token.remove(&flight.token);
                                let _ = flight.reply.send(response.outcome);
                            }
                        }
                        Some(Ok(Ok(Message::Notification(note)))) => self.notification(&note),
                        Some(Ok(Ok(Message::Request(request)))) => {
                            if let Some(answer) = self.request(&request, &replies_tx) {
                                let _ = send(&Message::Response(answer));
                            } else {
                                host_calls += 1;
                            }
                        }
                    }
                }
                Some(answer) = replies.recv() => {
                    last = Instant::now();
                    host_calls = host_calls.saturating_sub(1);
                    let _ = send(&Message::Response(answer));
                }
                status = child.wait() => {
                    break Ended::Crashed(match status {
                        Ok(status) => format!("exited ({status})"),
                        Err(error) => format!("lost: {}", error.kind()),
                    });
                }
                // The last view froze (or the first one came): the idle time counts from now.
                Ok(()) = self.views.changed() => {
                    last = Instant::now();
                }
                () = tokio::time::sleep_until(last + self.timing.idle), if idle_for => {
                    break Ended::Idle;
                }
            }
        };

        // Everything still waiting learns what happened.
        let why = match &ended {
            Ended::Crashed(_) => rejected(Status::Crashed),
            _ => unavailable(
                "croft-sidecars-call-stopped",
                "This sprout's helper was stopped.",
            ),
        };
        for (_, flight) in pending.drain() {
            let _ = flight.reply.send(Err(why.clone()));
        }
        if matches!(ended, Ended::Crashed(_)) {
            Self::kill_now(&mut child).await;
        } else {
            self.stop(&mut child, &mut frames, &send).await;
        }
        errors.abort();
        self.log.line("-- stopped");
        ended
    }

    /// A message the sidecar sent without being asked.
    fn notification(&self, note: &Notification) {
        if note.method == methods::PROGRESS
            && let Some(params) = note.params.clone()
            && serde_json::from_value::<ProgressParams>(params.clone()).is_ok()
        {
            let _ = self.events.send(Event::Progress {
                key: self.spec.key.clone(),
                params,
            });
        }
    }

    /// A call from the sidecar. `events.publish` is answered here; the rest goes to the host and
    /// comes back through `replies`, so `None` means "an answer is on its way".
    fn request(
        &self,
        request: &Request,
        replies: &mpsc::UnboundedSender<Response>,
    ) -> Option<Response> {
        let params = request.params.clone().unwrap_or(Value::Null);
        if request.method == "events.publish" {
            let topic = params.get("topic").and_then(Value::as_str).unwrap_or("");
            // Topics belong to the sprout that publishes them (Plugin API › events).
            let own = topic
                .strip_prefix(self.spec.key.sprout.as_str())
                .is_some_and(|rest| rest.starts_with('.'));
            if !own {
                return Some(request.err(RpcError::with_message(
                    ErrorCode::InvalidParams,
                    "A sprout publishes only topics that start with its own id.",
                )));
            }
            let _ = self.events.send(Event::Published {
                key: self.spec.key.clone(),
                topic: topic.to_owned(),
                payload: params.get("payload").cloned().unwrap_or(Value::Null),
            });
            return Some(request.ok(Value::Null));
        }
        let (host, key, id, method) = (
            Arc::clone(&self.host),
            self.spec.key.clone(),
            request.id.clone(),
            request.method.clone(),
        );
        let replies = replies.clone();
        tokio::spawn(async move {
            let outcome = host.call(&key, &method, params).await;
            let _ = replies.send(Response {
                id: Some(id),
                outcome,
            });
        });
        None
    }

    async fn kill(mut child: Child, errors: JoinHandle<()>, why: String) -> Ended {
        Self::kill_now(&mut child).await;
        errors.abort();
        Ended::Crashed(why)
    }

    async fn kill_now(child: &mut Child) {
        let _ = child.kill().await;
    }

    /// `shutdown`, then `exit`; a process that ignores both is killed.
    async fn stop(
        &self,
        child: &mut Child,
        frames: &mut FramedRead<tokio::process::ChildStdout, MessageCodec>,
        send: &impl Fn(&Message) -> Result<(), RpcError>,
    ) {
        let _ = send(&Message::Request(handshake::shutdown("shutdown")));
        let answered = tokio::time::timeout(self.timing.grace, async {
            while let Some(frame) = frames.next().await {
                if let Ok(Ok(Message::Response(Response {
                    id: Some(Id::String(id)),
                    ..
                }))) = frame
                    && id == "shutdown"
                {
                    return;
                }
            }
        })
        .await;
        if answered.is_ok() {
            let _ = send(&Message::Notification(handshake::exit()));
        }
        if tokio::time::timeout(self.timing.grace, child.wait())
            .await
            .is_err()
        {
            Self::kill_now(child).await;
        }
    }
}

/// Writes to the process on a task of its own, so a sidecar that stops reading can't stall the one
/// that owns it.
struct Writer {
    tx: mpsc::UnboundedSender<Vec<u8>>,
}

impl Writer {
    fn start(mut stdin: ChildStdin) -> Self {
        let (tx, mut rx) = mpsc::unbounded_channel::<Vec<u8>>();
        tokio::spawn(async move {
            while let Some(bytes) = rx.recv().await {
                if stdin.write_all(&bytes).await.is_err() || stdin.flush().await.is_err() {
                    return;
                }
            }
        });
        Self { tx }
    }

    fn send(&self, bytes: Vec<u8>) {
        // The process ending closes the channel's reader: the caller learns from its output.
        let _ = self.tx.send(bytes);
    }
}

// --- The registry ---------------------------------------------------------------------------

struct Slot {
    spec: Spec,
    tx: mpsc::UnboundedSender<Cmd>,
    status: watch::Receiver<Status>,
    task: JoinHandle<()>,
}

struct Inner {
    host: Arc<dyn Host>,
    timing: Timing,
    events: broadcast::Sender<Event>,
    slots: Mutex<HashMap<Key, Slot>>,
    /// Per sprout, whether a view of it is live in any window. Kept apart from the slots so the
    /// answer survives a sidecar being replaced, and is known before one starts. Coarse on
    /// purpose: a sprout live in one field also holds its other fields' sidecars, which only
    /// delays their idle stop.
    views: Mutex<HashMap<String, watch::Sender<bool>>>,
    token: AtomicU64,
}

/// Every sidecar of the app. Cheap to clone.
#[derive(Clone)]
pub struct Sidecars {
    inner: Arc<Inner>,
}

/// Cancels a call whose caller went away.
struct CancelOnDrop {
    tx: mpsc::UnboundedSender<Cmd>,
    token: u64,
    armed: bool,
}

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        if self.armed {
            let _ = self.tx.send(Cmd::Cancel(self.token));
        }
    }
}

impl Sidecars {
    #[must_use]
    pub fn new(host: Arc<dyn Host>) -> Self {
        Self::with_timing(host, Timing::default())
    }

    #[must_use]
    pub fn with_timing(host: Arc<dyn Host>, timing: Timing) -> Self {
        Self {
            inner: Arc::new(Inner {
                host,
                timing,
                events: broadcast::channel(256).0,
                slots: Mutex::default(),
                views: Mutex::default(),
                token: AtomicU64::new(0),
            }),
        }
    }

    fn slots(&self) -> std::sync::MutexGuard<'_, HashMap<Key, Slot>> {
        // The map stays consistent whatever panicked while holding the lock.
        self.inner
            .slots
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn views_of(&self, sprout: &str) -> watch::Sender<bool> {
        self.inner
            .views
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(sprout.to_owned())
            .or_insert_with(|| watch::channel(false).0)
            .clone()
    }

    /// Says whether a view of the sprout is live (Active or Hidden, any surface, any window).
    /// While one is, its sidecars aren't stopped for being idle; the idle time starts when the
    /// last one froze. A sprout's `keepAlive` still wins.
    pub fn set_views_live(&self, sprout: &str, live: bool) {
        self.views_of(sprout).send_replace(live);
    }

    /// What sidecars do that others care about: status changes, `events.publish`, `$/progress`.
    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.inner.events.subscribe()
    }

    /// The sender for `spec`, replacing a sidecar that was started from another version.
    fn sender(&self, spec: &Spec) -> mpsc::UnboundedSender<Cmd> {
        let mut slots = self.slots();
        if let Some(slot) = slots.get(&spec.key)
            && slot.spec == *spec
            && !slot.task.is_finished()
        {
            return slot.tx.clone();
        }
        if let Some(old) = slots.remove(&spec.key) {
            let _ = old.tx.send(Cmd::Stop);
        }
        let (tx, rx) = mpsc::unbounded_channel();
        let (status_tx, status) = watch::channel(Status::Sleeping);
        let views = self.views_of(&spec.key.sprout).subscribe();
        let actor = Actor {
            log: Log {
                path: spec.log.clone(),
            },
            spec: spec.clone(),
            host: Arc::clone(&self.inner.host),
            timing: self.inner.timing,
            events: self.inner.events.clone(),
            status: status_tx,
            rx,
            views,
            after: None,
            wire: 0,
        };
        let task = tokio::spawn(actor.run());
        slots.insert(
            spec.key.clone(),
            Slot {
                spec: spec.clone(),
                tx: tx.clone(),
                status,
                task,
            },
        );
        tx
    }

    /// `sidecar.call` (ADR-66): sends `method` to the sprout's sidecar, starting it if it sleeps,
    /// and returns what it answers. Dropping the future cancels the call.
    ///
    /// # Errors
    ///
    /// The sidecar's own error unchanged; `-32004` when it is off, can't be kept running, or
    /// stopped meanwhile; `-32001` when cancelled.
    pub async fn call(&self, spec: &Spec, method: &str, params: Option<Value>) -> Reply {
        let tx = self.sender(spec);
        let token = self.inner.token.fetch_add(1, Ordering::Relaxed);
        let (reply, answer) = oneshot::channel();
        let mut guard = CancelOnDrop {
            tx: tx.clone(),
            token,
            armed: true,
        };
        let queued = Queued {
            token,
            method: method.to_owned(),
            params,
            reply,
        };
        if tx.send(Cmd::Call(queued)).is_err() {
            guard.armed = false;
            return Err(rejected(Status::Crashed));
        }
        let outcome = answer.await;
        guard.armed = false;
        outcome.unwrap_or_else(|_| Err(rejected(Status::Crashed)))
    }

    /// Where a sidecar stands; `None` before its first call.
    #[must_use]
    pub fn status(&self, key: &Key) -> Option<Status> {
        self.slots().get(key).map(|slot| *slot.status.borrow())
    }

    /// Every sidecar that has been called, with where it stands.
    #[must_use]
    pub fn statuses(&self) -> Vec<(Key, Status)> {
        let mut all: Vec<(Key, Status)> = self
            .slots()
            .iter()
            .map(|(key, slot)| (key.clone(), *slot.status.borrow()))
            .collect();
        all.sort_by(|a, b| a.0.cmp(&b.0));
        all
    }

    /// Restart (recovery panel): start it again now, even if it was turned off.
    pub fn restart(&self, key: &Key) {
        self.send(key, Cmd::Restart);
    }

    /// Starts the sidecar of `spec` without a call (a start action, the status bar's Start): a
    /// sleeping, turned-off or given-up sidecar runs; a running one is left alone, unlike
    /// [`Self::restart`].
    pub fn start(&self, spec: &Spec) {
        let _ = self.sender(spec).send(Cmd::Start);
    }

    /// Turn off (recovery panel): stop it; calls get `-32004` until it's restarted.
    pub fn turn_off(&self, key: &Key) {
        self.send(key, Cmd::TurnOff);
    }

    fn send(&self, key: &Key, cmd: Cmd) {
        if let Some(slot) = self.slots().get(key) {
            let _ = slot.tx.send(cmd);
        }
    }

    /// Show log: the file a sidecar's standard error goes to.
    #[must_use]
    pub fn log_path(&self, key: &Key) -> Option<PathBuf> {
        self.slots().get(key).map(|slot| slot.spec.log.clone())
    }

    /// Stops one sidecar and waits for it (a sprout turned off or uninstalled).
    pub async fn stop(&self, key: &Key) {
        let slot = self.slots().remove(key);
        if let Some(slot) = slot {
            let _ = slot.tx.send(Cmd::Stop);
            let _ = slot.task.await;
            // Nothing is left to recover: a window showing the recovery panel drops it.
            let _ = self.inner.events.send(Event::Status {
                key: key.clone(),
                status: Status::Sleeping,
            });
        }
    }

    /// Stops a sprout's sidecars in every field (it was updated, turned off or uninstalled).
    pub async fn stop_sprout(&self, sprout: &str) {
        self.stop_where(|key| key.sprout == sprout).await;
    }

    /// Stops a field's sidecars (it was deleted): `keepAlive` ones would never stop by themselves.
    pub async fn stop_field(&self, field: &str) {
        self.stop_where(|key| key.field == field).await;
    }

    async fn stop_where(&self, wanted: impl Fn(&Key) -> bool) {
        let keys: Vec<Key> = self
            .slots()
            .keys()
            .filter(|key| wanted(key))
            .cloned()
            .collect();
        for key in keys {
            self.stop(&key).await;
        }
    }

    /// Stops them all and waits (Croft is quitting).
    pub async fn stop_all(&self) {
        let slots: Vec<Slot> = self.slots().drain().map(|(_, slot)| slot).collect();
        for slot in &slots {
            let _ = slot.tx.send(Cmd::Stop);
        }
        for slot in slots {
            let _ = slot.task.await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os(pairs: &[(&str, &str)]) -> Vec<(OsString, OsString)> {
        pairs
            .iter()
            .map(|(a, b)| ((*a).into(), (*b).into()))
            .collect()
    }

    #[test]
    fn fr_26_a_command_line_is_split_without_a_shell() {
        assert_eq!(split_command("node sidecar.mjs"), ["node", "sidecar.mjs"]);
        assert_eq!(
            split_command(r#"bin/run "two words" $HOME ; rm"#),
            ["bin/run", "two words", "$HOME", ";", "rm"]
        );
        assert!(split_command("   ").is_empty());
    }

    #[test]
    fn fr_26_a_program_stays_inside_the_sprout() {
        let dir = Path::new("/sprouts/x");
        assert_eq!(inside(dir, "node"), Some(PathBuf::from("node")));
        assert_eq!(
            inside(dir, "sidecar/bin"),
            Some(PathBuf::from("/sprouts/x/sidecar/bin"))
        );
        assert_eq!(inside(dir, "../evil"), None);
        assert_eq!(inside(dir, "/usr/bin/evil"), None);
    }

    #[test]
    fn fr_26_no_secret_reaches_the_environment_of_a_sidecar() {
        let kept: Vec<String> = clean_env(os(&[
            ("PATH", "/bin"),
            ("HOME", "/home/me"),
            ("LC_ALL", "C"),
            ("Path", "C:/Windows"),
            ("GITHUB_TOKEN", "ghp_secret"),
            ("AWS_SECRET_ACCESS_KEY", "secret"),
            ("SSH_AUTH_SOCK", "/tmp/agent"),
            ("CROFT_HOME", "/data"),
        ]))
        .into_iter()
        .map(|(name, _)| name.to_string_lossy().into_owned())
        .collect();
        assert_eq!(kept, ["PATH", "HOME", "LC_ALL", "Path"]);
    }
}
