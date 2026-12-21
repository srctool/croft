// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Start Croft at login (srctool/croft#217, Farmhand M2-8). A Croft setting, off until the user
//! turns it on; the operating system's own login item is behind [`LoginItem`], so the rules here
//! never touch it and tests use a fake. Nothing is registered at install, on update or on first
//! start: only [`set_start_at_login`], which answers the user's own action, asks the system.

use crate::settings::{Scope, SettingValue, Settings, SettingsError};

/// Croft's own setting (`settings.toml`), not a sprout's.
pub const KEY: &str = "login.start_at_login";

/// The system refused to register or remove the login item.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct LoginError(String);

impl LoginError {
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

/// What can go wrong turning the setting on or off.
#[derive(Debug, thiserror::Error)]
pub enum LoginSetError {
    #[error("Croft couldn't change its login item: {0}")]
    System(#[from] LoginError),
    #[error(transparent)]
    Settings(#[from] SettingsError),
}

/// The operating system's login item for Croft: a login item on macOS, a `Run` entry on Windows (both through `tauri-plugin-autostart`).
pub trait LoginItem: Send + Sync {
    /// Registers (`true`) or removes (`false`) Croft; removing one that isn't there is not an error.
    ///
    /// # Errors
    ///
    /// The system refused.
    fn set(&self, on: bool) -> Result<(), LoginError>;

    /// Whether the system holds the item now.
    ///
    /// # Errors
    ///
    /// The system couldn't say.
    fn is_registered(&self) -> Result<bool, LoginError>;
}

/// Whether the user turned it on; off when never set or set to anything but a boolean.
///
/// # Errors
///
/// The settings file can't be read.
pub fn is_on(settings: &Settings) -> Result<bool, SettingsError> {
    Ok(matches!(
        settings.get(&Scope::Croft, KEY)?,
        Some(SettingValue::Bool(true))
    ))
}

/// The user turned it on or off: the system is asked first, and the setting changes only when it
/// agrees, so the setting never says what the system doesn't hold.
///
/// # Errors
///
/// The system refused (the setting is unchanged), or the setting can't be saved (the system is put
/// back as it was).
pub fn set_start_at_login(
    settings: &Settings,
    item: &dyn LoginItem,
    on: bool,
) -> Result<(), LoginSetError> {
    let was = is_on(settings)?;
    item.set(on)?;
    if let Err(error) = settings.set(&Scope::Croft, KEY, SettingValue::Bool(on)) {
        // Best effort: the error the user needs is the one that stopped the save.
        let _ = item.set(was);
        return Err(error.into());
    }
    Ok(())
}
