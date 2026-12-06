// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The window's layout the user set by hand, kept in the app's `settings.toml`.

use std::sync::Mutex;

use croft_core::paths::Paths;
use croft_core::settings::{Scope, SettingValue, Settings};
use tauri::State;

use crate::fields_cmd::CommandError;

const SIDE_KEY: &str = "layout.side_size";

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

/// A side panel's share of the window; anything else in the file is ignored.
fn share(value: Option<&SettingValue>) -> Option<f64> {
    match value {
        Some(SettingValue::Float(f)) if (0.05..=0.9).contains(f) => Some(*f),
        _ => None,
    }
}

/// The file tree's share of the window's width, or `None` until the user has resized it.
#[tauri::command]
#[specta::specta]
pub fn layout_side_size(state: State<'_, LayoutState>) -> Result<Option<f64>, CommandError> {
    let settings = state.0.lock().map_err(|_| CommandError::state())?;
    let value = settings.get(&Scope::Croft, SIDE_KEY).map_err(error)?;
    Ok(share(value.as_ref()))
}

#[tauri::command]
#[specta::specta]
pub fn layout_set_side_size(state: State<'_, LayoutState>, size: f64) -> Result<(), CommandError> {
    let value = SettingValue::Float(size);
    if share(Some(&value)).is_none() {
        return Ok(());
    }
    let settings = state.0.lock().map_err(|_| CommandError::state())?;
    settings.set(&Scope::Croft, SIDE_KEY, value).map_err(error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fr4_only_a_sensible_panel_size_is_used() {
        assert_eq!(share(Some(&SettingValue::Float(0.25))), Some(0.25));
        for bad in [0.0, 0.95, -1.0, f64::NAN] {
            assert_eq!(share(Some(&SettingValue::Float(bad))), None);
        }
        assert_eq!(share(Some(&SettingValue::String("0.2".into()))), None);
        assert_eq!(share(None), None);
    }
}
