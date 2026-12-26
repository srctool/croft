// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The `terminal` namespace (L2-4d): a PTY owned by the host. It needs the `terminal`
//! permission and a trusted project. Output goes to the sprout as `terminal.data` (text; a
//! split multi-byte character waits for its rest), the end as `terminal.exit`.

use std::io::{Read, Write};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use portable_pty::{CommandBuilder, MasterPty, PtySize, native_pty_system};
use serde_json::{Value, json};

use super::process::{ApiHandle, find, project_dir};
use super::{Api, CallError, Notice, Origin, fail, invalid, missing, text};
use crate::broker::Request;

/// Terminals one sprout may have open.
const PER_SPROUT: usize = 16;

pub(crate) struct Term {
    field: String,
    sprout: String,
    master: Mutex<Box<dyn MasterPty + Send>>,
    writer: Mutex<Box<dyn Write + Send>>,
    child: Arc<Mutex<Box<dyn portable_pty::Child + Send + Sync>>>,
}

impl Term {
    pub(crate) fn is(&self, field: &str, sprout: &str) -> bool {
        self.field == field && self.sprout == sprout
    }

    pub(crate) fn kill(&self) {
        if let Ok(mut child) = self.child.lock() {
            let _ = child.kill();
        }
    }
}

fn default_shell() -> String {
    if cfg!(windows) {
        std::env::var("COMSPEC").unwrap_or_else(|_| "cmd.exe".into())
    } else {
        std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into())
    }
}

/// The text of `bytes` that is whole characters; the rest of a split one stays in `held`.
fn whole(held: &mut Vec<u8>, bytes: &[u8]) -> String {
    held.extend_from_slice(bytes);
    match std::str::from_utf8(held) {
        Ok(text) => {
            let text = text.to_owned();
            held.clear();
            text
        }
        Err(error) => {
            let valid = error.valid_up_to();
            // A character cut at the end waits; bytes that are wrong are replaced.
            if error.error_len().is_none() {
                let text = String::from_utf8_lossy(&held[..valid]).into_owned();
                held.drain(..valid);
                text
            } else {
                let text = String::from_utf8_lossy(held).into_owned();
                held.clear();
                text
            }
        }
    }
}

/// What a terminal runs in place of a shell: the program, as `process.spawn` resolves it, and
/// its arguments.
struct Program {
    path: std::path::PathBuf,
    args: Vec<String>,
}

/// The extra environment a call asks for. Croft's own names are never a sprout's to set.
fn extra_env(params: &Value) -> Result<Vec<(String, String)>, CallError> {
    let invalid_env = |detail: &str| invalid("croft-terminal-open-invalid", detail.to_owned());
    let Some(env) = params.get("env").filter(|v| !v.is_null()) else {
        return Ok(Vec::new());
    };
    let map = env
        .as_object()
        .ok_or_else(|| invalid_env("`env` is a map of strings."))?;
    let mut pairs = Vec::new();
    for (key, value) in map {
        let value = value
            .as_str()
            .ok_or_else(|| invalid_env("`env` is a map of strings."))?;
        if key.is_empty() || key.contains('=') {
            return Err(invalid_env("A name in `env` is not a variable name."));
        }
        // Names are not case-sensitive on Windows, so none may hide behind its case.
        if key.to_ascii_uppercase().starts_with("CROFT_") {
            return Err(invalid_env("Names that start with CROFT_ are Croft's own."));
        }
        pairs.push((key.clone(), value.to_owned()));
    }
    Ok(pairs)
}

impl Api {
    /// The program a `command` names, allowed as `process.spawn` allows it: a name on the search
    /// path needs `process = [name]`, a path in the sprout's own storage needs `"storage"`.
    fn terminal_program(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        command: &Value,
    ) -> Result<Program, CallError> {
        let bad = |detail: &str| invalid("croft-terminal-open-invalid", detail.to_owned());
        let name = command
            .get("program")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| bad("`command.program` is the program to run."))?;
        let args = match command.get("args") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(items)) => items
                .iter()
                .map(|item| {
                    item.as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| bad("`command.args` are strings."))
                })
                .collect::<Result<_, _>>()?,
            Some(_) => return Err(bad("`command.args` is a list.")),
        };
        let path = if name.contains(['/', '\\']) || name.contains(std::path::MAIN_SEPARATOR) {
            self.allow(origin, permissions, &Request::ProcessStorage)?;
            self.storage_program(origin, name)?
        } else {
            self.allow(origin, permissions, &Request::Process(name.to_owned()))?;
            find(name).ok_or_else(|| {
                missing(
                    "croft-terminal-open-notFound",
                    "No such program on this device.",
                )
            })?
        };
        Ok(Program { path, args })
    }

    pub(super) fn terminal(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        method: &str,
        params: &Value,
    ) -> Result<Value, CallError> {
        match method {
            "terminal.open" => self.terminal_open(origin, permissions, params),
            "terminal.write" => {
                let id = text(params, "terminalId")?;
                let data = params
                    .get("data")
                    .and_then(Value::as_str)
                    .ok_or_else(|| invalid("croft-terminal-call-invalid", "`data` is missing."))?;
                let live = self.live();
                let term = Self::term(&live, origin, id)?;
                let mut writer = term
                    .writer
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                writer
                    .write_all(data.as_bytes())
                    .and_then(|()| writer.flush())
                    .map_err(|_| {
                        fail(
                            -32004,
                            "croft-terminal-write-failed",
                            "The terminal is closed.",
                        )
                    })?;
                Ok(Value::Null)
            }
            "terminal.resize" => {
                let id = text(params, "terminalId")?;
                let size = |key: &str| {
                    params
                        .get(key)
                        .and_then(Value::as_u64)
                        .filter(|n| *n >= 1)
                        .and_then(|n| u16::try_from(n).ok())
                        .ok_or_else(|| {
                            invalid(
                                "croft-terminal-call-invalid",
                                format!("`{key}` must be 1 or more."),
                            )
                        })
                };
                let (cols, rows) = (size("cols")?, size("rows")?);
                let live = self.live();
                let term = Self::term(&live, origin, id)?;
                term.master
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .resize(PtySize {
                        rows,
                        cols,
                        pixel_width: 0,
                        pixel_height: 0,
                    })
                    .map_err(|_| {
                        fail(
                            -32004,
                            "croft-terminal-resize-failed",
                            "The terminal is closed.",
                        )
                    })?;
                Ok(Value::Null)
            }
            "terminal.close" => {
                let id = text(params, "terminalId")?;
                let live = self.live();
                Self::term(&live, origin, id)?.kill();
                Ok(Value::Null)
            }
            _ => Err(super::not_served(method)),
        }
    }

    fn term<'a>(
        live: &'a super::live::Live,
        origin: &Origin<'_>,
        id: &str,
    ) -> Result<&'a Term, CallError> {
        live.terminals
            .get(id)
            .filter(|t| t.is(origin.field, origin.sprout))
            .ok_or_else(|| missing("croft-terminal-call-notFound", "No such terminal."))
    }

    fn terminal_open(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        params: &Value,
    ) -> Result<Value, CallError> {
        self.allow(origin, permissions, &Request::Terminal)?;
        let cwd = project_dir(origin, params)?;
        let program = match params.get("command") {
            None | Some(Value::Null) => None,
            Some(command) => Some(self.terminal_program(origin, permissions, command)?),
        };
        let extra = extra_env(params)?;
        let shell = params
            .get("shell")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map_or_else(default_shell, str::to_owned);

        let mut live = self.live();
        let mine = live
            .terminals
            .values()
            .filter(|t| t.is(origin.field, origin.sprout))
            .count();
        if mine >= PER_SPROUT {
            return Err(fail(
                -32003,
                "croft-terminal-open-tooMany",
                "This sprout has too many terminals open.",
            ));
        }
        let failed = || {
            fail(
                -32603,
                "croft-terminal-open-failed",
                "The terminal didn't start.",
            )
        };
        let pair = native_pty_system()
            .openpty(PtySize {
                rows: 24,
                cols: 80,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|_| failed())?;
        // A `command` replaces the shell: the program runs by itself, and the terminal ends with it.
        let mut command = match &program {
            Some(program) => {
                let mut command = CommandBuilder::new(&program.path);
                command.args(&program.args);
                command
            }
            None => CommandBuilder::new(shell),
        };
        command.cwd(cwd);
        command.env_clear();
        for key in [
            "PATH",
            "HOME",
            "USERPROFILE",
            "USER",
            "LOGNAME",
            "SYSTEMROOT",
            "COMSPEC",
            "PATHEXT",
            "TEMP",
            "TMP",
            "TMPDIR",
            "LANG",
            "LC_ALL",
            "TZ",
        ] {
            if let Some(value) = std::env::var_os(key) {
                command.env(key, value);
            }
        }
        command.env("TERM", "xterm-256color");
        for (key, value) in &extra {
            command.env(key, value);
        }
        let child = pair.slave.spawn_command(command).map_err(|_| failed())?;
        // The slave end belongs to the child now; keeping it would stop the reader seeing the end.
        drop(pair.slave);
        let mut reader = pair.master.try_clone_reader().map_err(|_| failed())?;
        let writer = pair.master.take_writer().map_err(|_| failed())?;

        live.next += 1;
        let id = format!("tm{}", live.next);
        let child = Arc::new(Mutex::new(child));
        live.terminals.insert(
            id.clone(),
            Term {
                field: origin.field.to_owned(),
                sprout: origin.sprout.to_owned(),
                master: Mutex::new(pair.master),
                writer: Mutex::new(writer),
                child: child.clone(),
            },
        );
        drop(live);

        let handle = ApiHandle::new(self.notices.clone());
        let (field, sprout, tid, table) = (
            origin.field.to_owned(),
            origin.sprout.to_owned(),
            id.clone(),
            self.live.clone(),
        );
        std::thread::spawn(move || {
            let mut held = Vec::new();
            let mut buffer = vec![0u8; 16 * 1024];
            while let Ok(n) = reader.read(&mut buffer) {
                if n == 0 {
                    break;
                }
                let data = whole(&mut held, &buffer[..n]);
                if !data.is_empty() {
                    handle.send(Notice::Deliver {
                        field: field.clone(),
                        sprout: sprout.clone(),
                        method: "terminal.data",
                        params: json!({ "terminalId": tid, "data": data }),
                        from: None,
                    });
                }
            }
            let code = loop {
                let polled = child.lock().map_or(Ok(None), |mut c| c.try_wait());
                match polled {
                    Ok(Some(status)) => break i64::from(status.exit_code()),
                    Ok(None) => std::thread::sleep(Duration::from_millis(20)),
                    Err(_) => break -1,
                }
            };
            handle.send(Notice::Deliver {
                field,
                sprout,
                method: "terminal.exit",
                params: json!({ "terminalId": tid, "code": code }),
                from: None,
            });
            table
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .terminals
                .remove(&tid);
        });
        Ok(json!({ "terminalId": id }))
    }
}
