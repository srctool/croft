// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `projects`: read-mostly, because the host owns projects (ADR-58). A sprout sees the projects
//! open in its window by id and address, never by path; it can set the file tree's selection
//! and add a kind to a project.

use serde_json::{Value, json};

use super::CallError;
use super::{Api, Origin, invalid, missing, project_json, text};
use crate::address::{Address, LOCAL};

impl Api {
    pub(super) fn projects(
        &self,
        origin: &Origin<'_>,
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
