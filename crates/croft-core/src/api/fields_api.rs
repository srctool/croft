// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `fields.current`: the calling sprout's field (its `mode` is deprecated, see plans/v0.12.md). It says
//! nothing about the machine, so it needs no permission; the sprout's own field is the only one
//! it can ask about.

use serde_json::{Value, json};

use super::{Api, CallError, Origin, fail};
use crate::fields::Fields;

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
        // `mode` stays for a sprout made before fields had one kind: it reads "general" when the
        // sprout needs no project, "project" otherwise.
        let mode = if self.is_projectless(origin.sprout) {
            "general"
        } else {
            "project"
        };
        Ok(json!({ "id": field.id, "name": field.spec.name, "mode": mode }))
    }
}
