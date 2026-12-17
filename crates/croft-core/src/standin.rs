// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The part of the plugin API the L1 sample sprouts need, until L2 serves it through the
//! permission broker (plan L1, R-7): the active project, and reading, listing and writing files
//! inside it. The shapes are `croft-protocol`'s.
//!
//! It is deliberately narrow. A call needs the `fs` permission declared by a part that is on in
//! the field, stays inside the project the shell names, and can't write where a program would
//! later run it (`.git`) or where Croft keeps a project's settings (`.croft`).

use std::fs;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use serde_json::{Value, json};

use crate::address::{Address, LOCAL};
use crate::atomic;
use crate::broker::{Access, Broker, Check, Context, Request, Target};
use crate::projects::Project;
use crate::sprouts::Sprouts;

/// The largest file `fs.read` returns, and `fs.write` takes.
const FILE_LIMIT: u64 = 4 * 1024 * 1024;

/// A JSON-RPC error, with the stable code Croft's errors carry.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct CallError {
    pub code: i32,
    pub message: String,
    pub detail: &'static str,
}

fn fail(code: i32, detail: &'static str, message: impl Into<String>) -> CallError {
    CallError {
        code,
        message: message.into(),
        detail,
    }
}

fn denied(message: impl Into<String>) -> CallError {
    fail(-32000, "croft-standin-call-denied", message)
}

fn missing(message: impl Into<String>) -> CallError {
    fail(-32002, "croft-standin-call-notFound", message)
}

fn invalid(message: impl Into<String>) -> CallError {
    fail(-32602, "croft-standin-call-invalid", message)
}

fn io_error(error: &io::Error) -> CallError {
    match error.kind() {
        io::ErrorKind::NotFound => missing("No such file."),
        _ => fail(-32603, "croft-standin-call-io", error.kind().to_string()),
    }
}

/// Who is calling, and about which project.
pub struct Caller<'a> {
    pub sprouts: &'a Sprouts,
    pub field: &'a str,
    pub sprout: &'a str,
    /// The project the view belongs to; `None` when no project is open.
    pub project: Option<&'a Project>,
    pub broker: &'a Broker,
}

impl Caller<'_> {
    /// The permissions of the parts that are on.
    fn declared(&self) -> Result<Vec<Value>, CallError> {
        Ok(self
            .sprouts
            .permissions(self.field, self.sprout)
            // The core's words can name a file on this device; a view never gets them (ADR-58).
            .map_err(|_| denied("Croft couldn't check what this sprout may do."))?
            .into_iter()
            .map(|(_, permissions)| permissions)
            .collect())
    }

    fn context<'c>(&'c self, permissions: &'c [Value]) -> Context<'c> {
        Context {
            sprout: self.sprout,
            field: self.field,
            project: self.project.map(|p| p.id.as_str()),
            permissions,
        }
    }

    /// Asks the broker for `fs.<access>` on the project.
    fn may(&self, access: Access) -> Result<(), CallError> {
        let permissions = self.declared()?;
        let request = Request::Fs(access, Target::Project);
        match self.broker.check(&self.context(&permissions), &request) {
            Check::Allowed => Ok(()),
            Check::Denied(denial) => Err(fail(denial.code(), denial.detail(), denial.message)),
            // File calls never ask; a prompt here would have nobody to answer it.
            Check::Waiting { prompt, .. } => {
                self.broker.cancel(prompt.id);
                Err(denied("A sprout can't do that."))
            }
        }
    }

    fn project(&self) -> Result<&Project, CallError> {
        self.project.ok_or_else(|| missing("No project is open."))
    }

    /// The address a call names, and its path relative to the project. It must be in this
    /// project, on this device, with nothing that could leave it.
    fn address(&self, params: &Value) -> Result<(Address, PathBuf), CallError> {
        let project = self.project()?;
        let outside = || denied("That address is outside this project.");
        let address: Address = params
            .get("uri")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("`uri` is missing."))?
            .parse()
            .map_err(|_| outside())?;
        if !address.is_local() || address.project() != project.id {
            return Err(outside());
        }
        let mut relative = PathBuf::new();
        for part in Path::new(address.path()).components() {
            match part {
                Component::Normal(name) => relative.push(name),
                _ => return Err(outside()),
            }
        }
        Ok((address, relative))
    }

    /// The real path, following links, which must still be inside the project. What doesn't
    /// exist yet is checked from its nearest existing folder.
    fn resolve(&self, relative: &Path) -> Result<PathBuf, CallError> {
        let root = fs::canonicalize(&self.project()?.root).map_err(|e| io_error(&e))?;
        let wanted = root.join(relative);
        let mut existing = wanted.as_path();
        // `symlink_metadata`, so a link that points nowhere counts as there and is followed.
        while fs::symlink_metadata(existing).is_err() {
            existing = existing
                .parent()
                .ok_or_else(|| denied("Outside the project."))?;
        }
        let real = fs::canonicalize(existing)
            .map_err(|_| denied("That address leads outside this project."))?;
        if !real.starts_with(&root) {
            return Err(denied("That address leads outside this project."));
        }
        let rest = wanted
            .strip_prefix(existing)
            .map_err(|_| denied("Outside the project."))?;
        Ok(if rest.as_os_str().is_empty() {
            real
        } else {
            real.join(rest)
        })
    }

    fn list(&self, params: &Value) -> Result<Value, CallError> {
        self.may(Access::Read)?;
        let (address, relative) = self.address(params)?;
        let dir = self.resolve(&relative)?;
        let base = address.to_string();
        let base = base.trim_end_matches('/');
        let mut entries = Vec::new();
        for entry in fs::read_dir(&dir).map_err(|e| io_error(&e))? {
            let entry = entry.map_err(|e| io_error(&e))?;
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            let kind = entry.file_type().map_err(|e| io_error(&e))?;
            let kind = if kind.is_symlink() {
                "symlink"
            } else if kind.is_dir() {
                "dir"
            } else {
                "file"
            };
            entries.push((
                name.clone(),
                json!({ "name": name, "uri": format!("{base}/{name}"), "kind": kind }),
            ));
        }
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(json!({ "entries": entries.into_iter().map(|(_, e)| e).collect::<Vec<_>>() }))
    }

    fn read(&self, params: &Value) -> Result<Value, CallError> {
        self.may(Access::Read)?;
        let path = self.resolve(&self.address(params)?.1)?;
        let mut bytes = Vec::new();
        fs::File::open(&path)
            .and_then(|file| file.take(FILE_LIMIT + 1).read_to_end(&mut bytes))
            .map_err(|e| io_error(&e))?;
        if bytes.len() as u64 > FILE_LIMIT {
            return Err(invalid("The file is too large to read."));
        }
        let size = bytes.len();
        let content = String::from_utf8(bytes).map_err(|_| invalid("The file isn't text."))?;
        Ok(json!({ "content": content, "encoding": "utf8", "size": size }))
    }

    fn write(&self, params: &Value) -> Result<Value, CallError> {
        self.may(Access::Write)?;
        let (_, relative) = self.address(params)?;
        let content = params
            .get("content")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("`content` is missing."))?;
        if params
            .get("encoding")
            .is_some_and(|encoding| encoding != "utf8")
        {
            return Err(invalid("Only text can be written."));
        }
        if content.len() as u64 > FILE_LIMIT {
            return Err(invalid("The file is too large to write."));
        }
        let path = self.resolve(&relative)?;
        let root = fs::canonicalize(&self.project()?.root).map_err(|e| io_error(&e))?;
        // Checked on the real path too, so a link can't lead there.
        let guarded = |path: &Path| {
            path.components().any(|part| {
                part.as_os_str().to_str().is_some_and(|name| {
                    name.eq_ignore_ascii_case(".git") || name.eq_ignore_ascii_case(".croft")
                })
            })
        };
        if relative.as_os_str().is_empty()
            || guarded(&relative)
            || path.strip_prefix(&root).is_ok_and(guarded)
        {
            return Err(denied("A sprout can't write there."));
        }
        let parents = params.get("createParents").and_then(Value::as_bool) == Some(true);
        if !parents && !path.parent().is_some_and(Path::is_dir) {
            return Err(missing("The folder doesn't exist."));
        }
        atomic::write(&path, content.as_bytes()).map_err(|e| io_error(&e))?;
        Ok(Value::Null)
    }

    /// Answers one call.
    ///
    /// # Errors
    ///
    /// `-32601` for a method the stand-in doesn't serve; permission, address and file errors.
    pub fn call(&self, method: &str, params: &Value) -> Result<Value, CallError> {
        let result = self.serve(method, params);
        // The broker logs its own denials; this logs the ones about an address (FR-41).
        if result
            .as_ref()
            .is_err_and(|e| e.detail == "croft-standin-call-denied")
        {
            self.broker.record_refusal(&self.context(&[]), method);
        }
        result
    }

    fn serve(&self, method: &str, params: &Value) -> Result<Value, CallError> {
        match method {
            "projects.active" => Ok(json!({
                "project": self.project.map(|p| json!({ "id": p.id, "name": p.name }))
            })),
            "projects.roots" => {
                let project = self.project()?;
                if params.get("projectId").and_then(Value::as_str) != Some(project.id.as_str()) {
                    return Err(missing("That project isn't open here."));
                }
                let root = format!("croft://{LOCAL}/{}/", project.id);
                Ok(json!({ "roots": [root] }))
            }
            "fs.list" => self.list(params),
            "fs.read" => self.read(params),
            "fs.write" => self.write(params),
            _ => Err(fail(
                -32601,
                "croft-standin-call-notServed",
                "Not available yet.",
            )),
        }
    }
}
