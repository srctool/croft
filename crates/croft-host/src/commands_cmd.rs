// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The typed command that lists what the palette offers (FR-10).

use std::sync::Mutex;

use croft_core::commands::Registry;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

use crate::fields_cmd::CommandError;

pub struct CommandsState(pub Mutex<Registry>);

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct CommandDto {
    pub id: String,
    pub title: String,
    pub source: String,
}

#[tauri::command]
#[specta::specta]
pub fn commands_list(state: State<'_, CommandsState>) -> Result<Vec<CommandDto>, CommandError> {
    let registry = state.0.lock().map_err(|_| CommandError::state())?;
    Ok(registry
        .list()
        .into_iter()
        .map(|c| CommandDto {
            id: c.id.clone(),
            title: c.title.clone(),
            source: c.source.clone(),
        })
        .collect())
}
