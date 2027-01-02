// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The host-drawn UI of the plugin API (L2-4e): what waits for the user (`ui.quickPick`,
//! `ui.input`, `ui.confirm`, `ui.resourceMenu`), full screen, and the system clipboard. The rules
//! are `croft_core::api`; this file asks the window that shows the field and waits for its answer.

use std::collections::HashMap;
use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use croft_core::api::{Clipboard, Presenter};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use specta::Type;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_specta::Event as _;

use crate::api_cmd::{ApiNotice, ApiState};
use crate::fields_cmd::{AppState, CommandError};

/// A question that waits: the window it is in, the sprout's view that asked, and the way back.
struct Waiting {
    window: String,
    reply: Sender<Option<Value>>,
}

#[derive(Default)]
pub struct UiState {
    next: Mutex<u32>,
    waiting: Mutex<HashMap<u32, Waiting>>,
    /// The sprout whose view fills each window, by window label.
    full: Mutex<HashMap<String, (String, String)>>,
}

impl UiState {
    fn waiting(&self) -> std::sync::MutexGuard<'_, HashMap<u32, Waiting>> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn full(&self) -> std::sync::MutexGuard<'_, HashMap<String, (String, String)>> {
        self.full.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The shell draws this in `window`: a picker, an input, a confirmation, the resource menu, or
/// (kind `fullScreen`) a check that the view may fill the window.
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct UiAsked {
    pub window: String,
    pub id: u32,
    pub field: String,
    pub sprout: String,
    pub kind: String,
    /// The call's params as JSON text.
    pub params: String,
}

/// Something that needs no answer: a toast, progress, a badge or a status item.
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct UiShown {
    pub field: String,
    pub sprout: String,
    pub kind: String,
    /// The call's params as JSON text.
    pub params: String,
}

/// Full screen began or ended for a window; the shell shows or hides the hint.
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct FullScreenChanged {
    pub window: String,
    pub on: bool,
}

/// How long a call waits for the user.
const WAIT: Duration = Duration::from_secs(10 * 60);

pub struct HostPresenter(pub AppHandle);

impl HostPresenter {
    fn window_of(&self, field: &str) -> Option<String> {
        self.0.try_state::<AppState>().and_then(|state| {
            state
                .workspace
                .lock()
                .ok()
                .and_then(|w| w.windows.windows_of(field).into_iter().next())
        })
    }

    fn wait(
        &self,
        field: &str,
        sprout: &str,
        kind: &str,
        params: &Value,
    ) -> Option<(String, Value)> {
        let state = self.0.try_state::<UiState>()?;
        let window = self.window_of(field)?;
        let (reply, answer) = mpsc::channel();
        let id = {
            let mut next = state.next.lock().unwrap_or_else(PoisonError::into_inner);
            *next += 1;
            *next
        };
        state.waiting().insert(
            id,
            Waiting {
                window: window.clone(),
                reply,
            },
        );
        let asked = UiAsked {
            window: window.clone(),
            id,
            field: field.to_owned(),
            sprout: sprout.to_owned(),
            kind: kind.to_owned(),
            params: params.to_string(),
        };
        if let Err(e) = asked.emit(&self.0) {
            tracing::warn!("couldn't show a question: {e}");
            state.waiting().remove(&id);
            return None;
        }
        let result = answer.recv_timeout(WAIT).unwrap_or_default();
        state.waiting().remove(&id);
        result.map(|value| (window, value))
    }
}

impl Presenter for HostPresenter {
    fn ask(&self, field: &str, sprout: &str, kind: &'static str, params: &Value) -> Option<Value> {
        self.wait(field, sprout, kind, params)
            .map(|(_, value)| value)
    }

    fn full_screen(&self, field: &str, sprout: &str, on: bool) -> bool {
        // The shell knows which view has focus and is visible; it answers yes or no.
        let Some((window, _)) = self.wait(field, sprout, "fullScreen", &json!({ "on": on })) else {
            return false;
        };
        set_full_screen(&self.0, &window, field, sprout, on);
        true
    }
}

/// Enters or leaves full screen for `window` and tells the sprout's views.
fn set_full_screen(app: &AppHandle, window: &str, field: &str, sprout: &str, on: bool) {
    let Some(state) = app.try_state::<UiState>() else {
        return;
    };
    let was = state.full().contains_key(window);
    if on == was {
        return;
    }
    if on {
        state
            .full()
            .insert(window.to_owned(), (field.to_owned(), sprout.to_owned()));
    } else {
        state.full().remove(window);
    }
    if let Some(w) = app.get_webview_window(window)
        && let Err(e) = w.set_fullscreen(on)
    {
        tracing::warn!("couldn't change full screen: {e}");
    }
    let _ = FullScreenChanged {
        window: window.to_owned(),
        on,
    }
    .emit(app);
    let _ = ApiNotice {
        field: field.to_owned(),
        sprout: sprout.to_owned(),
        method: "ui.fullScreenChanged".into(),
        params: json!({ "on": on }).to_string(),
        from: None,
    }
    .emit(app);
}

/// A window that closes takes its questions (they are answered no) and its full screen with it.
pub fn window_closed(app: &AppHandle, window: &str) {
    let Some(state) = app.try_state::<UiState>() else {
        return;
    };
    state.waiting().retain(|_, w| {
        let gone = w.window == window;
        if gone {
            let _ = w.reply.send(None);
        }
        !gone
    });
    state.full().remove(window);
}

/// The shell's answer to a [`UiAsked`]; `null` is a dismissal (or, for `fullScreen`, a no).
#[tauri::command]
#[specta::specta]
pub fn ui_answer(
    state: State<'_, UiState>,
    id: u32,
    answer: Option<String>,
) -> Result<(), CommandError> {
    let waiting = state.waiting().remove(&id).ok_or_else(|| CommandError {
        code: "croft-ui-answer-gone".into(),
        message: "That question was already answered.".into(),
    })?;
    let value = answer.and_then(|text| serde_json::from_str::<Value>(&text).ok());
    let _ = waiting.reply.send(value);
    Ok(())
}

/// The user used a sprout's tab strip: `kind` is `activated`, `closed` (both with the tab's `id`)
/// or `requested` (the + button), and the sprout is told.
#[tauri::command]
#[specta::specta]
pub fn ui_tab_event(
    api: State<'_, crate::api_cmd::ApiState>,
    field: String,
    sprout: String,
    kind: String,
    id: Option<String>,
) -> Result<(), CommandError> {
    api.api
        .tab_event(&field, &sprout, &kind, id.as_deref())
        .map_err(|e| CommandError {
            code: "croft-ui-tabEvent-invalid".into(),
            message: e.message,
        })
}

/// The user pressed Shift twice with the focus outside the sprout's views: the sprout is told.
#[tauri::command]
#[specta::specta]
pub fn ui_double_shift(api: State<'_, crate::api_cmd::ApiState>, field: String, sprout: String) {
    api.api.double_shift(&field, &sprout);
}

/// The user left full screen with Esc: the sprout is told.
#[tauri::command]
#[specta::specta]
pub fn ui_exit_full_screen(app: AppHandle, window: String) {
    let Some(state) = app.try_state::<UiState>() else {
        return;
    };
    let who = state.full().get(&window).cloned();
    if let Some((field, sprout)) = who {
        set_full_screen(&app, &window, &field, &sprout, false);
    }
}

/// The system clipboard, text only at first.
pub struct HostClipboard(pub AppHandle);

impl Clipboard for HostClipboard {
    fn write_text(&self, text: &str) -> Result<(), String> {
        self.0
            .clipboard()
            .write_text(text.to_owned())
            .map_err(|e| e.to_string())
    }

    fn read_text(&self) -> Result<Option<String>, String> {
        // An empty clipboard and one with an image both read as no text.
        Ok(self
            .0
            .clipboard()
            .read_text()
            .ok()
            .filter(|t| !t.is_empty()))
    }
}

/// Hands the API what it draws with.
pub fn install(app: &AppHandle, api: &ApiState) {
    api.api
        .set_presenter(std::sync::Arc::new(HostPresenter(app.clone())));
    api.api
        .set_clipboard(std::sync::Arc::new(HostClipboard(app.clone())));
}
