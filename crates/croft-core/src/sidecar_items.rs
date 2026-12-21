// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! What a sprout asks of its sidecar (`contributes.startActions` and `contributes.statusItems`
//! with `kind = "sidecar"`, srctool/croft#217, FR-32): Croft starts it when Croft starts, and the
//! status bar shows it with Start and Stop. Only sprouts and parts that are on contribute.

use serde_json::Value;

use crate::paths::Paths;
use crate::settings::Settings;
use crate::settings_buttons::status_text;
use crate::sidecars::{Key, Sidecars, spec_for};
use crate::sprouts::Sprouts;

/// One status bar item of one sprout that is on in the field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusItem {
    pub sprout: String,
    pub sprout_name: String,
    pub part: String,
    pub id: String,
    pub label: String,
    /// A declared command run when the item is pressed.
    pub command: Option<String>,
    /// The value of the setting the item names, as text.
    pub text: Option<String>,
}

fn sidecar_entries<'a>(contributes: &'a Value, point: &str) -> impl Iterator<Item = &'a Value> {
    contributes
        .get(point)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|item| item.get("kind").and_then(Value::as_str) == Some("sidecar"))
}

/// The sprouts whose sidecar Croft starts at its start in this field: the sprout is on and has a
/// start action of a part that is on. Each sprout is listed once.
#[must_use]
pub fn start_actions(paths: &Paths, field: &str) -> Vec<String> {
    let sprouts = Sprouts::new(paths.clone());
    let Ok(on) = sprouts.enabled_in(field) else {
        return Vec::new();
    };
    on.into_iter()
        .filter(|enabled| {
            sprouts
                .contributions(field, &enabled.id)
                .is_ok_and(|c| sidecar_entries(&c, "startActions").next().is_some())
        })
        .map(|enabled| enabled.id)
        .collect()
}

/// The status bar items of the field's sprouts, in the order the sprouts and items are declared.
#[must_use]
pub fn status_items(paths: &Paths, field: &str) -> Vec<StatusItem> {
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
        for entry in sidecar_entries(&contributes, "statusItems") {
            let text = |key: &str| entry.get(key).and_then(Value::as_str).map(str::to_owned);
            let (Some(part), Some(id), Some(label)) = (text("part"), text("id"), text("label"))
            else {
                continue;
            };
            out.push(StatusItem {
                sprout: enabled.id.clone(),
                sprout_name: installed.name.clone(),
                part,
                id,
                label,
                command: text("command"),
                text: text("status")
                    .and_then(|key| status_text(&settings, field, &enabled.id, &key)),
            });
        }
    }
    out
}

/// Croft's start: runs the sidecar of every sprout with a start action in each of `fields` (the
/// ones open in a window). A sprout or part that is off never starts; one whose sidecar can't be
/// started (no program for this computer) is skipped, and its status item says it isn't running.
/// Returns the sidecars it started, which need a Tokio runtime.
#[must_use]
pub fn start_at_launch(
    sidecars: &Sidecars,
    paths: &Paths,
    fields: &[String],
    locale: &str,
) -> Vec<Key> {
    let sprouts = Sprouts::new(paths.clone());
    let mut started = Vec::new();
    for field in fields {
        for sprout in start_actions(paths, field) {
            if let Ok(spec) = spec_for(&sprouts, paths, field, &sprout, locale) {
                sidecars.start(&spec);
                started.push(spec.key);
            }
        }
    }
    started
}
