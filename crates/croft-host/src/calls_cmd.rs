// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! A sprout view's call, as the shell's bridge forwards it. The bridge decides which sprout it
//! came from; this finds the window's project and asks `croft_core::standin`, which checks each
//! call with the permission broker.

use croft_core::sprouts::Sprouts;
use croft_core::standin::Caller;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{State, Window};

use crate::broker_cmd::BrokerState;
use crate::fields_cmd::CommandError;
use crate::install_cmd::InstallState;
use crate::projects_cmd::ProjectsState;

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
    window: Window,
    install: State<'_, InstallState>,
    projects: State<'_, ProjectsState>,
    broker: State<'_, BrokerState>,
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
    let sprouts = Sprouts::new(install.0.clone());
    let caller = Caller {
        sprouts: &sprouts,
        field: &field,
        sprout: &sprout,
        project: open.as_ref(),
        broker: &broker.broker,
    };
    Ok(match caller.call(&method, &params) {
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
