// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The `process` namespace (L2-4d): named executables only, never a shell line, with a cleaned
//! environment. Output and exit come back as notifications to the sprout that started it.
//!
//! The command is a bare name the host finds on the search path; the broker has the name, so a
//! sprout declares `git` and can't run anything else (a shell or an interpreter needs the flag
//! shown at install). The working folder is a folder of the open project.

use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

use super::{Api, CallError, Notice, Origin, denied, fail, invalid, missing, text};
use crate::address::Address;
use crate::broker::Request;

/// Processes one sprout may run at once.
const PER_SPROUT: usize = 32;
/// What one `process.output` carries.
const CHUNK: usize = 16 * 1024;

/// What a program gets from the host's own environment. Nothing else leaks in: no tokens, no
/// `CROFT_*`, no proxy settings.
const KEPT: &[&str] = &[
    "PATH",
    "HOME",
    "USERPROFILE",
    "USER",
    "LOGNAME",
    "SYSTEMROOT",
    "SYSTEMDRIVE",
    "COMSPEC",
    "PATHEXT",
    "TEMP",
    "TMP",
    "TMPDIR",
    "LANG",
    "LC_ALL",
    "TERM",
    "TZ",
];

pub(crate) struct Proc {
    field: String,
    sprout: String,
    child: Arc<Mutex<Child>>,
    stdin: Mutex<Option<ChildStdin>>,
}

impl Proc {
    pub(crate) fn is(&self, field: &str, sprout: &str) -> bool {
        self.field == field && self.sprout == sprout
    }

    pub(crate) fn kill(&self) {
        if let Ok(mut child) = self.child.lock() {
            let _ = child.kill();
        }
    }
}

/// A folder of the project, from an address; the project's root when none is given.
pub(super) fn project_dir(origin: &Origin<'_>, params: &Value) -> Result<PathBuf, CallError> {
    let project = origin
        .project
        .ok_or_else(|| missing("croft-process-call-noProject", "No project is open."))?;
    let outside = || {
        denied(
            "croft-process-call-denied",
            "That folder is outside this project.",
        )
    };
    let root = std::fs::canonicalize(&project.root).map_err(|_| outside())?;
    let Some(uri) = params.get("cwd").and_then(Value::as_str) else {
        return Ok(root);
    };
    let address: Address = uri.parse().map_err(|_| outside())?;
    if !address.is_local() || address.project() != project.id || address.query().is_some() {
        return Err(outside());
    }
    let mut dir = root.clone();
    for part in Path::new(address.path()).components() {
        match part {
            Component::Normal(name) => dir.push(name),
            _ => return Err(outside()),
        }
    }
    // Links are followed and must still lead inside.
    let real = std::fs::canonicalize(&dir)
        .map_err(|_| missing("croft-process-call-notFound", "That folder doesn't exist."))?;
    if !real.starts_with(&root) {
        return Err(outside());
    }
    if !real.is_dir() {
        return Err(invalid(
            "croft-process-call-invalid",
            "`cwd` isn't a folder.",
        ));
    }
    Ok(real)
}

/// Where programs usually are that a Croft started from the Dock, a launcher or a desktop file
/// can't see: such a start gets the system's short `PATH` (`/usr/bin:/bin:...`), not the one in
/// the user's shell, so a program installed with Homebrew (FFmpeg) isn't found.
const USUAL_DIRS: &[&str] = &["/opt/homebrew/bin", "/opt/homebrew/sbin", "/usr/local/bin"];
/// The same, under the user's home folder.
const USUAL_HOME_DIRS: &[&str] = &[".local/bin", ".cargo/bin"];

/// `current` with the usual places added at the end, those that exist and aren't there already.
/// At the end, so a program the user's own `PATH` has wins; a program found there still needs
/// the sprout's `process` permission by name, as any other.
pub(crate) fn extended_path(
    current: Option<OsString>,
    home: Option<&Path>,
    exists: impl Fn(&Path) -> bool,
) -> OsString {
    let mut dirs: Vec<PathBuf> = current
        .as_deref()
        .map(|p| std::env::split_paths(p).collect())
        .unwrap_or_default();
    let usual = USUAL_DIRS.iter().map(PathBuf::from).chain(
        home.into_iter()
            .flat_map(|h| USUAL_HOME_DIRS.iter().map(move |d| h.join(d))),
    );
    // Only on systems where these folders mean something.
    if cfg!(unix) {
        for dir in usual {
            if !dirs.contains(&dir) && exists(&dir) {
                dirs.push(dir);
            }
        }
    }
    std::env::join_paths(dirs).unwrap_or_default()
}

/// The search path for programs a sprout runs: the host's `PATH` and the usual places.
pub(crate) fn search_path() -> OsString {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    extended_path(std::env::var_os("PATH"), home.as_deref(), Path::is_dir)
}

/// Finds an executable by its bare name on the search path (and, on Windows, with `PATHEXT`).
pub(super) fn find(name: &str) -> Option<PathBuf> {
    let path = search_path();
    let extensions: Vec<String> = if cfg!(windows) {
        std::env::var("PATHEXT")
            .unwrap_or_else(|_| ".EXE;.CMD;.BAT".into())
            .split(';')
            .map(str::to_owned)
            .collect()
    } else {
        vec![String::new()]
    };
    for dir in std::env::split_paths(&path) {
        for extension in &extensions {
            let candidate = dir.join(format!("{name}{extension}"));
            if is_executable(&candidate) {
                return Some(candidate);
            }
        }
    }
    None
}

fn is_executable(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.is_file() && meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        meta.is_file()
    }
}

/// Clears the environment, then gives the program the names in [`KEPT`] and what was asked for.
pub(super) fn clean_env(command: &mut Command, extra: &Value) {
    command.env_clear();
    for key in KEPT {
        if *key == "PATH" {
            // The program's own children look for programs too (ffprobe next to ffmpeg).
            command.env(key, search_path());
        } else if let Some(value) = std::env::var_os(key) {
            command.env(key, value);
        }
    }
    if let Some(extra) = extra.as_object() {
        for (key, value) in extra {
            if let Some(value) = value.as_str() {
                command.env(key, value);
            }
        }
    }
}

fn pump(
    mut from: impl Read + Send + 'static,
    api: Arc<ApiHandle>,
    id: String,
    stream: &'static str,
    field: String,
    sprout: String,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut buffer = vec![0u8; CHUNK];
        while let Ok(n) = from.read(&mut buffer) {
            if n == 0 {
                break;
            }
            api.send(Notice::Deliver {
                field: field.clone(),
                sprout: sprout.clone(),
                method: "process.output",
                params: json!({
                    "processId": id,
                    "stream": stream,
                    "data": STANDARD.encode(&buffer[..n]),
                    "encoding": "base64",
                }),
                from: None,
            });
        }
    })
}

/// The part of the API a background thread needs: the notice channel and the process table.
pub(crate) struct ApiHandle {
    notices: tokio::sync::broadcast::Sender<Notice>,
}

impl ApiHandle {
    pub(crate) const fn new(notices: tokio::sync::broadcast::Sender<Notice>) -> Self {
        Self { notices }
    }

    pub(crate) fn send(&self, notice: Notice) {
        let _ = self.notices.send(notice);
    }
}

fn signal_name(status: &std::process::ExitStatus) -> Option<String> {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        status.signal().map(|n| match n {
            2 => "SIGINT".to_owned(),
            9 => "SIGKILL".to_owned(),
            15 => "SIGTERM".to_owned(),
            other => format!("SIG{other}"),
        })
    }
    #[cfg(not(unix))]
    {
        let _ = status;
        None
    }
}

impl Api {
    pub(super) fn process(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        method: &str,
        params: &Value,
    ) -> Result<Value, CallError> {
        match method {
            "process.spawn" => self.process_spawn(origin, permissions, params),
            "process.write" => self.process_write(origin, params),
            "process.kill" => self.process_kill(origin, params),
            "process.closeStdin" => self.process_close_stdin(origin, params),
            _ => Err(super::not_served(method)),
        }
    }

    /// The folder a program starts in: a folder of the open project (`cwd`), or, with `cwdPath`, an
    /// absolute folder anywhere on this device that the user allows once per folder (run-time
    /// prompt; Allow once, for this session, or always). The two are never given together.
    fn spawn_dir(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        params: &Value,
    ) -> Result<PathBuf, CallError> {
        let Some(given) = params.get("cwdPath") else {
            return project_dir(origin, params);
        };
        if params.get("cwd").is_some() {
            return Err(invalid(
                "croft-process-spawn-invalid",
                "Give `cwd` or `cwdPath`, not both.",
            ));
        }
        let path = Path::new(given.as_str().ok_or_else(|| {
            invalid("croft-process-spawn-invalid", "`cwdPath` is a path string.")
        })?);
        if !path.is_absolute() {
            return Err(invalid(
                "croft-process-spawn-invalid",
                "`cwdPath` is an absolute path.",
            ));
        }
        // Links are followed so the user is asked about, and a grant is kept for, the real folder.
        let real = std::fs::canonicalize(path)
            .map_err(|_| missing("croft-process-spawn-notFound", "That folder doesn't exist."))?;
        if !real.is_dir() {
            return Err(invalid(
                "croft-process-spawn-invalid",
                "`cwdPath` isn't a folder.",
            ));
        }
        self.allow(origin, permissions, &Request::ProcessCwd(real.clone()))?;
        Ok(real)
    }

    /// Closes a program's input, so a program that reads until the end of its input can finish
    /// by itself. Safe to repeat.
    fn process_close_stdin(&self, origin: &Origin<'_>, params: &Value) -> Result<Value, CallError> {
        let id = text(params, "processId")?;
        let live = self.live();
        let proc = live
            .processes
            .get(id)
            .filter(|p| p.is(origin.field, origin.sprout))
            .ok_or_else(|| missing("croft-process-call-notFound", "No such process."))?;
        // Dropping the pipe is what closes it.
        drop(
            proc.stdin
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .take(),
        );
        Ok(Value::Null)
    }

    /// Resolves `bin/ffmpeg` under the sprout's storage root. The path is relative, has no `.`,
    /// `..` or empty step, and the real file (after links) must still be inside storage.
    pub(super) fn storage_program(
        &self,
        origin: &Origin<'_>,
        relative: &str,
    ) -> Result<PathBuf, CallError> {
        let refused = || {
            denied(
                "croft-process-spawn-denied",
                "A program in storage is a relative path inside storage.",
            )
        };
        let absolute =
            relative.starts_with(['/', '\\']) || relative.as_bytes().get(1) == Some(&b':');
        if absolute
            || relative
                .split(['/', '\\'])
                .any(|step| matches!(step, "" | "." | ".."))
        {
            return Err(refused());
        }
        let io = || {
            fail(
                -32603,
                "croft-process-spawn-failed",
                "Storage couldn't be read.",
            )
        };
        let root = self
            .paths
            .storage_dir(origin.field, origin.sprout)
            .map_err(|_| io())?;
        let not_found = || {
            missing(
                "croft-process-spawn-notFound",
                "No such program in this sprout's storage.",
            )
        };
        let root = std::fs::canonicalize(root).map_err(|_| not_found())?;
        let real = std::fs::canonicalize(
            relative
                .split(['/', '\\'])
                .fold(root.clone(), |p, s| p.join(s)),
        )
        .map_err(|_| not_found())?;
        if !real.starts_with(&root) {
            return Err(refused());
        }
        if !is_executable(&real) {
            return Err(not_found());
        }
        Ok(real)
    }

    fn process_spawn(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        params: &Value,
    ) -> Result<Value, CallError> {
        let name = text(params, "command")?;
        let program = if name.contains(['/', '\\']) || name.contains(std::path::MAIN_SEPARATOR) {
            // A path is only a program the sprout keeps in its own storage, and only when it
            // declared `process = ["storage"]`; nothing else outside the search path runs.
            self.allow(origin, permissions, &Request::ProcessStorage)?;
            self.storage_program(origin, name)?
        } else {
            self.allow(origin, permissions, &Request::Process(name.to_owned()))?;
            find(name).ok_or_else(|| {
                missing(
                    "croft-process-spawn-notFound",
                    "No such program on this device.",
                )
            })?
        };
        let cwd = self.spawn_dir(origin, permissions, params)?;
        let args: Vec<OsString> = match params.get("args") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(items)) => items
                .iter()
                .map(|item| {
                    item.as_str().map(OsString::from).ok_or_else(|| {
                        invalid("croft-process-spawn-invalid", "`args` are strings.")
                    })
                })
                .collect::<Result<_, _>>()?,
            Some(_) => {
                return Err(invalid("croft-process-spawn-invalid", "`args` is a list."));
            }
        };

        let mut command = Command::new(program);
        command
            .args(args)
            .current_dir(cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        clean_env(&mut command, params.get("env").unwrap_or(&Value::Null));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // No console window of its own.
            command.creation_flags(0x0800_0000);
        }

        let mut live = self.live();
        let mine = live
            .processes
            .values()
            .filter(|p| p.is(origin.field, origin.sprout))
            .count();
        if mine >= PER_SPROUT {
            return Err(fail(
                -32003,
                "croft-process-spawn-tooMany",
                "This sprout has too many programs running.",
            ));
        }
        let mut child = command.spawn().map_err(|_| {
            fail(
                -32603,
                "croft-process-spawn-failed",
                "The program didn't start.",
            )
        })?;
        live.next += 1;
        let id = format!("pr{}", live.next);
        let handle = Arc::new(ApiHandle::new(self.notices.clone()));
        let out = child.stdout.take().map(|pipe| {
            pump(
                pipe,
                handle.clone(),
                id.clone(),
                "stdout",
                origin.field.to_owned(),
                origin.sprout.to_owned(),
            )
        });
        let err = child.stderr.take().map(|pipe| {
            pump(
                pipe,
                handle.clone(),
                id.clone(),
                "stderr",
                origin.field.to_owned(),
                origin.sprout.to_owned(),
            )
        });
        let stdin = child.stdin.take();
        let child = Arc::new(Mutex::new(child));
        live.processes.insert(
            id.clone(),
            Proc {
                field: origin.field.to_owned(),
                sprout: origin.sprout.to_owned(),
                child: child.clone(),
                stdin: Mutex::new(stdin),
            },
        );
        drop(live);

        // Waits for the end, lets the output drain, then says so, and only then forgets it.
        let (field, sprout, waiting, table) = (
            origin.field.to_owned(),
            origin.sprout.to_owned(),
            id.clone(),
            self.live.clone(),
        );
        std::thread::spawn(move || {
            let status = loop {
                let polled = child.lock().map_or(Ok(None), |mut c| c.try_wait());
                match polled {
                    Ok(Some(status)) => break Some(status),
                    Ok(None) => std::thread::sleep(Duration::from_millis(20)),
                    Err(_) => break None,
                }
            };
            for reader in [out, err].into_iter().flatten() {
                let _ = reader.join();
            }
            let mut exit = json!({ "processId": waiting });
            if let Some(status) = &status {
                if let Some(code) = status.code() {
                    exit["code"] = json!(code);
                }
                if let Some(signal) = signal_name(status) {
                    exit["signal"] = json!(signal);
                }
            }
            handle.send(Notice::Deliver {
                field,
                sprout,
                method: "process.exit",
                params: exit,
                from: None,
            });
            table
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .processes
                .remove(&waiting);
        });
        Ok(json!({ "processId": id }))
    }

    fn process_write(&self, origin: &Origin<'_>, params: &Value) -> Result<Value, CallError> {
        let id = text(params, "processId")?;
        let data = text_or_empty(params, "data")?;
        let bytes = match params.get("encoding").and_then(Value::as_str) {
            Some("utf8") => data.as_bytes().to_vec(),
            Some("base64") => STANDARD
                .decode(data)
                .map_err(|_| invalid("croft-process-write-invalid", "`data` isn't base64."))?,
            _ => {
                return Err(invalid(
                    "croft-process-write-invalid",
                    "`encoding` is utf8 or base64.",
                ));
            }
        };
        let live = self.live();
        let proc = live
            .processes
            .get(id)
            .filter(|p| p.is(origin.field, origin.sprout))
            .ok_or_else(|| missing("croft-process-call-notFound", "No such process."))?;
        let mut stdin = proc
            .stdin
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let pipe = stdin.as_mut().ok_or_else(|| {
            missing(
                "croft-process-write-closed",
                "The program's input is closed.",
            )
        })?;
        pipe.write_all(&bytes)
            .and_then(|()| pipe.flush())
            .map_err(|_| {
                fail(
                    -32004,
                    "croft-process-write-failed",
                    "The program isn't reading.",
                )
            })?;
        Ok(Value::Null)
    }

    fn process_kill(&self, origin: &Origin<'_>, params: &Value) -> Result<Value, CallError> {
        let id = text(params, "processId")?;
        let signal = params
            .get("signal")
            .and_then(Value::as_str)
            .unwrap_or("term");
        let live = self.live();
        let proc = live
            .processes
            .get(id)
            .filter(|p| p.is(origin.field, origin.sprout))
            .ok_or_else(|| missing("croft-process-call-notFound", "No such process."))?;
        let pid = proc.child.lock().ok().map(|c| c.id());
        match (signal, pid) {
            ("term" | "int", Some(pid)) if cfg!(unix) => {
                let flag = if signal == "int" { "-INT" } else { "-TERM" };
                let _ = Command::new("kill").arg(flag).arg(pid.to_string()).status();
            }
            _ => proc.kill(),
        }
        Ok(Value::Null)
    }
}

fn text_or_empty<'a>(params: &'a Value, key: &str) -> Result<&'a str, CallError> {
    params
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("croft-process-call-invalid", format!("`{key}` is missing.")))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[cfg(unix)]
    fn dirs(path: &OsString) -> Vec<PathBuf> {
        std::env::split_paths(path).collect()
    }

    #[cfg(unix)]
    #[test]
    fn fr_41_a_launcher_start_still_finds_programs_in_the_usual_places() {
        // What a Dock start gets: the system's short path. Homebrew's folder is added after it.
        let short = Some(OsString::from("/usr/bin:/bin:/usr/sbin:/sbin"));
        let found = extended_path(short, Some(Path::new("/Users/me")), |d| {
            d == Path::new("/opt/homebrew/bin") || d == Path::new("/Users/me/.cargo/bin")
        });
        assert_eq!(
            dirs(&found),
            [
                "/usr/bin",
                "/bin",
                "/usr/sbin",
                "/sbin",
                "/opt/homebrew/bin",
                "/Users/me/.cargo/bin"
            ]
            .map(PathBuf::from)
        );
    }

    #[cfg(unix)]
    #[test]
    fn fr_41_the_users_own_path_wins_and_nothing_is_added_twice_or_when_missing() {
        let own = Some(OsString::from("/opt/homebrew/bin:/usr/bin"));
        let found = extended_path(own, None, |_| true);
        // Already there: left where it is. The others come after, in the usual order.
        assert_eq!(
            dirs(&found),
            [
                "/opt/homebrew/bin",
                "/usr/bin",
                "/opt/homebrew/sbin",
                "/usr/local/bin"
            ]
            .map(PathBuf::from)
        );
        // A folder that isn't on this machine is not added; no `PATH` at all still works.
        assert!(extended_path(None, None, |_| false).is_empty());
    }
}
