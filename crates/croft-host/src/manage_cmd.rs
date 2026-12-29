// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The typed commands behind Settings › Sprouts and Configure parts (FR-21, FR-23). The logic is
//! `croft_core::manage`; this file converts types.

use croft_core::manage::{self, Row, Signer};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, State};

use crate::dock_cmd::sprouts_changed;
use crate::fields_cmd::CommandError;
use crate::install_cmd::{InstallState, ReviewPartDto};
use crate::sidecar_cmd::SidecarState;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SproutRowDto {
    pub id: String,
    pub name: String,
    pub version: String,
    pub dev: bool,
    pub icon: Option<String>,
    pub icon_art: Option<String>,
    /// The pinned signing key; `null` for an unsigned sprout or a dev folder.
    pub key: Option<String>,
    pub parts: Vec<String>,
    pub elsewhere: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SproutsPageDto {
    pub here: Vec<SproutRowDto>,
    pub others: Vec<SproutRowDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SproutPartsDto {
    pub id: String,
    pub name: String,
    pub parts: Vec<ReviewPartDto>,
    /// `null` when the sprout isn't on in the field.
    pub on: Option<Vec<String>>,
}

fn row(row: Row) -> SproutRowDto {
    SproutRowDto {
        key: match row.signer {
            Signer::Key(key) => Some(key),
            Signer::Unsigned | Signer::Dev => None,
        },
        id: row.id,
        name: row.name,
        version: row.version,
        dev: row.dev,
        icon: row.icon,
        icon_art: row.icon_art,
        parts: row.parts,
        elsewhere: row.elsewhere,
    }
}

/// Async: it reads every sprout's manifest.
#[tauri::command]
#[specta::specta]
pub async fn sprouts_page(
    state: State<'_, InstallState>,
    field: String,
) -> Result<SproutsPageDto, CommandError> {
    let page = manage::page(&state.0, &field)?;
    Ok(SproutsPageDto {
        here: page.here.into_iter().map(row).collect(),
        others: page.others.into_iter().map(row).collect(),
    })
}

#[tauri::command]
#[specta::specta]
pub fn sprouts_parts(
    state: State<'_, InstallState>,
    field: String,
    id: String,
) -> Result<SproutPartsDto, CommandError> {
    let found = manage::parts(&state.0, &field, &id)?;
    Ok(SproutPartsDto {
        id: found.id,
        name: found.name,
        parts: found.parts.into_iter().map(ReviewPartDto::from).collect(),
        on: found.on,
    })
}

/// Sets a field's parts, turning the sprout on in it if it wasn't; every window reads again.
#[tauri::command]
#[specta::specta]
pub fn sprouts_set_parts(
    app: AppHandle,
    state: State<'_, InstallState>,
    sidecars: State<'_, SidecarState>,
    field: String,
    id: String,
    parts: Vec<String>,
) -> Result<(), CommandError> {
    manage::set_parts(&state.0, &field, &id, &parts)?;
    // A part that is off must not keep its helper running (FR-23).
    sidecars.stop_in_field(&field, &id);
    sprouts_changed(&app);
    Ok(())
}
