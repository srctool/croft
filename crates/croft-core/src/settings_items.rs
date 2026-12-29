// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The settings sprouts put on the Settings page beside their buttons (`contributes.settings` with
//! `kind` = `number`, `text`, `path`, `choice` or `switch`, srctool/croft#252). Croft keeps the
//! values in the field's settings (the sprout's `SproutInField` scope), a sprout reads them with
//! `settings.get` (the declared `default` when the user hasn't changed one) and hears
//! `settings.changed` when one changes.

use serde_json::Value;

use crate::paths::Paths;
use crate::settings::{Scope, SettingValue, Settings};
use crate::sprouts::Sprouts;

/// What a setting holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Number,
    Text,
    Path,
    Choice,
    Switch,
}

impl Kind {
    fn of(name: &str) -> Option<Self> {
        Some(match name {
            "number" => Self::Number,
            "text" => Self::Text,
            "path" => Self::Path,
            "choice" => Self::Choice,
            "switch" => Self::Switch,
            _ => return None,
        })
    }

    /// The `kind` as the manifest spells it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Number => "number",
            Self::Text => "text",
            Self::Path => "path",
            Self::Choice => "choice",
            Self::Switch => "switch",
        }
    }
}

/// A value as the Settings page and a sprout see it.
#[derive(Debug, Clone, PartialEq)]
pub enum ItemValue {
    Bool(bool),
    Number(f64),
    Text(String),
}

/// One setting of one sprout that is on in the field.
#[derive(Debug, Clone, PartialEq)]
pub struct SettingsItem {
    pub sprout: String,
    pub sprout_name: String,
    pub key: String,
    pub label: String,
    pub kind: Kind,
    pub default: ItemValue,
    /// What the user set, or the default.
    pub value: ItemValue,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    /// For a choice: `(value, label)`.
    pub options: Vec<(String, String)>,
    /// For a path: `file` or `folder`.
    pub mode: Option<String>,
}

fn declared(entry: &Value) -> Option<(Kind, String, String)> {
    let text = |key: &str| entry.get(key).and_then(Value::as_str).map(str::to_owned);
    Some((Kind::of(&text("kind")?)?, text("key")?, text("label")?))
}

/// The default a declaration gives, when it is of the kind's type.
fn default_of(kind: Kind, entry: &Value) -> Option<ItemValue> {
    let default = entry.get("default")?;
    match kind {
        Kind::Number => default.as_f64().map(ItemValue::Number),
        Kind::Switch => default.as_bool().map(ItemValue::Bool),
        Kind::Text | Kind::Path | Kind::Choice => {
            default.as_str().map(|s| ItemValue::Text(s.to_owned()))
        }
    }
}

fn from_stored(kind: Kind, stored: SettingValue) -> Option<ItemValue> {
    match (kind, stored) {
        (Kind::Switch, SettingValue::Bool(b)) => Some(ItemValue::Bool(b)),
        #[allow(clippy::cast_precision_loss)]
        (Kind::Number, SettingValue::Integer(i)) => Some(ItemValue::Number(i as f64)),
        (Kind::Number, SettingValue::Float(f)) => Some(ItemValue::Number(f)),
        (Kind::Text | Kind::Path | Kind::Choice, SettingValue::String(s)) => {
            Some(ItemValue::Text(s))
        }
        _ => None,
    }
}

fn options_of(entry: &Value) -> Vec<(String, String)> {
    entry
        .get("options")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|o| {
            let value = o.get("value")?.as_str()?.to_owned();
            let label = o.get("label")?.as_str()?.to_owned();
            Some((value, label))
        })
        .collect()
}

/// The settings of the field's sprouts, in the order the sprouts and their entries are declared.
/// An entry that doesn't hold together (an unknown kind, a default of the wrong type) is left out:
/// install already refuses it, so this only guards what was installed before.
#[must_use]
pub fn items(paths: &Paths, field: &str) -> Vec<SettingsItem> {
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
            let Some((kind, key, label)) = declared(entry) else {
                continue;
            };
            let Some(default) = default_of(kind, entry) else {
                continue;
            };
            let scope = Scope::SproutInField {
                field: field.to_owned(),
                sprout: enabled.id.clone(),
            };
            let value = settings
                .get(&scope, &key)
                .ok()
                .flatten()
                .and_then(|stored| from_stored(kind, stored))
                .unwrap_or_else(|| default.clone());
            let number = |name: &str| entry.get(name).and_then(Value::as_f64);
            out.push(SettingsItem {
                sprout: enabled.id.clone(),
                sprout_name: installed.name.clone(),
                key,
                label,
                kind,
                default,
                value,
                min: number("min"),
                max: number("max"),
                step: number("step"),
                options: options_of(entry),
                mode: entry.get("mode").and_then(Value::as_str).map(str::to_owned),
            });
        }
    }
    out
}

/// What `settings.get` answers for a key the user hasn't set: the declared default, when the
/// sprout declares the key.
#[must_use]
pub fn default_for(paths: &Paths, field: &str, sprout: &str, key: &str) -> Option<Value> {
    items(paths, field)
        .into_iter()
        .find(|i| i.sprout == sprout && i.key == key)
        .map(|i| match i.default {
            ItemValue::Bool(b) => Value::Bool(b),
            ItemValue::Number(n) => number_json(n),
            ItemValue::Text(t) => Value::String(t),
        })
}

/// A number the way a sprout reads it: a whole one as an integer.
#[must_use]
pub fn number_json(n: f64) -> Value {
    #[allow(clippy::cast_possible_truncation)]
    if n.fract() == 0.0 && n.abs() < 9e15 {
        Value::from(n as i64)
    } else {
        Value::from(n)
    }
}

/// Why a value was not taken.
#[derive(Debug, thiserror::Error)]
pub enum SetError {
    #[error("That setting isn't declared by this sprout.")]
    Unknown,
    #[error("{0}")]
    Invalid(String),
    #[error("Croft couldn't save the setting.")]
    Failed,
}

/// Saves what the user chose for a setting a sprout declares. The value must fit its kind: a number
/// within `min` and `max`, a choice among its options, text and a path as text, a switch as a
/// boolean.
///
/// # Errors
///
/// [`SetError::Unknown`] for a key the sprout doesn't declare, [`SetError::Invalid`] for a value
/// that doesn't fit, [`SetError::Failed`] when the file can't be written.
pub fn set(
    paths: &Paths,
    field: &str,
    sprout: &str,
    key: &str,
    value: &ItemValue,
) -> Result<(), SetError> {
    let item = items(paths, field)
        .into_iter()
        .find(|i| i.sprout == sprout && i.key == key)
        .ok_or(SetError::Unknown)?;
    let invalid = |why: &str| SetError::Invalid(why.to_owned());
    let stored = match (item.kind, value) {
        (Kind::Switch, ItemValue::Bool(b)) => SettingValue::Bool(*b),
        (Kind::Number, ItemValue::Number(n)) => {
            if !n.is_finite() {
                return Err(invalid("That isn't a number."));
            }
            if item.min.is_some_and(|min| *n < min) || item.max.is_some_and(|max| *n > max) {
                return Err(invalid("That number is outside the allowed range."));
            }
            #[allow(clippy::cast_possible_truncation)]
            if n.fract() == 0.0 && n.abs() < 9e15 {
                SettingValue::Integer(*n as i64)
            } else {
                SettingValue::Float(*n)
            }
        }
        (Kind::Choice, ItemValue::Text(t)) => {
            if !item.options.iter().any(|(v, _)| v == t) {
                return Err(invalid("That isn't one of the choices."));
            }
            SettingValue::String(t.clone())
        }
        (Kind::Text | Kind::Path, ItemValue::Text(t)) => SettingValue::String(t.clone()),
        _ => return Err(invalid("That value is not of this setting's kind.")),
    };
    Settings::new(paths.clone())
        .set(
            &Scope::SproutInField {
                field: field.to_owned(),
                sprout: sprout.to_owned(),
            },
            key,
            stored,
        )
        .map_err(|_| SetError::Failed)
}
