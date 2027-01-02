// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `parts.list`: the calling sprout reads which of its parts are on in its field. No permission:
//! it is the sprout's own state, and it can't change it (Settings does).

use serde_json::{Value, json};

use super::{Api, CallError, Origin, fail};
use crate::sprouts::Sprouts;

impl Api {
    pub(super) fn parts_call(&self, origin: &Origin<'_>) -> Result<Value, CallError> {
        let unreadable = || {
            fail(
                -32603,
                "croft-api-parts-list-failed",
                "Croft couldn't read the sprout's parts.",
            )
        };
        let sprouts = Sprouts::new(self.paths.clone());
        let installed = sprouts.get(origin.sprout).map_err(|_| unreadable())?;
        let on = sprouts
            .enabled_in(origin.field)
            .map_err(|_| unreadable())?
            .into_iter()
            .find(|s| s.id == origin.sprout)
            .map(|s| s.parts)
            .unwrap_or_default();
        let os = crate::sprouts::current_os();
        let parts: Vec<Value> = installed
            .parts
            .iter()
            .filter(|part| part.os.is_empty() || part.os.iter().any(|o| o == os))
            .map(|part| {
                let mut item = json!({
                    "id": part.id,
                    "required": part.required,
                    "on": part.required || on.contains(&part.id),
                });
                if let Some(title) = &part.title {
                    item["title"] = json!(title);
                }
                item
            })
            .collect();
        Ok(json!({ "parts": parts }))
    }
}
