// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! A sprout view's call, as the shell's bridge forwards it. The bridge decides which sprout it
//! came from; this finds the window's projects and asks `croft_core::api`, which checks each
//! call with the permission broker. `sidecar.call` goes to the sprout's own sidecar instead
//! (`sidecar_cmd`).

use croft_core::api::{Endpoint, Origin};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, State, Window};

use crate::api_cmd::ApiState;
use crate::fields_cmd::CommandError;
use crate::projects_cmd::ProjectsState;
use crate::sidecar_cmd::SidecarState;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct CallErrorDto {
    /// The JSON-RPC error code.
    pub code: i32,
    pub message: String,
    /// Croft's stable `module-layer-function-type` code.
    pub detail: String,
}

/// What the view gets: a result as JSON, or an error.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct CallReplyDto {
    pub result: Option<String>,
    pub error: Option<CallErrorDto>,
}

/// Async: it reads and writes files.
#[tauri::command]
#[specta::specta]
#[allow(clippy::too_many_arguments)]
pub async fn sprout_call(
    app: AppHandle,
    window: Window,
    projects: State<'_, ProjectsState>,
    api: State<'_, ApiState>,
    sidecars: State<'_, SidecarState>,
    field: String,
    project: Option<String>,
    sprout: String,
    method: String,
    params: String,
) -> Result<CallReplyDto, CommandError> {
    let params = serde_json::from_str(&params).unwrap_or_default();
    let open = match project {
        Some(id) => projects.open_project(window.label(), &id)?,
        None => None,
    };
    // ADR-66: the view's own sprout is the only target, taken from the frame the bridge stamped.
    if method == "sidecar.call" {
        return Ok(match sidecars.call(&field, &sprout, open, &params).await {
            Ok(value) => CallReplyDto {
                result: Some(value.to_string()),
                error: None,
            },
            Err(e) => CallReplyDto {
                result: None,
                error: Some(CallErrorDto {
                    code: i32::try_from(e.code.code()).unwrap_or(-32603),
                    message: e.message.clone(),
                    detail: e
                        .error_data()
                        .and_then(|data| data.code)
                        .unwrap_or_else(|| "croft-sidecars-call-failed".into()),
                }),
            },
        });
    }
    let open_projects = projects.open_in(window.label(), &field)?;
    // Some calls wait for the user's answer or for a program, so they don't run on the async
    // workers.
    let api = std::sync::Arc::clone(&api.api);
    let watched = sprout.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        api.call(
            &Origin {
                field: &field,
                sprout: &sprout,
                endpoint: Endpoint::View,
                project: open.as_ref(),
                open: &open_projects,
            },
            &method,
            &params,
        )
    })
    .await
    .map_err(|_| CommandError::state())?;
    if result.is_ok() && crate::smoke::is_watched(&watched) {
        println!("croft: view-ready {watched}");
        if !crate::smoke::hold() {
            app.exit(0);
        }
    }
    Ok(match result {
        Ok(value) => CallReplyDto {
            result: Some(value.to_string()),
            error: None,
        },
        Err(e) => CallReplyDto {
            result: None,
            error: Some(CallErrorDto {
                code: e.code,
                message: e.message,
                detail: e.detail.to_string(),
            }),
        },
    })
}
