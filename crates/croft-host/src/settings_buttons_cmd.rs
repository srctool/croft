// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The typed command behind the sprouts' Settings buttons (srctool/croft#210). Pressing one is
//! `menu_run` with the command it names; this only lists them.

use croft_core::settings_buttons;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

use crate::install_cmd::InstallState;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SettingsButtonDto {
    pub sprout: String,
    pub sprout_name: String,
    pub id: String,
    pub label: String,
    pub command: String,
    /// The text of the setting the button names, when it has a value.
    pub status: Option<String>,
}

/// The buttons the field's sprouts contribute, with their status text as of now.
#[tauri::command]
#[specta::specta]
pub fn settings_buttons(install: State<'_, InstallState>, field: String) -> Vec<SettingsButtonDto> {
    settings_buttons::buttons(&install.0, &field)
        .into_iter()
        .map(|b| SettingsButtonDto {
            sprout: b.sprout,
            sprout_name: b.sprout_name,
            id: b.id,
            label: b.label,
            command: b.command,
            status: b.status,
        })
        .collect()
}
