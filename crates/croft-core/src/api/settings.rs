// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `settings`: a sprout reads its own settings, kept per field (`SproutInField`). Changes the
//! user makes reach it as `settings.changed`.

use serde_json::{Value, json};

use super::{Api, Notice, Origin, fail, invalid, text};
use crate::settings::{Change, Scope, SettingValue, Settings, SettingsError};
use crate::standin::CallError;

fn to_json(value: &SettingValue) -> Value {
    match value {
        SettingValue::Bool(b) => json!(b),
        SettingValue::Integer(i) => json!(i),
        SettingValue::Float(f) => json!(f),
        SettingValue::String(s) => json!(s),
    }
}

impl Api {
    pub(super) fn settings(
        &self,
        origin: &Origin<'_>,
        _method: &str,
        params: &Value,
    ) -> Result<Value, CallError> {
        let key = text(params, "key")?;
        let scope = Scope::SproutInField {
            field: origin.field.to_owned(),
            sprout: origin.sprout.to_owned(),
        };
        match Settings::new(self.paths.clone()).get(&scope, key) {
            Ok(value) => Ok(json!({ "value": value.as_ref().map_or(Value::Null, to_json) })),
            Err(SettingsError::BadKey(_)) => Err(invalid(
                "croft-api-settings-get-badKey",
                "That isn't a setting name.",
            )),
            // A path in the message would reach the view (ADR-58).
            Err(_) => Err(fail(
                -32603,
                "croft-api-settings-get-failed",
                "Croft couldn't read the settings.",
            )),
        }
    }

    /// A setting of a sprout changed; tell the sprout. Other scopes concern no sprout.
    pub fn setting_changed(&self, change: &Change) {
        let Scope::SproutInField { field, sprout } = &change.scope else {
            return;
        };
        let scope = change.scope.clone();
        let value = Settings::new(self.paths.clone())
            .get(&scope, &change.key)
            .ok()
            .flatten();
        self.notify(Notice::Deliver {
            field: field.clone(),
            sprout: sprout.clone(),
            method: "settings.changed",
            params: json!({
                "key": change.key,
                "value": value.as_ref().map_or(Value::Null, to_json),
            }),
            from: None,
        });
    }
}
