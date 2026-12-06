// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The typed commands and the event for notifications (FR-9). The logic is
//! `croft_core::notifications`; this file converts types and picks the window that shows a toast.

use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use croft_core::notifications::{Event, Level, Loudness, Notice, Notifications, Source};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Manager, State};
use tauri_specta::Event as _;
use tokio::sync::broadcast::error::RecvError;

use crate::fields_cmd::CommandError;

#[derive(Default)]
pub struct NotificationsState(Mutex<Notifications>);

impl NotificationsState {
    fn lock(&self) -> Result<MutexGuard<'_, Notifications>, CommandError> {
        self.0.lock().map_err(|_| CommandError::state())
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum LevelDto {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct NoticeDto {
    pub id: u32,
    /// The sprout that posted it; `null` for Croft's own.
    pub sprout: Option<String>,
    pub level: LevelDto,
    pub title: Option<String>,
    pub message: String,
    /// `quiet`, `toast` or `sticky`.
    pub loudness: String,
    pub read: bool,
    /// Milliseconds since the Unix epoch.
    pub at: f64,
}

/// The list changed; `toast` is a new notice for the window labelled `window` to show.
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct NotificationsChanged {
    pub toast: Option<NoticeDto>,
    pub window: Option<String>,
}

impl From<&Notice> for NoticeDto {
    fn from(n: &Notice) -> Self {
        Self {
            id: n.id,
            sprout: match &n.source {
                Source::Host => None,
                Source::Sprout(id) => Some(id.clone()),
            },
            level: match n.level {
                Level::Info => LevelDto::Info,
                Level::Success => LevelDto::Success,
                Level::Warning => LevelDto::Warning,
                Level::Error => LevelDto::Error,
            },
            title: n.title.clone(),
            message: n.message.clone(),
            loudness: match n.loudness {
                Loudness::Quiet => "quiet",
                Loudness::Toast => "toast",
                Loudness::Sticky => "sticky",
            }
            .into(),
            read: n.read,
            // Exact up to 2^53 ms, far past any date that matters.
            #[allow(clippy::cast_precision_loss)]
            at: n.at as f64,
        }
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// The window in front, or any window: a toast is shown once, not in every window.
fn toast_window(app: &AppHandle) -> Option<String> {
    let windows = app.webview_windows();
    windows
        .iter()
        .find(|(_, w)| w.is_focused().unwrap_or(false))
        .or_else(|| windows.iter().next())
        .map(|(label, _)| label.clone())
}

/// Passes the core's events on to the shell until the app closes.
pub fn forward(app: &AppHandle) {
    let Ok(mut events) = app
        .state::<NotificationsState>()
        .lock()
        .map(|n| n.subscribe())
    else {
        return;
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            let toast = match events.recv().await {
                Ok(Event::Posted(n)) if n.loudness != Loudness::Quiet => Some(NoticeDto::from(&n)),
                // Lagging only means the shell should read the list again.
                Ok(_) | Err(RecvError::Lagged(_)) => None,
                Err(RecvError::Closed) => break,
            };
            let window = toast.as_ref().and_then(|_| toast_window(&app));
            if let Err(e) = (NotificationsChanged { toast, window }).emit(&app) {
                tracing::warn!("couldn't tell the shell about notifications: {e}");
            }
        }
    });
}

#[tauri::command]
#[specta::specta]
pub fn notifications_list(
    state: State<'_, NotificationsState>,
) -> Result<Vec<NoticeDto>, CommandError> {
    Ok(state.lock()?.list().map(NoticeDto::from).collect())
}

/// A notice from Croft's own shell. Sprouts post through the `ui` API, behind the broker (L2).
#[tauri::command]
#[specta::specta]
pub fn notifications_post(
    state: State<'_, NotificationsState>,
    level: LevelDto,
    title: Option<String>,
    message: String,
) -> Result<(), CommandError> {
    let level = match level {
        LevelDto::Info => Level::Info,
        LevelDto::Success => Level::Success,
        LevelDto::Warning => Level::Warning,
        LevelDto::Error => Level::Error,
    };
    state
        .lock()?
        .post(Source::Host, level, title.as_deref(), &message, now());
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn notifications_dismiss(
    state: State<'_, NotificationsState>,
    id: u32,
) -> Result<(), CommandError> {
    state.lock()?.dismiss(id);
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn notifications_clear(state: State<'_, NotificationsState>) -> Result<(), CommandError> {
    state.lock()?.clear();
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn notifications_mark_read(state: State<'_, NotificationsState>) -> Result<(), CommandError> {
    state.lock()?.mark_all_read();
    Ok(())
}
