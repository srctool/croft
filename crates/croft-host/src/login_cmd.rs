// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Start Croft at login (srctool/croft#217): the typed commands behind the Settings checkbox and
//! the system's own login item. The rules are `croft_core::login`; this holds the OS side, which
//! only runs when the user turns the setting on or off. Nothing here runs at install, on update
//! or at first start.

use std::sync::Arc;

use croft_core::login::{self, LoginItem};
use croft_core::paths::Paths;
use croft_core::settings::Settings;
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, State};

use crate::fields_cmd::CommandError;

pub struct LoginState {
    settings: Settings,
    /// `None` where Croft has no login item to offer (so the checkbox isn't shown).
    item: Option<Arc<dyn LoginItem>>,
}

impl LoginState {
    pub fn new(paths: Paths, app: &AppHandle) -> Self {
        Self {
            settings: Settings::new(paths),
            item: system::item(app),
        }
    }
}

/// macOS (a LaunchAgent) and Windows (a `Run` entry for the current user, no administrator rights),
/// both through `tauri-plugin-autostart`.
#[cfg(any(target_os = "macos", target_os = "windows"))]
mod system {
    use std::sync::Arc;

    use croft_core::login::{LoginError, LoginItem};
    use tauri::AppHandle;
    use tauri_plugin_autostart::ManagerExt;

    struct Autostart(AppHandle);

    fn refused(error: &tauri_plugin_autostart::Error) -> LoginError {
        LoginError::new(error.to_string())
    }

    impl LoginItem for Autostart {
        fn set(&self, on: bool) -> Result<(), LoginError> {
            let manager = self.0.autolaunch();
            if on {
                manager.enable()
            } else {
                manager.disable()
            }
            .map_err(|e| refused(&e))
        }

        fn is_registered(&self) -> Result<bool, LoginError> {
            self.0.autolaunch().is_enabled().map_err(|e| refused(&e))
        }
    }

    pub fn item(app: &AppHandle) -> Option<Arc<dyn LoginItem>> {
        Some(Arc::new(Autostart(app.clone())))
    }
}

/// Linux has no login item here: the checkbox isn't shown.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod system {
    use std::sync::Arc;

    use croft_core::login::LoginItem;
    use tauri::AppHandle;

    pub fn item(_: &AppHandle) -> Option<Arc<dyn LoginItem>> {
        None
    }
}

/// The plugin that registers the login item; it registers nothing until the user turns the
/// setting on.
#[cfg(any(target_os = "macos", target_os = "windows"))]
pub fn with_plugin(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    builder.plugin(tauri_plugin_autostart::init(
        tauri_plugin_autostart::MacosLauncher::LaunchAgent,
        None,
    ))
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn with_plugin(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    builder
}

fn error(code: &str, e: impl std::fmt::Display) -> CommandError {
    CommandError {
        code: code.into(),
        message: e.to_string(),
    }
}

/// The checkbox: what the user chose, and whether this computer offers it.
#[derive(Debug, Clone, Serialize, Type)]
pub struct LoginStateDto {
    pub on: bool,
    pub supported: bool,
}

fn state_of(
    settings: &Settings,
    item: Option<&dyn LoginItem>,
) -> Result<LoginStateDto, CommandError> {
    Ok(LoginStateDto {
        on: login::is_on(settings).map_err(|e| error("croft-host-login-settings", e))?,
        supported: item.is_some(),
    })
}

fn apply(settings: &Settings, item: Option<&dyn LoginItem>, on: bool) -> Result<(), CommandError> {
    let item = item.ok_or_else(|| {
        error(
            "croft-host-login-unsupported",
            "Croft can't start at login on this computer yet.",
        )
    })?;
    login::set_start_at_login(settings, item, on).map_err(|e| error("croft-host-login-set", e))
}

/// Whether Croft starts at login, and whether this computer offers the choice.
#[tauri::command]
#[specta::specta]
pub fn login_state(state: State<'_, LoginState>) -> Result<LoginStateDto, CommandError> {
    state_of(&state.settings, state.item.as_deref())
}

/// The user turned "Start Croft at login" on or off: the system's login item follows.
///
/// # Errors
///
/// `croft-host-login-unsupported` where there is no login item; `croft-host-login-set` when the
/// system refuses (the setting is left as it was).
#[tauri::command]
#[specta::specta]
pub fn login_set_start_at_login(
    state: State<'_, LoginState>,
    on: bool,
) -> Result<(), CommandError> {
    apply(&state.settings, state.item.as_deref(), on)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use croft_core::login::LoginError;

    use super::*;

    #[derive(Default)]
    struct Fake(Mutex<bool>);

    impl LoginItem for Fake {
        fn set(&self, on: bool) -> Result<(), LoginError> {
            *self.0.lock().expect("lock") = on;
            Ok(())
        }
        fn is_registered(&self) -> Result<bool, LoginError> {
            Ok(*self.0.lock().expect("lock"))
        }
    }

    fn settings() -> (Settings, tempfile::TempDir) {
        let root = tempfile::tempdir().expect("temp dir");
        (
            Settings::new(Paths::under(&root.path().join("croft"))),
            root,
        )
    }

    #[test]
    fn fr32_where_there_is_no_login_item_the_choice_is_refused_and_not_offered() {
        let (settings, _root) = settings();
        let state = state_of(&settings, None).expect("state");
        assert!(!state.supported && !state.on);
        let refused = apply(&settings, None, true).expect_err("refused");
        assert_eq!(refused.code, "croft-host-login-unsupported");
        assert!(!state_of(&settings, None).expect("state").on);
    }

    #[test]
    fn fr32_with_a_login_item_the_setting_and_the_item_follow_the_user() {
        let (settings, _root) = settings();
        let fake = Fake::default();
        let item: &dyn LoginItem = &fake;
        assert!(state_of(&settings, Some(item)).expect("state").supported);
        apply(&settings, Some(item), true).expect("on");
        assert!(state_of(&settings, Some(item)).expect("state").on);
        assert!(fake.is_registered().expect("registered"));
        apply(&settings, Some(item), false).expect("off");
        assert!(!state_of(&settings, Some(item)).expect("state").on);
        assert!(!fake.is_registered().expect("registered"));
    }
}
