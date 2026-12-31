// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The companion rail and area, and the integrations page (L2-10, FR-48, ADR-52 to ADR-54). The
//! decisions are `croft_core::companions`; here they're typed commands. A project remembers its
//! companion in its state file; with no project open nothing is kept.

use croft_core::companions::{self, CompanionState, Mode};
use croft_core::installer::InstallerError;
use croft_core::projects::StateStore;
use croft_core::sprouts::Sprouts;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

use crate::fields_cmd::CommandError;
use crate::install_cmd::InstallState;

/// A sprout showed or hid its companion (`companions.show`): the shell reads them again.
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct CompanionsChanged {
    pub field: String,
    /// Focus the sprout that was focused before the one that asked (`companions.dock`).
    pub focus_previous: bool,
    /// Focus this sprout (`companions.openWorkbench`).
    pub focus_sprout: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct CompanionDto {
    /// `sprout/id`.
    pub key: String,
    pub sprout: String,
    pub sprout_name: String,
    pub version: String,
    pub title: String,
    pub entry: String,
    /// The sprout's icon and tile art (SVG source), or `None` to draw its initial.
    pub icon: Option<String>,
    pub icon_art: Option<String>,
    /// The companion's own one-colour glyph (SVG source), if it declared one.
    pub glyph: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct CompanionsDto {
    /// One rail icon each, in the order the sprouts are listed.
    pub rail: Vec<CompanionDto>,
    /// The one that shows beside the focused sprout now.
    pub shown: Option<String>,
    pub keep_open: bool,
    /// `docked` or `collapsed`.
    pub mode: String,
    pub width: Option<u32>,
    /// The last one used, for the toggle key.
    pub last: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct IntegrationDto {
    pub provider: String,
    pub provider_name: String,
    pub partner: String,
    pub partner_name: String,
    pub interface: String,
    pub on: bool,
}

fn failed<E: Into<InstallerError>>(e: E) -> CommandError {
    e.into().into()
}

fn state_error(e: impl std::fmt::Display) -> CommandError {
    CommandError {
        code: "croft-host-companions-state".into(),
        message: format!("The companion's state couldn't be kept: {e}"),
    }
}

fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Docked => "docked",
        Mode::Collapsed => "collapsed",
    }
}

fn load(
    paths: &croft_core::paths::Paths,
    field: &str,
    project: Option<&str>,
) -> (StateStore, CompanionState) {
    let store = StateStore::new(paths.clone());
    let state = project
        .and_then(|project| store.load(field, project).ok())
        .map(|saved| saved.companion)
        .unwrap_or_default();
    (store, state)
}

fn dto(
    sprouts: &Sprouts,
    field: &str,
    state: &CompanionState,
    focused: Option<&str>,
) -> Result<CompanionsDto, CommandError> {
    let list = companions::list(sprouts, field).map_err(failed)?;
    let integrations = companions::integrations(sprouts, field).map_err(failed)?;
    let shown =
        companions::shown(&list, &integrations, state, focused).map(companions::Companion::key);
    let listed: Vec<companions::Companion> = companions::rail(&list, &integrations, state, focused)
        .into_iter()
        .cloned()
        .collect();
    Ok(CompanionsDto {
        rail: listed
            .into_iter()
            .map(|c| CompanionDto {
                key: c.key(),
                sprout: c.sprout,
                sprout_name: c.sprout_name,
                version: c.version,
                title: c.title,
                entry: c.entry,
                icon: c.icon,
                icon_art: c.icon_art,
                glyph: c.glyph,
            })
            .collect(),
        shown,
        keep_open: state.keep_open,
        mode: mode_name(state.mode).into(),
        width: state.width,
        last: state.last.clone(),
    })
}

/// What changed in the companion area, from the shell.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CompanionChange {
    /// The rail icon (or its key) was used.
    Toggle {
        key: String,
    },
    KeepOpen {
        on: bool,
    },
    /// `docked` or `collapsed`.
    Mode {
        mode: String,
    },
    Width {
        width: u32,
    },
}

/// The rail and what shows beside the focused sprout.
#[tauri::command]
#[specta::specta]
pub fn companions_view(
    install: State<'_, InstallState>,
    field: String,
    project: Option<String>,
    focused: Option<String>,
) -> Result<CompanionsDto, CommandError> {
    let (_, state) = load(&install.0, &field, project.as_deref());
    dto(
        &Sprouts::new(install.0.clone()),
        &field,
        &state,
        focused.as_deref(),
    )
}

/// Opens, closes or adjusts the companion area, and answers with what shows now.
#[tauri::command]
#[specta::specta]
pub fn companions_change(
    install: State<'_, InstallState>,
    field: String,
    project: Option<String>,
    focused: Option<String>,
    change: CompanionChange,
) -> Result<CompanionsDto, CommandError> {
    let sprouts = Sprouts::new(install.0.clone());
    let (store, mut state) = load(&install.0, &field, project.as_deref());
    let list = companions::list(&sprouts, &field).map_err(failed)?;
    let integrations = companions::integrations(&sprouts, &field).map_err(failed)?;
    match change {
        CompanionChange::Toggle { key } => {
            companions::toggle(&mut state, &list, &integrations, focused.as_deref(), &key);
        }
        CompanionChange::KeepOpen { on } => state.keep_open = on,
        CompanionChange::Mode { mode } => {
            state.mode = if mode == "collapsed" {
                Mode::Collapsed
            } else {
                Mode::Docked
            };
        }
        CompanionChange::Width { width } => companions::set_width(&mut state, width),
    }
    if let Some(project) = project.as_deref() {
        let mut saved = store.load(&field, project).map_err(state_error)?;
        saved.companion = state.clone();
        store.save(&field, project, &saved).map_err(state_error)?;
    }
    dto(&sprouts, &field, &state, focused.as_deref())
}

/// The integrations available in the field, for Settings › Integrations.
#[tauri::command]
#[specta::specta]
pub fn integrations_list(
    install: State<'_, InstallState>,
    field: String,
) -> Result<Vec<IntegrationDto>, CommandError> {
    Ok(
        companions::integrations(&Sprouts::new(install.0.clone()), &field)
            .map_err(failed)?
            .into_iter()
            .map(|i| IntegrationDto {
                provider: i.provider,
                provider_name: i.provider_name,
                partner: i.partner,
                partner_name: i.partner_name,
                interface: i.interface,
                on: i.on,
            })
            .collect(),
    )
}

/// Turns one integration on or off in the field.
#[tauri::command]
#[specta::specta]
pub fn integrations_set(
    install: State<'_, InstallState>,
    field: String,
    provider: String,
    partner: String,
    on: bool,
) -> Result<(), CommandError> {
    companions::set_integration(
        &Sprouts::new(install.0.clone()),
        &field,
        &provider,
        &partner,
        on,
    )
    .map_err(failed)
}
