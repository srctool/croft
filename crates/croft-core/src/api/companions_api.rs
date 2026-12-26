// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `companions.show` and `companions.hide` (ADR-52): a sprout shows or hides a companion view it
//! declared. The decision is the one the rail makes (`crate::companions`); what the project keeps
//! is its state file, and the shell reads the field's companions again when it changes.

use serde_json::Value;

use super::{Api, CallError, Focus, Notice, Origin, missing, text};
use crate::companions::{self, CompanionState};
use crate::projects::StateStore;
use crate::sprouts::Sprouts;

impl Api {
    pub(super) fn companions_call(
        &self,
        origin: &Origin<'_>,
        method: &str,
        params: &Value,
    ) -> Result<Value, CallError> {
        let id = text(params, "viewId")?;
        // Only a companion of the calling sprout: its key is `sprout/id`.
        let key = format!("{}/{id}", origin.sprout);
        let list =
            companions::list(&Sprouts::new(self.paths.clone()), origin.field).map_err(|_| {
                missing(
                    "croft-companions-call-notFound",
                    "That companion isn't there.",
                )
            })?;
        if !list.iter().any(|c| c.key() == key) {
            return Err(missing(
                "croft-companions-call-notFound",
                "This sprout has no such companion in this field.",
            ));
        }
        // What a project keeps is its own: with none open, nothing can be shown or kept.
        let project = origin.project.ok_or_else(|| {
            missing(
                "croft-companions-call-noProject",
                "Open a project first: its companion is kept with it.",
            )
        })?;
        let store = StateStore::new(self.paths.clone());
        let keep = |e: crate::projects::ProjectsError| {
            super::fail(-32603, "croft-companions-call-state", e.to_string())
        };
        let mut saved = store.load(origin.field, &project.id).map_err(keep)?;
        let state: &mut CompanionState = &mut saved.companion;
        // Where the shell moves the focus: back to the sprout before (docking), or to the caller.
        let mut focus = Focus::None;
        match method {
            "companions.show" => companions::show(state, &key, origin.sprout),
            "companions.dock" => {
                companions::dock(state, &key);
                focus = Focus::Previous;
            }
            "companions.openWorkbench" => {
                companions::hide(state, &key);
                focus = Focus::Sprout(origin.sprout.to_owned());
            }
            _ => companions::hide(state, &key),
        }
        store
            .save(origin.field, &project.id, &saved)
            .map_err(keep)?;
        self.notify(Notice::CompanionsChanged {
            field: origin.field.to_owned(),
            focus,
        });
        Ok(Value::Null)
    }
}
