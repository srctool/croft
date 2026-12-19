// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Reload on save (L2-21): watches the dev folders and tells the shell, which makes the sprout's
//! views again. A changed sidecar is stopped here, so its next call starts the new code.

use std::sync::Arc;

use croft_core::devwatch::{DEBOUNCE, DevWatcher};
use croft_core::paths::Paths;
use croft_core::sprouts::Sprouts;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Manager};
use tauri_specta::Event as _;

use crate::sidecar_cmd::SidecarState;

/// A dev sprout was saved: reload its views (`sidecar`: its helper was restarted too).
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct SproutDevChanged {
    pub sprout: String,
    pub sidecar: bool,
}

pub struct DevWatchState {
    watcher: Arc<DevWatcher>,
    paths: Paths,
}

impl DevWatchState {
    /// Watches the dev folders as they are in `dev-sprouts.toml` now.
    pub fn sync(&self) {
        match Sprouts::new(self.paths.clone()).dev_folders() {
            Ok(folders) => self.watcher.sync(&folders),
            Err(e) => tracing::warn!("couldn't read the dev folders: {e}"),
        }
    }
}

/// Starts watching at launch; the dev folders survive a restart because `dev-sprouts.toml` does.
pub fn start(app: &AppHandle, paths: Paths) {
    let handle = app.clone();
    let watcher = Arc::new(DevWatcher::new(DEBOUNCE, move |change| {
        if change.sidecar {
            let handle = handle.clone();
            let sprout = change.sprout.clone();
            tauri::async_runtime::spawn(async move {
                if let Some(state) = handle.try_state::<SidecarState>() {
                    state.sidecars.stop_sprout(&sprout).await;
                }
                notify(&handle, &sprout, true);
            });
        } else {
            notify(&handle, &change.sprout, false);
        }
    }));
    let state = DevWatchState { watcher, paths };
    state.sync();
    app.manage(state);
}

fn notify(app: &AppHandle, sprout: &str, sidecar: bool) {
    // The line the real-app check (`CROFT_SMOKE_HOLD`) waits for after a save.
    println!("croft: dev-reload {sprout} sidecar={sidecar}");
    let sent = SproutDevChanged {
        sprout: sprout.to_owned(),
        sidecar,
    }
    .emit(app);
    if let Err(e) = sent {
        tracing::warn!("couldn't tell the shell a dev sprout changed: {e}");
    }
}

/// A dev folder was added or taken away: watch what is there now.
pub fn resync(app: &AppHandle) {
    if let Some(state) = app.try_state::<DevWatchState>() {
        state.sync();
    }
}
