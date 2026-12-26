// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Sidecars in the app (FR-26, FR-12; ADR-66): the typed commands for the recovery panel, the
//! events that tell the shell what a sidecar did, and the state that holds them. The rules are
//! `croft_core::sidecars`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use croft_core::paths::Paths;
use croft_core::projects::Project;
use croft_core::sidecar_items;
use croft_core::sidecars::{BrokeredHost, Event, Key, Sidecars, Spec, Status, spec_for};
use croft_core::sprouts::Sprouts;
use croft_protocol::RpcError;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use specta::Type;
use tauri::{AppHandle, Manager, State};
use tauri_specta::Event as _;
use tokio::sync::broadcast::error::RecvError;

use crate::fields_cmd::{AppState, CommandError};
use crate::install_cmd::InstallState;

/// The language sidecars are told until Settings has one (`initialize.locale`).
const LOCALE: &str = "en";

pub struct SidecarState {
    pub sidecars: Sidecars,
    paths: Paths,
    /// The project a sprout's view last called its sidecar from: what the sidecar's own calls to
    /// the host are about, since a sidecar has no window of its own.
    projects: Arc<Mutex<HashMap<Key, Project>>>,
}

impl SidecarState {
    pub fn new(paths: Paths, api: Arc<croft_core::api::Api>) -> Self {
        let projects: Arc<Mutex<HashMap<Key, Project>>> = Arc::default();
        let known = Arc::clone(&projects);
        let host = BrokeredHost::new(api, move |key| {
            known
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .get(key)
                .cloned()
        });
        Self {
            sidecars: Sidecars::new(Arc::new(host)),
            paths,
            projects,
        }
    }

    /// `sidecar.call` from a view of `sprout` in `field` (ADR-66): forwarded unchanged to that
    /// sprout's own sidecar. The target comes from the caller, never from the view's message.
    ///
    /// # Errors
    ///
    /// The sidecar's own error; `-32602` for params that aren't `{ method, params? }`; `-32004`
    /// without a sidecar or when it's off.
    pub async fn call(
        &self,
        field: &str,
        sprout: &str,
        project: Option<Project>,
        params: &Value,
    ) -> Result<Value, RpcError> {
        let invalid = |why: &str| {
            RpcError::with_message(croft_protocol::ErrorCode::InvalidParams, why)
                .with_data_code("croft-sidecars-call-invalid", None)
        };
        let method = params
            .get("method")
            .and_then(Value::as_str)
            .filter(|method| !method.is_empty())
            .ok_or_else(|| invalid("`method` is the name of a sidecar method."))?;
        let inner = match params.get("params") {
            None | Some(Value::Null) => None,
            Some(value @ (Value::Object(_) | Value::Array(_))) => Some(value.clone()),
            Some(_) => return Err(invalid("`params` is an object or an array.")),
        };
        let spec: Spec = spec_for(
            &Sprouts::new(self.paths.clone()),
            &self.paths,
            field,
            sprout,
            LOCALE,
        )?;
        if let Some(project) = project {
            self.projects
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(spec.key.clone(), project);
        }
        self.sidecars.call(&spec, method, inner).await
    }

    /// A field was deleted.
    pub fn stop_field(&self, field: &str) {
        let (sidecars, field) = (self.sidecars.clone(), field.to_owned());
        tauri::async_runtime::spawn(async move { sidecars.stop_field(&field).await });
    }

    /// A sprout's parts changed in one field.
    pub fn stop_in_field(&self, field: &str, sprout: &str) {
        let (sidecars, key) = (self.sidecars.clone(), Key::new(field, sprout));
        tauri::async_runtime::spawn(async move { sidecars.stop(&key).await });
    }
}

/// Where a sidecar stands, for the recovery panel and the status bar.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SidecarStatusDto {
    pub field: String,
    pub sprout: String,
    /// `sleeping`, `running`, `restarting`, `crashed` or `off`.
    pub state: String,
    /// While `restarting`: which restart this is.
    pub attempt: Option<u32>,
    /// While `restarting`: milliseconds until it starts again.
    pub retry_in_ms: Option<u32>,
}

fn dto(key: &Key, status: Status) -> SidecarStatusDto {
    let (state, attempt, retry_in_ms) = match status {
        Status::Sleeping => ("sleeping", None, None),
        Status::Running => ("running", None, None),
        Status::Restarting { attempt, delay } => (
            "restarting",
            Some(attempt),
            Some(u32::try_from(delay.as_millis()).unwrap_or(u32::MAX)),
        ),
        Status::Crashed => ("crashed", None, None),
        Status::Off => ("off", None, None),
    };
    SidecarStatusDto {
        field: key.field.clone(),
        sprout: key.sprout.clone(),
        state: state.into(),
        attempt,
        retry_in_ms,
    }
}

/// A sidecar's state changed (FR-12): the shell shows or hides the recovery panel.
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct SidecarChanged {
    pub status: SidecarStatusDto,
}

/// A sidecar published an event (`events.publish`): the shell hands it to the sprout's views.
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct SidecarEvent {
    pub field: String,
    pub sprout: String,
    pub topic: String,
    /// The payload as JSON text.
    pub payload: String,
}

/// Sends what sidecars do to the shell, for as long as the app runs.
pub fn forward(app: &AppHandle) {
    let state = app.state::<SidecarState>();
    let mut events = state.sidecars.subscribe();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            let event = match events.recv().await {
                Ok(event) => event,
                // Slow to read: the next status says where things stand.
                Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => return,
            };
            let sent = match event {
                Event::Status { key, status } => SidecarChanged {
                    status: dto(&key, status),
                }
                .emit(&app),
                Event::Restarted { key, after } => {
                    // The sprout's views that listen learn what the new process lost.
                    let payload =
                        serde_json::json!({ "sproutId": key.sprout, "after": after.name() });
                    if let Some(api) = app.try_state::<crate::api_cmd::ApiState>()
                        && let Err(e) =
                            api.api
                                .publish_host(&key.field, "sidecar.restarted", &payload)
                    {
                        tracing::warn!("couldn't tell a sprout its helper restarted: {e:?}");
                    }
                    Ok(())
                }
                Event::Published {
                    key,
                    topic,
                    payload,
                } => SidecarEvent {
                    field: key.field,
                    sprout: key.sprout,
                    topic,
                    payload: payload.to_string(),
                }
                .emit(&app),
                // Progress reaches views with `jobs` and `ui.progress` (L2-4b).
                Event::Progress { .. } => Ok(()),
            };
            if let Err(e) = sent {
                tracing::warn!("couldn't tell the shell about a sidecar: {e}");
            }
        }
    });
}

/// Every sidecar that has run in this session.
#[tauri::command]
#[specta::specta]
pub fn sidecars_state(state: State<'_, SidecarState>) -> Vec<SidecarStatusDto> {
    state
        .sidecars
        .statuses()
        .iter()
        .map(|(key, status)| dto(key, *status))
        .collect()
}

/// Restart (recovery panel): also turns a sidecar back on after Turn off.
#[tauri::command]
#[specta::specta]
pub fn sidecar_restart(state: State<'_, SidecarState>, field: String, sprout: String) {
    state.sidecars.restart(&Key::new(&field, &sprout));
}

/// Turn off (recovery panel): the sidecar stops and its sprout's calls to it are refused until
/// Restart.
#[tauri::command]
#[specta::specta]
pub fn sidecar_turn_off(state: State<'_, SidecarState>, field: String, sprout: String) {
    state.sidecars.turn_off(&Key::new(&field, &sprout));
}

/// A sidecar status item of the field's sprouts (srctool/croft#217): the status bar shows the
/// sidecar's state and the text of its setting, with Start and Stop.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SidecarStatusItemDto {
    pub sprout: String,
    pub sprout_name: String,
    pub part: String,
    pub id: String,
    pub label: String,
    /// A declared command the item runs when pressed.
    pub command: Option<String>,
    /// The text of the setting the item names, when it has a value.
    pub text: Option<String>,
    /// Whether the sidecar runs right now.
    pub running: bool,
    /// `sleeping` (not started yet or stopped for being idle), `running`, `restarting`,
    /// `crashed` or `off`.
    pub state: String,
}

/// The status items the field's sprouts contribute, with where their sidecars stand now.
#[tauri::command]
#[specta::specta]
pub fn sidecar_status_items(
    install: State<'_, InstallState>,
    state: State<'_, SidecarState>,
    field: String,
) -> Vec<SidecarStatusItemDto> {
    sidecar_items::status_items(&install.0, &field)
        .into_iter()
        .map(|item| {
            let status = state
                .sidecars
                .status(&Key::new(&field, &item.sprout))
                .unwrap_or(Status::Sleeping);
            SidecarStatusItemDto {
                running: status == Status::Running,
                state: dto(&Key::new(&field, &item.sprout), status).state,
                sprout: item.sprout,
                sprout_name: item.sprout_name,
                part: item.part,
                id: item.id,
                label: item.label,
                command: item.command,
                text: item.text,
            }
        })
        .collect()
}

/// Start (status bar): runs the sprout's sidecar, also after Stop or when it gave up; one that
/// already runs is left alone.
///
/// # Errors
///
/// `croft-sidecars-spec-*` when the sprout is off in the field or has no sidecar for this
/// computer.
#[tauri::command]
#[specta::specta]
pub fn sidecar_start(
    state: State<'_, SidecarState>,
    field: String,
    sprout: String,
) -> Result<(), CommandError> {
    let spec = spec_for(
        &Sprouts::new(state.paths.clone()),
        &state.paths,
        &field,
        &sprout,
        LOCALE,
    )
    .map_err(|e| CommandError {
        code: e
            .error_data()
            .and_then(|d| d.code)
            .unwrap_or_else(|| "croft-sidecars-start-failed".into()),
        message: e.message,
    })?;
    state.sidecars.start(&spec);
    Ok(())
}

/// Stop (status bar): the sidecar stops and stays stopped (calls get `-32004`) until Start.
#[tauri::command]
#[specta::specta]
pub fn sidecar_stop(state: State<'_, SidecarState>, field: String, sprout: String) {
    state.sidecars.turn_off(&Key::new(&field, &sprout));
}

/// Croft's start: runs the sidecars named by start actions in the fields open in a window.
pub fn start_at_launch(app: &AppHandle) {
    let fields: Vec<String> = app
        .try_state::<AppState>()
        .and_then(|app_state| {
            app_state.workspace.lock().ok().map(|w| {
                w.windows
                    .active_fields()
                    .into_iter()
                    .map(str::to_owned)
                    .collect()
            })
        })
        .unwrap_or_default();
    let (sidecars, paths) = {
        let state = app.state::<SidecarState>();
        (state.sidecars.clone(), state.paths.clone())
    };
    // Starting needs the async runtime, which the setup thread isn't inside.
    tauri::async_runtime::spawn(async move {
        let started = sidecar_items::start_at_launch(&sidecars, &paths, &fields, LOCALE);
        tracing::info!(
            "started {} sidecar(s) named by start actions",
            started.len()
        );
    });
}

/// Show log (recovery panel): reveals the sidecar's log file in the file manager.
#[tauri::command]
#[specta::specta]
pub fn sidecar_show_log(
    state: State<'_, SidecarState>,
    field: String,
    sprout: String,
) -> Result<(), CommandError> {
    let missing = || CommandError {
        code: "croft-sidecars-log-none".into(),
        message: "This sprout's helper hasn't run yet, so it has no log.".into(),
    };
    let log = state
        .sidecars
        .log_path(&Key::new(&field, &sprout))
        .ok_or_else(missing)?;
    if !log.exists() {
        return Err(missing());
    }
    tauri_plugin_opener::reveal_item_in_dir(log).map_err(|e| CommandError {
        code: "croft-sidecars-log-reveal".into(),
        message: e.to_string(),
    })
}

/// Stops every sidecar as the app quits, so none outlives it.
pub fn stop_all(app: &AppHandle) {
    if let Some(state) = app.try_state::<SidecarState>() {
        let sidecars = state.sidecars.clone();
        // A sidecar that ignores `shutdown` is killed after two seconds; don't wait longer.
        // The timer is made inside the runtime: this runs on the main thread, outside it.
        let _ = tauri::async_runtime::block_on(async {
            tokio::time::timeout(Duration::from_secs(5), sidecars.stop_all()).await
        });
    }
}
