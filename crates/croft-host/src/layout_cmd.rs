// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The window's layout the user set by hand, kept in the app's `settings.toml`.

use std::sync::Mutex;

use croft_core::paths::Paths;
use croft_core::settings::{Scope, SettingValue, Settings};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::fields_cmd::CommandError;

pub struct LayoutState(Mutex<Settings>);

impl LayoutState {
    pub fn new(paths: Paths) -> Self {
        Self(Mutex::new(Settings::new(paths)))
    }
}

fn error(e: impl std::fmt::Display) -> CommandError {
    CommandError {
        code: "croft-host-layout-settings".into(),
        message: e.to_string(),
    }
}

/// The areas of a sprout's workbench whose size the user sets.
#[derive(Debug, Clone, Copy, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum StageArea {
    Side,
    Bottom,
}

impl StageArea {
    fn key(self) -> &'static str {
        match self {
            Self::Side => "layout.stage_side_width",
            Self::Bottom => "layout.stage_bottom_height",
        }
    }

    /// The stored size in px; anything outside the area's limits is ignored.
    fn size(self, value: Option<&SettingValue>) -> Option<f64> {
        let limits = match self {
            Self::Side => 160.0..=640.0,
            Self::Bottom => 120.0..=480.0,
        };
        match value {
            Some(SettingValue::Float(f)) if limits.contains(f) => Some(*f),
            _ => None,
        }
    }
}

/// The stage's sizes in px; `None` for one the user hasn't set.
#[derive(Debug, Serialize, specta::Type)]
pub struct StageSizes {
    pub side: Option<f64>,
    pub bottom: Option<f64>,
}

#[tauri::command]
#[specta::specta]
pub fn layout_stage_sizes(state: State<'_, LayoutState>) -> Result<StageSizes, CommandError> {
    let settings = state.0.lock().map_err(|_| CommandError::state())?;
    let read = |area: StageArea| {
        let value = settings.get(&Scope::Croft, area.key()).map_err(error)?;
        Ok::<_, CommandError>(area.size(value.as_ref()))
    };
    Ok(StageSizes {
        side: read(StageArea::Side)?,
        bottom: read(StageArea::Bottom)?,
    })
}

#[tauri::command]
#[specta::specta]
pub fn layout_set_stage_size(
    state: State<'_, LayoutState>,
    area: StageArea,
    size: f64,
) -> Result<(), CommandError> {
    let value = SettingValue::Float(size);
    if area.size(Some(&value)).is_none() {
        return Ok(());
    }
    let settings = state.0.lock().map_err(|_| CommandError::state())?;
    settings
        .set(&Scope::Croft, area.key(), value)
        .map_err(error)
}

const STATUS_BAR_KEY: &str = "layout.status_bar";

/// Whether the status bar is shown; it is until the user turns it off.
#[tauri::command]
#[specta::specta]
pub fn layout_status_bar(state: State<'_, LayoutState>) -> Result<bool, CommandError> {
    let settings = state.0.lock().map_err(|_| CommandError::state())?;
    let value = settings.get(&Scope::Croft, STATUS_BAR_KEY).map_err(error)?;
    Ok(!matches!(value, Some(SettingValue::Bool(false))))
}

#[tauri::command]
#[specta::specta]
pub fn layout_set_status_bar(
    state: State<'_, LayoutState>,
    shown: bool,
) -> Result<(), CommandError> {
    let settings = state.0.lock().map_err(|_| CommandError::state())?;
    settings
        .set(&Scope::Croft, STATUS_BAR_KEY, SettingValue::Bool(shown))
        .map_err(error)
}

const COMPANION_NAMES_KEY: &str = "layout.companion_names";

/// Whether the companion rail also writes each companion's name (FR-67); glyphs alone until then.
#[tauri::command]
#[specta::specta]
pub fn layout_companion_names(state: State<'_, LayoutState>) -> Result<bool, CommandError> {
    let settings = state.0.lock().map_err(|_| CommandError::state())?;
    let value = settings
        .get(&Scope::Croft, COMPANION_NAMES_KEY)
        .map_err(error)?;
    Ok(matches!(value, Some(SettingValue::Bool(true))))
}

#[tauri::command]
#[specta::specta]
pub fn layout_set_companion_names(
    state: State<'_, LayoutState>,
    shown: bool,
) -> Result<(), CommandError> {
    let settings = state.0.lock().map_err(|_| CommandError::state())?;
    settings
        .set(
            &Scope::Croft,
            COMPANION_NAMES_KEY,
            SettingValue::Bool(shown),
        )
        .map_err(error)
}

const SWITCHER_KEY: &str = "layout.switcher";

/// Whether the sprout switcher is the round `button` (the default) or the floating `bar` (FR-66).
fn switcher_kind(value: Option<&SettingValue>) -> &'static str {
    match value {
        Some(SettingValue::String(s)) if s == "bar" => "bar",
        _ => "button",
    }
}

#[tauri::command]
#[specta::specta]
pub fn layout_switcher(state: State<'_, LayoutState>) -> Result<String, CommandError> {
    let settings = state.0.lock().map_err(|_| CommandError::state())?;
    let value = settings.get(&Scope::Croft, SWITCHER_KEY).map_err(error)?;
    Ok(switcher_kind(value.as_ref()).to_string())
}

/// `kind` is `bar` or `button`; anything else is stored as `button`.
#[tauri::command]
#[specta::specta]
pub fn layout_set_switcher(
    state: State<'_, LayoutState>,
    kind: String,
) -> Result<(), CommandError> {
    let settings = state.0.lock().map_err(|_| CommandError::state())?;
    let value = SettingValue::String(switcher_kind(Some(&SettingValue::String(kind))).to_string());
    settings
        .set(&Scope::Croft, SWITCHER_KEY, value)
        .map_err(error)
}

#[cfg(test)]
mod tests {
    #[test]
    fn fr_66_the_switcher_is_the_button_unless_the_bar_is_chosen() {
        use super::*;
        let kind = |s: &str| switcher_kind(Some(&SettingValue::String(s.into())));
        assert_eq!(switcher_kind(None), "button");
        assert_eq!(kind("bar"), "bar");
        assert_eq!(kind("button"), "button");
        assert_eq!(kind("dock"), "button");
    }

    use super::*;

    #[test]
    fn fr5_only_a_stage_size_within_its_limits_is_used() {
        let used = |area: StageArea, f| area.size(Some(&SettingValue::Float(f)));
        assert_eq!(used(StageArea::Side, 160.0), Some(160.0));
        assert_eq!(used(StageArea::Side, 640.0), Some(640.0));
        assert_eq!(used(StageArea::Bottom, 120.0), Some(120.0));
        assert_eq!(used(StageArea::Bottom, 480.0), Some(480.0));
        for bad in [159.0, 641.0, f64::NAN] {
            assert_eq!(used(StageArea::Side, bad), None);
        }
        for bad in [119.0, 481.0, f64::INFINITY] {
            assert_eq!(used(StageArea::Bottom, bad), None);
        }
        assert_eq!(StageArea::Side.size(None), None);
        assert_ne!(StageArea::Side.key(), StageArea::Bottom.key());
    }
}
