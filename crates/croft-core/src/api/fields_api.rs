// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `fields.current`: which kind of field the calling sprout is in (plans/field-modes.md). It says
//! nothing about the machine, so it needs no permission; the sprout's own field is the only one
//! it can ask about.

use serde_json::{Value, json};

use super::{Api, CallError, Notice, Origin, fail};
use crate::fields::Fields;
use crate::sprouts::Sprouts;

impl Api {
    pub(super) fn fields_call(&self, origin: &Origin<'_>) -> Result<Value, CallError> {
        let field = Fields::new(self.paths.clone())
            .get(origin.field)
            .map_err(|_| {
                fail(
                    -32603,
                    "croft-api-fields-current-failed",
                    "Croft couldn't read this field.",
                )
            })?;
        Ok(json!({ "id": field.id, "name": field.spec.name, "mode": field.spec.mode }))
    }

    /// A field's mode was edited: tell each sprout that is on in it (`fields.changed`).
    pub fn field_mode_changed(&self, field: &str, mode: &str) {
        let Ok(on) = Sprouts::new(self.paths.clone()).enabled_in(field) else {
            return;
        };
        for sprout in on {
            self.notify(Notice::Deliver {
                field: field.to_owned(),
                sprout: sprout.id,
                method: "fields.changed",
                params: json!({ "mode": mode }),
                from: None,
            });
        }
    }
}
