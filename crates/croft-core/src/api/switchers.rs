// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `switchers.setItems` and `switchers.setCurrent` (L2-8, ADR-50): a sprout reports the items of a
//! switcher its manifest declares (Farmhand's profiles). The host makes a command for each, so
//! the user can give an item a key, and tells the sprout when one is chosen.

use serde_json::{Value, json};

use super::{Api, CallError, Notice, Origin, invalid, text};
use crate::sprouts::Sprouts;

/// What a sprout reported for one switcher.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Switcher {
    /// `(id, label)` in the order the sprout gave.
    pub items: Vec<(String, String)>,
    pub current: Option<String>,
}

impl Api {
    fn declares_switcher(&self, field: &str, sprout: &str, switcher: &str) -> bool {
        Sprouts::new(self.paths.clone())
            .contributions(field, sprout)
            .ok()
            .and_then(|c| c.get("switchers").and_then(Value::as_array).cloned())
            .is_some_and(|all| {
                all.iter()
                    .any(|s| s.get("id").and_then(Value::as_str) == Some(switcher))
            })
    }

    /// The switchers a sprout reported in a field: `(sprout, switcher id, what it reported)`.
    #[must_use]
    pub fn switchers(&self, field: &str) -> Vec<(String, String, Switcher)> {
        self.lock()
            .switchers
            .iter()
            .filter(|((f, ..), _)| f == field)
            .map(|((_, sprout, id), s)| (sprout.clone(), id.clone(), s.clone()))
            .collect()
    }

    /// The user chose an item (a command, the picker): the sprout is told, and it shows as
    /// current once the sprout confirms with `switchers.setCurrent`.
    pub fn select_item(&self, field: &str, sprout: &str, switcher: &str, item: &str) {
        self.notify(Notice::Deliver {
            field: field.to_owned(),
            sprout: sprout.to_owned(),
            method: "switchers.selected",
            params: json!({ "switcherId": switcher, "itemId": item }),
            from: None,
        });
    }

    pub(super) fn switchers_call(
        &self,
        origin: &Origin<'_>,
        method: &str,
        params: &Value,
    ) -> Result<Value, CallError> {
        let id = text(params, "switcherId")?;
        if !self.declares_switcher(origin.field, origin.sprout, id) {
            return Err(invalid(
                "croft-switchers-call-unknown",
                "This sprout declares no such switcher.",
            ));
        }
        let key = (
            origin.field.to_owned(),
            origin.sprout.to_owned(),
            id.to_owned(),
        );
        {
            let mut state = self.lock();
            let switcher = state.switchers.entry(key).or_default();
            if method == "switchers.setItems" {
                let items = params
                    .get("items")
                    .and_then(Value::as_array)
                    .ok_or_else(|| {
                        invalid("croft-switchers-setItems-items", "`items` is a list.")
                    })?;
                let mut next: Vec<(String, String)> = Vec::new();
                for item in items {
                    let (Some(item_id), Some(label)) = (
                        item.get("id")
                            .and_then(Value::as_str)
                            .filter(|i| !i.is_empty()),
                        item.get("label").and_then(Value::as_str),
                    ) else {
                        return Err(invalid(
                            "croft-switchers-setItems-item",
                            "Each item has an `id` and a `label`.",
                        ));
                    };
                    if next.iter().any(|(i, _)| i == item_id) {
                        return Err(invalid(
                            "croft-switchers-setItems-duplicate",
                            "Item ids are unique.",
                        ));
                    }
                    next.push((item_id.to_owned(), label.to_owned()));
                }
                switcher.items = next;
                // A current item that is gone is none.
                if switcher
                    .current
                    .as_ref()
                    .is_some_and(|c| !switcher.items.iter().any(|(i, _)| i == c))
                {
                    switcher.current = None;
                }
            } else {
                let item = text(params, "itemId")?;
                if !switcher.items.iter().any(|(i, _)| i == item) {
                    return Err(invalid(
                        "croft-switchers-setCurrent-unknown",
                        "That item isn't in the switcher; set the items first.",
                    ));
                }
                switcher.current = Some(item.to_owned());
            }
        }
        self.notify(Notice::SwitchersChanged {
            field: origin.field.to_owned(),
        });
        Ok(Value::Null)
    }

    pub(super) fn switchers_forget(&self, field: &str, sprout: &str) {
        let mut state = self.lock();
        let before = state.switchers.len();
        state
            .switchers
            .retain(|(f, s, _), _| !(f == field && s == sprout));
        let changed = state.switchers.len() != before;
        drop(state);
        if changed {
            self.notify(Notice::SwitchersChanged {
                field: field.to_owned(),
            });
        }
    }
}
