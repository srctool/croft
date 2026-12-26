// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The typed commands behind Settings › Appearance. The logic is `croft_core::look`; this file
//! converts types.

use std::sync::Mutex;

use croft_core::look;
use croft_core::paths::Paths;
use croft_core::settings::Settings;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Manager as _, State};
use tauri_specta::Event as _;

use crate::fields_cmd::CommandError;

pub struct LookState(Mutex<Settings>);

impl LookState {
    pub fn new(paths: Paths) -> Self {
        Self(Mutex::new(Settings::new(paths)))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum IconShape {
    Squircle,
    Circle,
    Rounded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum IconStyle {
    Color,
    Tinted,
    Mono,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct IconLook {
    pub shape: IconShape,
    pub style: IconStyle,
}

/// The look changed: every window draws its tiles again.
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct IconLookChanged(pub IconLook);

impl From<look::IconLook> for IconLook {
    fn from(look: look::IconLook) -> Self {
        Self {
            shape: match look.shape {
                look::IconShape::Squircle => IconShape::Squircle,
                look::IconShape::Circle => IconShape::Circle,
                look::IconShape::Rounded => IconShape::Rounded,
            },
            style: match look.style {
                look::IconStyle::Color => IconStyle::Color,
                look::IconStyle::Tinted => IconStyle::Tinted,
                look::IconStyle::Mono => IconStyle::Mono,
            },
        }
    }
}

impl From<IconLook> for look::IconLook {
    fn from(look: IconLook) -> Self {
        Self {
            shape: match look.shape {
                IconShape::Squircle => look::IconShape::Squircle,
                IconShape::Circle => look::IconShape::Circle,
                IconShape::Rounded => look::IconShape::Rounded,
            },
            style: match look.style {
                IconStyle::Color => look::IconStyle::Color,
                IconStyle::Tinted => look::IconStyle::Tinted,
                IconStyle::Mono => look::IconStyle::Mono,
            },
        }
    }
}

/// The stored look, or the default when it can't be read.
pub(crate) fn current(app: &AppHandle) -> look::IconLook {
    let Some(state) = app.try_state::<LookState>() else {
        return look::IconLook::default();
    };
    let Ok(settings) = state.0.lock() else {
        return look::IconLook::default();
    };
    look::read(&settings).unwrap_or_else(|e| {
        tracing::warn!("couldn't read the icon look: {e}");
        look::IconLook::default()
    })
}

fn error(e: impl std::fmt::Display) -> CommandError {
    CommandError {
        code: "croft-host-look-settings".into(),
        message: e.to_string(),
    }
}

#[tauri::command]
#[specta::specta]
pub fn icon_look(state: State<'_, LookState>) -> Result<IconLook, CommandError> {
    let settings = state.0.lock().map_err(|_| CommandError::state())?;
    look::read(&settings).map(IconLook::from).map_err(error)
}

#[tauri::command]
#[specta::specta]
pub fn icon_look_set(
    app: AppHandle,
    state: State<'_, LookState>,
    look: IconLook,
) -> Result<(), CommandError> {
    {
        let settings = state.0.lock().map_err(|_| CommandError::state())?;
        look::write(&settings, look.into()).map_err(error)?;
    }
    crate::app_icon::apply(&app, look.into());
    if let Err(e) = IconLookChanged(look).emit(&app) {
        tracing::warn!("couldn't tell the shell the icon look changed: {e}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fr11_every_look_reaches_the_shell_in_the_words_the_core_uses() {
        for shape in ["squircle", "circle", "rounded"] {
            for style in ["color", "tinted", "mono"] {
                let word = format!("{{\"shape\":\"{shape}\",\"style\":\"{style}\"}}");
                let stored: look::IconLook = serde_json::from_str(&word).expect("core");
                let shown = IconLook::from(stored);
                assert_eq!(serde_json::to_string(&shown).expect("json"), word);
                assert_eq!(look::IconLook::from(shown), stored);
            }
        }
    }
}
