// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The hand-off of `openers.open` (L2-5, ADR-67): the window that shows the field activates the
//! chosen sprout, holds `openers.handle` until the sprout's `initialized` and sends it to the
//! opener's view. The core waits here for the shell's answer.

use std::collections::HashMap;
use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use croft_core::api::{CallError, Handoff};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use specta::Type;
use tauri::{AppHandle, Manager, State};
use tauri_specta::Event as _;

use crate::fields_cmd::{AppState, CommandError};

struct Waiting {
    window: String,
    reply: Sender<bool>,
}

#[derive(Default)]
pub struct HandoffState {
    next: Mutex<u32>,
    waiting: Mutex<HashMap<u32, Waiting>>,
}

impl HandoffState {
    fn waiting(&self) -> std::sync::MutexGuard<'_, HashMap<u32, Waiting>> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The shell of `window` shows `sprout` and hands it the resource (`openers.handle`).
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct HandoffAsked {
    pub window: String,
    pub id: u32,
    pub field: String,
    pub sprout: String,
    /// The `openers.handle` params as JSON text.
    pub params: String,
}

/// How long the sprout has to start and answer (a sprout that was frozen starts again first).
const WAIT: Duration = Duration::from_secs(20);

pub struct HostHandoff(pub AppHandle);

impl Handoff for HostHandoff {
    fn handle(&self, field: &str, sprout: &str, params: &Value) -> Result<bool, CallError> {
        let window = self.0.try_state::<AppState>().and_then(|state| {
            state
                .workspace
                .lock()
                .ok()
                .and_then(|w| w.windows.windows_of(field).into_iter().next())
        });
        let (Some(state), Some(window)) = (self.0.try_state::<HandoffState>(), window) else {
            // No window shows the field: nobody can show the resource.
            return Ok(false);
        };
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
        let asked = HandoffAsked {
            window,
            id,
            field: field.to_owned(),
            sprout: sprout.to_owned(),
            params: params.to_string(),
        };
        if let Err(e) = asked.emit(&self.0) {
            tracing::warn!("couldn't hand a resource to a sprout: {e}");
            state.waiting().remove(&id);
            return Ok(false);
        }
        let handled = answer.recv_timeout(WAIT).unwrap_or(false);
        state.waiting().remove(&id);
        Ok(handled)
    }
}

/// A window that closes answers what waits in it with no.
pub fn window_closed(app: &AppHandle, window: &str) {
    let Some(state) = app.try_state::<HandoffState>() else {
        return;
    };
    state.waiting().retain(|_, w| {
        let gone = w.window == window;
        if gone {
            let _ = w.reply.send(false);
        }
        !gone
    });
}

/// The shell's answer: whether the sprout took the resource.
#[tauri::command]
#[specta::specta]
pub fn openers_handled(
    state: State<'_, HandoffState>,
    id: u32,
    handled: bool,
) -> Result<(), CommandError> {
    let waiting = state.waiting().remove(&id).ok_or_else(|| CommandError {
        code: "croft-openers-handled-gone".into(),
        message: "That hand-off was already answered.".into(),
    })?;
    let _ = waiting.reply.send(handled);
    Ok(())
}
