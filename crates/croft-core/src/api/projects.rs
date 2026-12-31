// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `projects`: read-mostly, because the host owns projects (ADR-58). A sprout sees the projects
//! open in its window by id and address, never by path; it can set the file tree's selection
//! and add a kind to a project.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value, json};

use super::CallError;
use super::{Api, Origin, invalid, missing, project_json, text};
use crate::address::{Address, LOCAL};
use crate::broker::Request;
use crate::projects::Project;

/// Who opens a folder as a project in a window of a field. The host owns projects (ADR-58), so
/// the core asks it; without one `projects.open` isn't served.
pub trait ProjectOpener: Send + Sync + 'static {
    /// Opens `root` (a canonical folder) in the field's window and makes it the active project.
    ///
    /// # Errors
    ///
    /// The words to give the sprout when the folder can't be opened.
    fn open(&self, field: &str, root: &Path) -> Result<Project, String>;
}

/// Who shows the system folder picker (`projects.open` with no `uri` for a sprout that needs no project): the
/// user choosing the folder is the consent.
pub trait FolderPicker: Send + Sync + 'static {
    /// The folder the user chose, or `None` when they cancelled.
    fn pick_folder(&self, field: &str) -> Option<PathBuf>;
}

/// The folder a `file://` address names on this device.
fn file_uri_folder(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    // `file://localhost/…` and `file:///…` both name this device.
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let rest = rest.strip_prefix('/')?;
    let mut bytes = Vec::with_capacity(rest.len());
    let mut raw = rest.bytes();
    while let Some(b) = raw.next() {
        if b == b'%' {
            let hex: Vec<u8> = raw.by_ref().take(2).collect();
            let value = u8::from_str_radix(std::str::from_utf8(&hex).ok()?, 16).ok()?;
            bytes.push(value);
        } else {
            bytes.push(b);
        }
    }
    let text = String::from_utf8(bytes).ok()?;
    // A drive letter keeps no leading slash; everything else is absolute.
    let path = if text.as_bytes().get(1) == Some(&b':') {
        PathBuf::from(text)
    } else {
        PathBuf::from(format!("/{text}"))
    };
    path.is_absolute().then_some(path)
}

/// The `file://` address of a folder: the inverse of [`file_uri_folder`].
fn file_uri(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let mut out = String::from("file://");
    if !text.starts_with('/') {
        out.push('/');
    }
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"/-._~:".contains(&b) {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

impl Api {
    /// Who shows the folder picker for `projects.open` without a `uri` for a sprout that needs no project.
    pub fn set_folder_picker(&self, picker: Arc<dyn FolderPicker>) {
        *self
            .folder_picker
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(picker);
    }

    /// Who opens projects for `projects.open`.
    pub fn set_project_opener(&self, opener: Arc<dyn ProjectOpener>) {
        *self
            .opener
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(opener);
    }

    /// `projects.open`: a folder becomes the active project of the calling window.
    fn projects_open(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        params: &Value,
    ) -> Result<Value, CallError> {
        let general = self.is_projectless(origin.sprout);
        // The user's choice in the picker is the consent; a `uri` still asks, once per folder.
        let picked = if general && params.get("uri").is_none() {
            let picker = self
                .folder_picker
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone()
                .ok_or_else(|| super::not_served("projects.open"))?;
            Some(picker.pick_folder(origin.field).ok_or_else(|| {
                super::fail(
                    -32001,
                    "croft-projects-open-cancelled",
                    "No folder was chosen.",
                )
            })?)
        } else {
            None
        };
        let uri = if picked.is_some() {
            ""
        } else {
            text(params, "uri")?
        };
        let folder = picked
            .clone()
            .or_else(|| file_uri_folder(uri))
            .ok_or_else(|| {
                invalid(
                    "croft-projects-open-invalid",
                    "`uri` is a file:// address of a folder on this device.",
                )
            })?;
        let notfound = || missing("croft-projects-open-notFound", "That folder doesn't exist.");
        // Links are followed so the user is asked about, and a grant is kept for, the real folder.
        let real = std::fs::canonicalize(folder).map_err(|_| notfound())?;
        if !real.is_dir() {
            return Err(notfound());
        }
        if general {
            return self.hidden_open(origin, permissions, &real, picked.is_some());
        }
        let opener = self
            .opener
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
            .ok_or_else(|| super::not_served("projects.open"))?;
        // A project the window has open is nothing new to ask about.
        let known = origin
            .open
            .iter()
            .any(|p| p.root == real || std::fs::canonicalize(&p.root).is_ok_and(|r| r == real));
        if !known {
            self.allow(origin, permissions, &Request::ProjectsOpen(real.clone()))?;
        }
        let project = opener
            .open(origin.field, &real)
            .map_err(|e| super::fail(-32603, "croft-projects-open-failed", e))?;
        let state = self.lock();
        Ok(json!({ "project": project_json(&project, state.kinds.get(&project.id)) }))
    }

    /// `projects.open` for a sprout that needs no project: the folder becomes a hidden project of the calling
    /// sprout, never shown in the title bar. A folder picked by the user needs no question.
    fn hidden_open(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        real: &Path,
        chosen: bool,
    ) -> Result<Value, CallError> {
        let known = origin.open.iter().any(|p| p.root == real);
        if !known && !chosen {
            self.allow(
                origin,
                permissions,
                &Request::ProjectsOpen(real.to_path_buf()),
            )?;
        }
        let project = Project::at(real);
        let mut state = self.lock();
        let list = state
            .hidden
            .entry((origin.field.to_owned(), origin.sprout.to_owned()))
            .or_default();
        // Opening it again makes it the active one.
        list.retain(|p| p.id != project.id);
        list.push(project.clone());
        Ok(json!({ "project": project_json(&project, state.kinds.get(&project.id)) }))
    }

    /// `projects.close`: ends a hidden project; a sprout that needs a project has none to close.
    fn projects_close(&self, origin: &Origin<'_>, params: &Value) -> Result<Value, CallError> {
        if !self.is_projectless(origin.sprout) {
            return Err(super::fail(
                -32004,
                "croft-api-projects-close-unavailable",
                "Only a sprout that needs no project has projects it can close.",
            ));
        }
        let id = text(params, "projectId")?;
        let mut state = self.lock();
        let key = (origin.field.to_owned(), origin.sprout.to_owned());
        let removed = state.hidden.get_mut(&key).is_some_and(|list| {
            let before = list.len();
            list.retain(|p| p.id != id);
            list.len() != before
        });
        if removed {
            Ok(json!({}))
        } else {
            Err(missing(
                "croft-api-projects-close-notFound",
                "That project isn't open here.",
            ))
        }
    }

    /// `projects.worktrees`: the worktrees of the repository a project is in.
    fn projects_worktrees(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        params: &Value,
    ) -> Result<Value, CallError> {
        self.require_fs_read(origin, permissions)?;
        let wanted = params.get("projectId").and_then(Value::as_str);
        let project = match wanted {
            Some(id) => origin
                .open
                .iter()
                .chain(origin.project)
                .find(|p| p.id == id)
                .ok_or_else(|| {
                    missing(
                        "croft-api-projects-worktrees-notFound",
                        "That project isn't open here.",
                    )
                })?,
            None => origin.project.ok_or_else(|| {
                missing(
                    "croft-api-projects-worktrees-noProject",
                    "No project is open.",
                )
            })?,
        };
        let worktrees: Vec<Value> = crate::worktrees::list(&project.root)
            .into_iter()
            .map(|w| {
                let mut entry = json!({ "uri": file_uri(&w.root), "current": w.current });
                if let Some(branch) = w.branch {
                    entry["branch"] = json!(branch);
                }
                if let Some(head) = w.head {
                    entry["head"] = json!(head);
                }
                entry
            })
            .collect();
        Ok(json!({ "worktrees": worktrees }))
    }

    pub(super) fn projects(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        method: &str,
        params: &Value,
    ) -> Result<Value, CallError> {
        // What the call is about: the open projects, or just the one when the host knows only it.
        let open = || {
            let mut open: Vec<_> = origin.open.iter().collect();
            if let Some(project) = origin.project
                && !open.iter().any(|p| p.id == project.id)
            {
                open.push(project);
            }
            open
        };
        match method {
            "projects.open" => self.projects_open(origin, permissions, params),
            "projects.worktrees" => self.projects_worktrees(origin, permissions, params),
            "projects.close" => self.projects_close(origin, params),
            "projects.list" => {
                let state = self.lock();
                Ok(json!({
                    "projects": open()
                        .into_iter()
                        .map(|p| project_json(p, state.kinds.get(&p.id)))
                        .collect::<Vec<_>>()
                }))
            }
            "projects.active" => {
                let state = self.lock();
                Ok(json!({
                    "project": origin.project.map(|p| project_json(p, state.kinds.get(&p.id)))
                }))
            }
            "projects.roots" => {
                let id = text(params, "projectId")?;
                if !open().iter().any(|p| p.id == id) {
                    return Err(missing(
                        "croft-api-projects-roots-notFound",
                        "That project isn't open here.",
                    ));
                }
                Ok(json!({ "roots": [format!("croft://{LOCAL}/{id}/")] }))
            }
            "projects.selection" => {
                let Some(project) = origin.project else {
                    return Ok(json!({ "selection": { "uris": [] } }));
                };
                let uris = self
                    .lock()
                    .selections
                    .get(&(origin.field.to_owned(), project.id.clone()))
                    .cloned()
                    .unwrap_or_default();
                Ok(json!({ "selection": { "projectId": project.id, "uris": uris } }))
            }
            "projects.setSelection" => {
                let selection = params
                    .get("selection")
                    .ok_or_else(|| invalid("croft-api-call-invalid", "`selection` is missing."))?;
                let id = selection
                    .get("projectId")
                    .and_then(Value::as_str)
                    .or_else(|| origin.project.map(|p| p.id.as_str()))
                    .ok_or_else(|| {
                        missing(
                            "croft-api-projects-selection-noProject",
                            "No project is open.",
                        )
                    })?;
                if !open().iter().any(|p| p.id == id) {
                    return Err(missing(
                        "croft-api-projects-selection-notFound",
                        "That project isn't open here.",
                    ));
                }
                let mut uris = Vec::new();
                for uri in selection
                    .get("uris")
                    .and_then(Value::as_array)
                    .ok_or_else(|| invalid("croft-api-call-invalid", "`uris` is missing."))?
                {
                    let uri = uri
                        .as_str()
                        .ok_or_else(|| invalid("croft-api-call-invalid", "A uri is text."))?;
                    let inside = uri
                        .parse::<Address>()
                        .is_ok_and(|a| a.is_local() && a.project() == id && a.query().is_none());
                    if !inside {
                        return Err(invalid(
                            "croft-api-projects-selection-outside",
                            "A selected address must be in that project.",
                        ));
                    }
                    uris.push(uri.to_owned());
                }
                self.lock()
                    .selections
                    .insert((origin.field.to_owned(), id.to_owned()), uris.clone());
                self.deliver_host(
                    origin.field,
                    "selection.changed",
                    &json!({ "projectId": id, "uris": uris }),
                );
                Ok(Value::Null)
            }
            _ => {
                let id = text(params, "projectId")?;
                let kind = text(params, "kind")?;
                if !open().iter().any(|p| p.id == id) {
                    return Err(missing(
                        "croft-api-projects-addKind-notFound",
                        "That project isn't open here.",
                    ));
                }
                self.lock()
                    .kinds
                    .entry(id.to_owned())
                    .or_default()
                    .insert(kind.to_owned());
                Ok(Value::Null)
            }
        }
    }

    /// A host topic a sprout's call caused; the payload is built here, so it fits its schema.
    fn deliver_host(&self, field: &str, topic: &str, payload: &Value) {
        let _ = self.publish_host(field, topic, payload);
    }
}
