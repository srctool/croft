// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The typed command behind the sprouts' Settings buttons (srctool/croft#210). Pressing one is
//! `menu_run` with the command it names; this only lists them.

use croft_core::settings::{Change, Scope};
use croft_core::{settings_buttons, settings_items};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

use crate::api_cmd::ApiState;
use crate::fields_cmd::CommandError;
use crate::install_cmd::InstallState;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SettingsButtonDto {
    pub sprout: String,
    pub sprout_name: String,
    pub id: String,
    pub label: String,
    pub command: String,
    /// The text of the setting the button names, when it has a value.
    pub status: Option<String>,
}

/// The buttons the field's sprouts contribute, with their status text as of now.
#[tauri::command]
#[specta::specta]
pub fn settings_buttons(install: State<'_, InstallState>, field: String) -> Vec<SettingsButtonDto> {
    settings_buttons::buttons(&install.0, &field)
        .into_iter()
        .map(|b| SettingsButtonDto {
            sprout: b.sprout,
            sprout_name: b.sprout_name,
            id: b.id,
            label: b.label,
            command: b.command,
            status: b.status,
        })
        .collect()
}

/// A setting of a sprout that holds a value (srctool/croft#252), as the Settings page draws it.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SettingsItemDto {
    pub sprout: String,
    pub sprout_name: String,
    pub key: String,
    pub label: String,
    /// `number`, `text`, `path`, `choice` or `switch`.
    pub kind: String,
    /// The value now (the default until the user sets one), as JSON text.
    pub value: String,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    pub options: Vec<SettingsOptionDto>,
    /// For a path: `file` or `folder`.
    pub mode: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SettingsOptionDto {
    pub value: String,
    pub label: String,
}

fn value_json(value: &settings_items::ItemValue) -> String {
    match value {
        settings_items::ItemValue::Bool(b) => serde_json::json!(b),
        settings_items::ItemValue::Number(n) => settings_items::number_json(*n),
        settings_items::ItemValue::Text(t) => serde_json::json!(t),
    }
    .to_string()
}

/// The values the field's sprouts let the user set.
#[tauri::command]
#[specta::specta]
pub fn settings_items(install: State<'_, InstallState>, field: String) -> Vec<SettingsItemDto> {
    settings_items::items(&install.0, &field)
        .into_iter()
        .map(|i| SettingsItemDto {
            sprout: i.sprout,
            sprout_name: i.sprout_name,
            key: i.key,
            label: i.label,
            kind: i.kind.name().to_owned(),
            value: value_json(&i.value),
            min: i.min,
            max: i.max,
            step: i.step,
            options: i
                .options
                .into_iter()
                .map(|(value, label)| SettingsOptionDto { value, label })
                .collect(),
            mode: i.mode,
        })
        .collect()
}

/// Saves what the user chose (`value` is JSON text) and tells the sprout with `settings.changed`.
#[tauri::command]
#[specta::specta]
pub fn settings_set(
    install: State<'_, InstallState>,
    api: State<'_, ApiState>,
    field: String,
    sprout: String,
    key: String,
    value: String,
) -> Result<(), CommandError> {
    let parsed: serde_json::Value = serde_json::from_str(&value).map_err(|_| CommandError {
        code: "croft-host-settings-set-badValue".into(),
        message: "That value isn't valid.".into(),
    })?;
    let item = match parsed {
        serde_json::Value::Bool(b) => settings_items::ItemValue::Bool(b),
        serde_json::Value::Number(n) => {
            settings_items::ItemValue::Number(n.as_f64().unwrap_or(f64::NAN))
        }
        serde_json::Value::String(t) => settings_items::ItemValue::Text(t),
        _ => {
            return Err(CommandError {
                code: "croft-host-settings-set-badValue".into(),
                message: "That value isn't valid.".into(),
            });
        }
    };
    settings_items::set(&install.0, &field, &sprout, &key, &item).map_err(|e| CommandError {
        code: match e {
            settings_items::SetError::Unknown => "croft-host-settings-set-unknown",
            settings_items::SetError::Invalid(_) => "croft-host-settings-set-invalid",
            settings_items::SetError::Failed => "croft-host-settings-set-failed",
        }
        .into(),
        message: e.to_string(),
    })?;
    api.api.setting_changed(&Change {
        scope: Scope::SproutInField { field, sprout },
        key,
    });
    Ok(())
}
