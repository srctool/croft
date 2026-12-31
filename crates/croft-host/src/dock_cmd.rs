// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The typed commands behind the sprout dock and its context menu (FR-3). The logic is
//! `croft_core::dock` and `croft_core::sprouts`; this file converts types.

use croft_core::dock::{Dock, DockPrefs};
use croft_core::installer::InstallerError;
use croft_core::sprouts::Sprouts;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, State};
use tauri_specta::Event as _;

use crate::broker_cmd::BrokerState;
use crate::fields_cmd::CommandError;
use crate::install_cmd::InstallState;
use crate::lifecycle_cmd;
use crate::sidecar_cmd::SidecarState;

/// A sprout was installed, turned off or removed: every window reads its dock again.
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct SproutsChanged;

pub fn sprouts_changed(app: &AppHandle) {
    // A dev folder may have come or gone.
    crate::devwatch_cmd::resync(app);
    if let Err(e) = SproutsChanged.emit(app) {
        tracing::warn!("couldn't tell the shell the sprouts changed: {e}");
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct DockPrefsDto {
    pub order: Vec<String>,
    /// The button's place as fractions of the window; `null` until it was moved.
    pub x: Option<f64>,
    pub y: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct DockItemDto {
    pub id: String,
    pub name: String,
    pub dev: bool,
    /// SVG source, or `null` to draw the initial.
    pub icon: Option<String>,
    /// SVG source of the color tile art, if the sprout has any.
    pub icon_art: Option<String>,
    /// Whether the sprout works only while a project is open.
    pub needs_project: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct DockDto {
    pub prefs: DockPrefsDto,
    pub items: Vec<DockItemDto>,
}

fn fail(e: croft_core::sprouts::SproutsError) -> CommandError {
    InstallerError::from(e).into()
}

#[tauri::command]
#[specta::specta]
pub fn dock_state(state: State<'_, InstallState>, field: String) -> Result<DockDto, CommandError> {
    let dock = Dock::new(state.0.clone());
    let prefs = dock.prefs(&field).map_err(fail)?;
    let items = dock.items(&field).map_err(fail)?;
    Ok(DockDto {
        prefs: DockPrefsDto {
            order: prefs.order,
            x: prefs.position.map(|(x, _)| x),
            y: prefs.position.map(|(_, y)| y),
        },
        items: items
            .into_iter()
            .map(|item| DockItemDto {
                id: item.id,
                name: item.name,
                dev: item.dev,
                icon: item.icon,
                icon_art: item.icon_art,
                needs_project: item.needs_project,
            })
            .collect(),
    })
}

#[tauri::command]
#[specta::specta]
pub fn dock_save(
    state: State<'_, InstallState>,
    field: String,
    prefs: DockPrefsDto,
) -> Result<(), CommandError> {
    let prefs = DockPrefs {
        order: prefs.order,
        position: prefs.x.zip(prefs.y),
    };
    Dock::new(state.0.clone())
        .set_prefs(&field, &prefs)
        .map_err(fail)
}

/// "Disable in this field": settings and data stay.
#[tauri::command]
#[specta::specta]
pub fn sprouts_disable(
    app: AppHandle,
    state: State<'_, InstallState>,
    sidecars: State<'_, SidecarState>,
    field: String,
    id: String,
) -> Result<(), CommandError> {
    Sprouts::new(state.0.clone())
        .disable(&field, &id)
        .map_err(fail)?;
    sidecars.stop_in_field(&field, &id);
    sprouts_changed(&app);
    Ok(())
}

/// Removes the sprout from the machine; the shell asks first. Async: it deletes folders.
#[tauri::command]
#[specta::specta]
pub async fn sprouts_uninstall(
    app: AppHandle,
    state: State<'_, InstallState>,
    broker: State<'_, BrokerState>,
    sidecars: State<'_, SidecarState>,
    api: State<'_, crate::api_cmd::ApiState>,
    id: String,
) -> Result<(), CommandError> {
    // First, and waited for: Windows can't delete a program that is running.
    sidecars.sidecars.stop_sprout(&id).await;
    // Its secrets go from the keychain with it.
    Sprouts::new(state.0.clone())
        .uninstall(&id, api.api.as_ref())
        .map_err(fail)?;
    broker.broker.forget_sprout(&id)?;
    api.api.images_forget_sprout(&id);
    lifecycle_cmd::forget(&app, &id);
    sprouts_changed(&app);
    Ok(())
}
