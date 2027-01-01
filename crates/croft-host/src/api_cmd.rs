// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The plugin API in the app (L2-4b): the state that holds `croft_core::api::Api`, what it
//! tells sprouts (events, changed settings, cancelled jobs) and the jobs the status bar shows.

use std::sync::Arc;

use croft_core::api::{Api, Notice};
use croft_core::broker::Broker;
use croft_core::paths::Paths;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Manager, State};
use tauri_specta::Event as _;
use tokio::sync::broadcast::error::RecvError;

use crate::fields_cmd::CommandError;

pub struct ApiState {
    pub api: Arc<Api>,
}

impl ApiState {
    pub fn new(paths: Paths, broker: Arc<Broker>) -> Self {
        Self {
            api: Arc::new(Api::new(paths, broker)),
        }
    }
}

/// A notification for a sprout's views (`events.event`, `settings.changed`, `jobs.cancel`).
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct ApiNotice {
    pub field: String,
    pub sprout: String,
    pub method: String,
    /// The params as JSON text.
    pub params: String,
    /// The sprout that published it, for an event: its own views already have it.
    pub from: Option<String>,
}

/// A job started, moved or ended: read `jobs_running` again.
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct JobsChanged;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct JobDto {
    pub token: String,
    pub sprout: String,
    pub title: String,
    pub cancellable: bool,
    /// 0 to 1; `null` when the length is unknown.
    pub fraction: Option<f64>,
}

/// Sends what the API tells sprouts to the shell, for as long as the app runs.
pub fn forward(app: &AppHandle) {
    let mut notices = app.state::<ApiState>().api.subscribe();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            let notice = match notices.recv().await {
                Ok(notice) => notice,
                Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => return,
            };
            let sent = match notice {
                Notice::Deliver {
                    field,
                    sprout,
                    method,
                    params,
                    from,
                } => ApiNotice {
                    field,
                    sprout,
                    method: method.to_owned(),
                    params: params.to_string(),
                    from,
                }
                .emit(&app),
                Notice::JobsChanged => JobsChanged.emit(&app),
                // The palette lists run-time commands when it asks the core again.
                Notice::CommandsChanged => Ok(()),
                Notice::CompanionsChanged { field, focus } => {
                    let (focus_previous, focus_sprout) = match focus {
                        croft_core::api::Focus::None => (false, None),
                        croft_core::api::Focus::Previous => (true, None),
                        croft_core::api::Focus::Sprout(id) => (false, Some(id)),
                    };
                    crate::companions_cmd::CompanionsChanged {
                        field,
                        focus_previous,
                        focus_sprout,
                    }
                    .emit(&app)
                }
                Notice::SwitchersChanged { field } => {
                    crate::keymap_cmd::KeymapChanged { field }.emit(&app)
                }
                Notice::Ui {
                    field,
                    sprout,
                    kind: "openWindow",
                    params,
                } => {
                    crate::tools_cmd::open(&app, field, sprout, &params);
                    Ok(())
                }
                Notice::Ui {
                    field,
                    sprout,
                    kind,
                    params,
                } => crate::ui_cmd::UiShown {
                    field,
                    sprout,
                    kind: kind.to_owned(),
                    params: params.to_string(),
                }
                .emit(&app),
            };
            if let Err(e) = sent {
                tracing::warn!("couldn't tell the shell about the API: {e}");
            }
        }
    });
}

/// The jobs sprouts run now, for the status bar.
#[tauri::command]
#[specta::specta]
pub fn jobs_running(state: State<'_, ApiState>) -> Vec<JobDto> {
    state
        .api
        .jobs_running()
        .into_iter()
        .map(|job| JobDto {
            token: job.token,
            sprout: job.sprout,
            title: job.title,
            cancellable: job.cancellable,
            fraction: job.fraction,
        })
        .collect()
}

/// The user cancelled a job: its sprout is told and ends it.
#[tauri::command]
#[specta::specta]
pub fn jobs_cancel(state: State<'_, ApiState>, token: String) -> Result<(), CommandError> {
    state.api.cancel_job(&token).map_err(|e| CommandError {
        code: e.detail.to_owned(),
        message: e.message,
    })
}
