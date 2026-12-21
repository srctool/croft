// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The buttons sprouts put on the Settings page (`contributes.settings` with `kind = "button"`,
//! srctool/croft#210). Pressing one runs a command the sprout declared; its optional `status`
//! names a setting whose value is shown beside it as text.

use serde_json::Value;

use crate::paths::Paths;
use crate::settings::{Scope, SettingValue, Settings};
use crate::sprouts::Sprouts;

/// One button of one sprout that is on in the field (only parts that are on contribute).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsButton {
    pub sprout: String,
    pub sprout_name: String,
    pub id: String,
    pub label: String,
    /// A declared command: what pressing the button runs.
    pub command: String,
    /// The setting shown as text, when the entry names one and it has a value.
    pub status: Option<String>,
}

/// The buttons of the field's sprouts, in the order the sprouts and their entries are declared.
#[must_use]
pub fn buttons(paths: &Paths, field: &str) -> Vec<SettingsButton> {
    let sprouts = Sprouts::new(paths.clone());
    let settings = Settings::new(paths.clone());
    let Ok(on) = sprouts.enabled_in(field) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for enabled in on {
        let (Ok(installed), Ok(contributes)) = (
            sprouts.get(&enabled.id),
            sprouts.contributions(field, &enabled.id),
        ) else {
            continue;
        };
        let entries = contributes
            .get("settings")
            .and_then(Value::as_array)
            .into_iter()
            .flatten();
        for entry in entries {
            let text = |key: &str| entry.get(key).and_then(Value::as_str).map(str::to_owned);
            if text("kind").as_deref() != Some("button") {
                continue;
            }
            let (Some(id), Some(label), Some(command)) =
                (text("id"), text("label"), text("command"))
            else {
                continue;
            };
            let status =
                text("status").and_then(|key| status_text(&settings, field, &enabled.id, &key));
            out.push(SettingsButton {
                sprout: enabled.id.clone(),
                sprout_name: installed.name.clone(),
                id,
                label,
                command,
                status,
            });
        }
    }
    out
}

/// The value of a sprout's setting as the text shown beside a button or status item.
pub(crate) fn status_text(
    settings: &Settings,
    field: &str,
    sprout: &str,
    key: &str,
) -> Option<String> {
    let scope = Scope::SproutInField {
        field: field.to_owned(),
        sprout: sprout.to_owned(),
    };
    match settings.get(&scope, key).ok().flatten()? {
        SettingValue::String(s) => Some(s),
        SettingValue::Bool(b) => Some(b.to_string()),
        SettingValue::Integer(i) => Some(i.to_string()),
        SettingValue::Float(f) => Some(f.to_string()),
    }
}
