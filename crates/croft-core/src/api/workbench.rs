// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `workbench.setLayout` and `workbench.current` (L2-12, ADR-68): a sprout switches between the
//! layouts its manifest declares. The host remembers the current one per project and hands it to
//! the shell when the sprout opens; the shell arranges the views. `setSide` and `side` stay with
//! the shell, which owns the areas.

use serde_json::{Value, json};

use super::{Api, CallError, Notice, Origin, fail, invalid, text};
use crate::lifecycle::{self, Layout};
use crate::projects::StateStore;
use crate::sprouts::Sprouts;

impl Api {
    /// The layouts a sprout declares for the parts that are on, first is the default.
    fn layouts_of(&self, field: &str, sprout: &str) -> Vec<Layout> {
        lifecycle::workbench(&Sprouts::new(self.paths.clone()), field, sprout)
            .map(|bench| bench.layouts)
            .unwrap_or_default()
    }

    /// The layout a sprout shows in a project: the one it chose, or else its first.
    #[must_use]
    pub fn layout_of(&self, field: &str, project: Option<&str>, sprout: &str) -> Option<String> {
        let layouts = self.layouts_of(field, sprout);
        let chosen = project.and_then(|p| {
            StateStore::new(self.paths.clone())
                .load(field, p)
                .ok()
                .and_then(|state| state.layouts.get(sprout).cloned())
        });
        // A layout that has since gone (the sprout was updated) is as good as none.
        chosen
            .filter(|id| layouts.iter().any(|l| l.id == *id))
            .or_else(|| layouts.first().map(|l| l.id.clone()))
    }

    pub(super) fn workbench(
        &self,
        origin: &Origin<'_>,
        method: &str,
        params: &Value,
    ) -> Result<Value, CallError> {
        let project = origin.project.map(|p| p.id.as_str());
        let layouts = self.layouts_of(origin.field, origin.sprout);
        match method {
            "workbench.current" => self
                .layout_of(origin.field, project, origin.sprout)
                .map(|layout_id| json!({ "layoutId": layout_id }))
                .ok_or_else(|| {
                    fail(
                        -32004,
                        "croft-workbench-current-none",
                        "This sprout declares no layouts.",
                    )
                }),
            "workbench.setLayout" => {
                let id = text(params, "layoutId")?;
                if !layouts.iter().any(|l| l.id == id) {
                    return Err(invalid(
                        "croft-workbench-setLayout-unknown",
                        "This sprout declares no such layout.",
                    ));
                }
                let before = self.layout_of(origin.field, project, origin.sprout);
                if let Some(project) = project {
                    let store = StateStore::new(self.paths.clone());
                    let mut state = store.load(origin.field, project).unwrap_or_default();
                    state
                        .layouts
                        .insert(origin.sprout.to_owned(), id.to_owned());
                    store.save(origin.field, project, &state).map_err(|_| {
                        fail(
                            -32603,
                            "croft-workbench-setLayout-io",
                            "The layout couldn't be kept.",
                        )
                    })?;
                }
                // Switching to the layout already shown changes nothing, and tells nobody. Without a
                // project there is nothing to keep it under, so the shell is always told.
                if before.as_deref() != Some(id) || project.is_none() {
                    let mut told = json!({ "layoutId": id });
                    if let Some(extra) = params.get("params") {
                        told["params"] = extra.clone();
                    }
                    self.notify(Notice::Deliver {
                        field: origin.field.to_owned(),
                        sprout: origin.sprout.to_owned(),
                        method: "workbench.layoutChanged",
                        params: told,
                        from: None,
                    });
                }
                Ok(Value::Null)
            }
            _ => Err(super::not_served(method)),
        }
    }
}
