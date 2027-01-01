// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! A sprout's tool windows (FR-68): `ui.openWindow` makes a separate native window that belongs to
//! the sprout and shows one of its views. One per (field, sprout, id): asking again brings it
//! forward and sends the new params. The window closes with its sprout, and the sprout is told.

use std::sync::{Mutex, PoisonError};

use croft_core::sprouts::Sprouts;
use croft_core::tools::tool_window;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use specta::Type;
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::api_cmd::ApiState;
use crate::fields_cmd::{AppState, CommandError};

struct Tool {
    label: String,
    field: String,
    sprout: String,
    id: String,
    /// The window's view answered; params wait until then so it is listening.
    ready: bool,
    pending: Option<Value>,
}

#[derive(Default)]
pub struct ToolState {
    tools: Mutex<Vec<Tool>>,
    next: Mutex<u64>,
}

impl ToolState {
    fn tools(&self) -> std::sync::MutexGuard<'_, Vec<Tool>> {
        self.tools.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What a tool window's shell needs to show its view.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ToolInfo {
    pub field: String,
    pub sprout: String,
    pub id: String,
    pub name: String,
    pub version: String,
    pub view: String,
    pub entry: String,
}

fn failed(code: &str, message: impl Into<String>) -> CommandError {
    CommandError {
        code: code.into(),
        message: message.into(),
    }
}

/// `ui.openWindow` reached the host: opens the sprout's window, or brings it forward. Windows are
/// made on the async runtime, since making one from a synchronous call can deadlock on Windows.
pub fn open(app: &AppHandle, field: String, sprout: String, params: &Value) {
    let app = app.clone();
    let id = params
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let given = params.get("params").cloned();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = open_now(&app, &field, &sprout, &id, given) {
            tracing::warn!("couldn't open the tool window {id}: {}", e.message);
        }
    });
}

fn open_now(
    app: &AppHandle,
    field: &str,
    sprout: &str,
    id: &str,
    params: Option<Value>,
) -> Result<(), CommandError> {
    let (Some(state), Some(api), Some(workspace)) = (
        app.try_state::<ToolState>(),
        app.try_state::<ApiState>(),
        app.try_state::<AppState>(),
    ) else {
        return Err(failed("croft-host-tool-state", "Croft isn't ready yet."));
    };
    let sprouts = Sprouts::new(workspace.paths.clone());
    let spec = tool_window(&sprouts, field, sprout, id).ok_or_else(|| {
        failed(
            "croft-host-tool-undeclared",
            "That tool window isn't declared.",
        )
    })?;
    let params = params.unwrap_or_else(|| serde_json::json!({}));
    let existing = {
        let mut tools = state.tools();
        match tools
            .iter_mut()
            .find(|t| t.field == field && t.sprout == sprout && t.id == id)
        {
            Some(tool) => {
                tool.pending = Some(params.clone());
                Some((tool.label.clone(), tool.ready))
            }
            None => None,
        }
    };
    if let Some((label, ready)) = existing {
        if ready {
            let _ = api
                .api
                .window_event(field, sprout, "params", id, Some(params));
        }
        if let Some(window) = app.get_webview_window(&label) {
            let _ = window.show();
            let _ = window.set_focus();
        }
        return Ok(());
    }
    let label = {
        let mut next = state.next.lock().unwrap_or_else(PoisonError::into_inner);
        *next += 1;
        format!("tool-{next}")
    };
    workspace
        .workspace
        .lock()
        .map_err(|_| CommandError::state())?
        .switch(&label, field)?;
    state.tools().push(Tool {
        label: label.clone(),
        field: field.to_owned(),
        sprout: sprout.to_owned(),
        id: id.to_owned(),
        ready: false,
        pending: Some(params),
    });
    let mut builder = WebviewWindowBuilder::new(
        app,
        &label,
        WebviewUrl::App(format!("index.html?tool={label}").into()),
    )
    .title(spec.title)
    .inner_size(
        f64::from(spec.width.unwrap_or(720)),
        f64::from(spec.height.unwrap_or(520)),
    )
    .min_inner_size(
        f64::from(spec.min_width.unwrap_or(360)),
        f64::from(spec.min_height.unwrap_or(240)),
    )
    .center();
    // A tool window keeps the system's own title bar: it has no Croft chrome of its own.
    builder = builder.decorations(true);
    if let Err(e) = builder.build() {
        state.tools().retain(|t| t.label != label);
        return Err(failed("croft-host-window-create", e.to_string()));
    }
    Ok(())
}

/// Which tool a window is, for its shell.
#[tauri::command]
#[specta::specta]
pub fn tool_window_info(
    state: State<'_, ToolState>,
    app_state: State<'_, AppState>,
    window: WebviewWindow,
) -> Result<ToolInfo, CommandError> {
    let (field, sprout, id) = {
        let tools = state.tools();
        let tool = tools
            .iter()
            .find(|t| t.label == window.label())
            .ok_or_else(|| failed("croft-host-tool-unknown", "This isn't a tool window."))?;
        (tool.field.clone(), tool.sprout.clone(), tool.id.clone())
    };
    let spec = tool_window(&Sprouts::new(app_state.paths.clone()), &field, &sprout, &id)
        .ok_or_else(|| {
            failed(
                "croft-host-tool-undeclared",
                "That tool window isn't declared.",
            )
        })?;
    Ok(ToolInfo {
        field,
        sprout,
        id,
        name: spec.name,
        version: spec.version,
        view: spec.view,
        entry: spec.entry,
    })
}

/// The window's view is up: it gets the params it was opened with (`ui.windowParams`).
#[tauri::command]
#[specta::specta]
pub fn tool_window_ready(
    state: State<'_, ToolState>,
    api: State<'_, ApiState>,
    window: WebviewWindow,
) {
    let found = {
        let mut tools = state.tools();
        tools
            .iter_mut()
            .find(|t| t.label == window.label())
            .map(|t| {
                t.ready = true;
                (
                    t.field.clone(),
                    t.sprout.clone(),
                    t.id.clone(),
                    t.pending.take(),
                )
            })
    };
    if let Some((field, sprout, id, params)) = found {
        let _ = api.api.window_event(&field, &sprout, "params", &id, params);
    }
}

/// The sprout is gone from the field: its window goes with it.
#[tauri::command]
#[specta::specta]
pub fn tool_window_close(window: WebviewWindow) {
    let _ = window.destroy();
}

/// A window closed: if it was a tool window, the sprout is told (`ui.windowClosed`).
pub fn window_closed(app: &AppHandle, label: &str) {
    let (Some(state), Some(api)) = (app.try_state::<ToolState>(), app.try_state::<ApiState>())
    else {
        return;
    };
    let gone = {
        let mut tools = state.tools();
        let at = tools.iter().position(|t| t.label == label);
        at.map(|i| tools.remove(i))
    };
    if let Some(tool) = gone {
        let _ = api
            .api
            .window_event(&tool.field, &tool.sprout, "closed", &tool.id, None);
    }
}
