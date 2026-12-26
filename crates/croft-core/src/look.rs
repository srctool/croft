// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! How sprout tiles and Croft's own icon look: one shape and one style for the whole app, kept in
//! `settings.toml`.

use serde::{Deserialize, Serialize};

use crate::settings::{Scope, SettingValue, Settings, SettingsError};

const SHAPE_KEY: &str = "look.iconShape";
const STYLE_KEY: &str = "look.iconStyle";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IconShape {
    #[default]
    Squircle,
    Circle,
    Rounded,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IconStyle {
    #[default]
    Color,
    Tinted,
    Mono,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct IconLook {
    pub shape: IconShape,
    pub style: IconStyle,
}

/// The stored look. The file is the user's, so a value that means nothing is that field's default
/// rather than an error.
///
/// # Errors
///
/// A settings file that can't be read or isn't TOML.
pub fn read(settings: &Settings) -> Result<IconLook, SettingsError> {
    Ok(IconLook {
        shape: stored(settings, SHAPE_KEY)?,
        style: stored(settings, STYLE_KEY)?,
    })
}

/// # Errors
///
/// A settings file that can't be read or written; nothing is changed then.
pub fn write(settings: &Settings, look: IconLook) -> Result<(), SettingsError> {
    settings.set_many(
        &Scope::Croft,
        vec![
            (SHAPE_KEY.to_owned(), text(look.shape)),
            (STYLE_KEY.to_owned(), text(look.style)),
        ],
    )
}

fn stored<T: Default + for<'de> Deserialize<'de>>(
    settings: &Settings,
    key: &str,
) -> Result<T, SettingsError> {
    Ok(match settings.get(&Scope::Croft, key)? {
        Some(SettingValue::String(word)) => serde_json::from_value(word.into()).unwrap_or_default(),
        _ => T::default(),
    })
}

/// The word serde writes for a unit variant.
fn text(value: impl Serialize) -> SettingValue {
    let word = serde_json::to_value(value).ok();
    SettingValue::String(
        word.as_ref()
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned(),
    )
}
