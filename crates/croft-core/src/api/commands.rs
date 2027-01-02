// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `commands`: a sprout registers commands at run time and runs any command (FR-10, ADR-48).
//! Commands are user-facing, so an id carries its owner: a sprout can only register ids that
//! start with its own id, and Croft's own start with `croft.`.

use serde_json::Value;

use super::CallError;
use super::{Api, Notice, Origin, denied, fail, invalid, missing, text};
use crate::commands::HOST_COMMANDS;
use crate::sprouts::Sprouts;

/// `owner.area.verb`, as the manifest's pattern has it: two or more dotted names.
fn is_command_id(id: &str) -> bool {
    let mut parts = id.split('.');
    let first = parts.next().unwrap_or_default();
    let name = |part: &str, lower_first: bool| {
        let mut chars = part.chars();
        chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() && (!lower_first || c.is_ascii_lowercase()))
            && chars.all(|c| c.is_ascii_alphanumeric() || c == '-')
    };
    name(first, true) && {
        let rest: Vec<&str> = parts.collect();
        !rest.is_empty() && rest.iter().all(|part| name(part, false))
    }
}

impl Api {
    /// The commands of `sprout` whose menu item shows a check mark.
    #[must_use]
    pub fn checked_commands(&self, field: &str, sprout: &str) -> Vec<String> {
        self.lock()
            .checked
            .iter()
            .filter(|(f, s, _)| f == field && s == sprout)
            .map(|(_, _, id)| id.clone())
            .collect()
    }

    pub(super) fn checked_forget(&self, field: &str, sprout: &str) {
        let changed = {
            let mut state = self.lock();
            let before = state.checked.len();
            state
                .checked
                .retain(|(f, s, _)| !(f == field && s == sprout));
            state.checked.len() != before
        };
        if changed {
            self.notify(Notice::SwitchersChanged {
                field: field.to_owned(),
            });
        }
    }

    pub(super) fn commands(
        &self,
        origin: &Origin<'_>,
        method: &str,
        params: &Value,
    ) -> Result<Value, CallError> {
        match method {
            "commands.register" => {
                let id = text(params, "id")?;
                let title = params
                    .get("title")
                    .and_then(Value::as_str)
                    .ok_or_else(|| invalid("croft-api-call-invalid", "`title` is missing."))?;
                if !is_command_id(id) {
                    return Err(invalid(
                        "croft-api-commands-register-badId",
                        format!("`{id}` isn't a command id (`owner.area.verb`)."),
                    ));
                }
                if !id.starts_with(&format!("{}.", origin.sprout)) {
                    return Err(denied(
                        "croft-api-commands-register-namespace",
                        format!(
                            "Commands of {} start with \"{}.\".",
                            origin.sprout, origin.sprout
                        ),
                    ));
                }
                if self.owner_of(origin.field, id).is_some() {
                    return Err(fail(
                        -32003,
                        "croft-api-commands-register-duplicate",
                        format!("A command `{id}` is already registered."),
                    ));
                }
                self.lock().commands.insert(
                    (origin.field.to_owned(), id.to_owned()),
                    (origin.sprout.to_owned(), title.to_owned()),
                );
                self.notify(Notice::CommandsChanged);
                Ok(Value::Null)
            }
            "commands.setChecked" => {
                let id = text(params, "id")?;
                let checked = params
                    .get("checked")
                    .and_then(Value::as_bool)
                    .ok_or_else(|| invalid("croft-api-call-invalid", "`checked` is missing."))?;
                if self.owner_of(origin.field, id).as_deref() != Some(origin.sprout) {
                    return Err(denied(
                        "croft-api-commands-setChecked-owner",
                        "A sprout checks only the commands it owns.",
                    ));
                }
                let key = (
                    origin.field.to_owned(),
                    origin.sprout.to_owned(),
                    id.to_owned(),
                );
                let changed = {
                    let mut state = self.lock();
                    if checked {
                        state.checked.insert(key)
                    } else {
                        state.checked.remove(&key)
                    }
                };
                if changed {
                    // The menu is built again, as for a switcher.
                    self.notify(Notice::SwitchersChanged {
                        field: origin.field.to_owned(),
                    });
                }
                Ok(Value::Null)
            }
            _ => {
                let id = text(params, "id")?;
                let owner = self.owner_of(origin.field, id).ok_or_else(|| {
                    missing("croft-api-commands-execute-notFound", "No such command.")
                })?;
                let args = params.get("args").cloned().unwrap_or(Value::Null);
                match self.runner() {
                    Some(runner) => runner.execute(origin.field, &owner, id, &args),
                    None => Err(fail(
                        -32004,
                        "croft-api-commands-execute-unavailable",
                        "Nothing can run that command here.",
                    )),
                }
            }
        }
    }

    /// The menu chose a command a sprout owns: its views and sidecar are told with
    /// `commands.execute`, as a notification because nobody waits for an answer. `false` when the
    /// command is Croft's own or nobody has it.
    pub fn run_for_menu(&self, field: &str, id: &str) -> bool {
        match self.owner_of(field, id) {
            Some(owner) if owner != "croft" => {
                self.notify(Notice::Deliver {
                    field: field.to_owned(),
                    sprout: owner,
                    method: "commands.execute",
                    params: serde_json::json!({ "id": id }),
                    from: None,
                });
                true
            }
            _ => false,
        }
    }

    /// Who owns a command: Croft, a sprout that declared it, or one that registered it.
    fn owner_of(&self, field: &str, id: &str) -> Option<String> {
        if HOST_COMMANDS.iter().any(|(host, _)| *host == id) {
            return Some("croft".into());
        }
        if let Some((owner, _)) = self.lock().commands.get(&(field.to_owned(), id.to_owned())) {
            return Some(owner.clone());
        }
        let sprouts = Sprouts::new(self.paths.clone());
        for sprout in sprouts.enabled_in(field).ok()? {
            let declared = sprouts
                .contributions(field, &sprout.id)
                .ok()
                .and_then(|c| c.get("commands").cloned())
                .and_then(|c| c.as_array().cloned())
                .unwrap_or_default();
            if declared
                .iter()
                .any(|item| item.get("id").and_then(Value::as_str) == Some(id))
            {
                return Some(sprout.id);
            }
        }
        None
    }

    /// The commands sprouts registered at run time in one field, for the palette.
    #[must_use]
    pub fn registered_commands(&self, field: &str) -> Vec<(String, String, String)> {
        self.lock()
            .commands
            .iter()
            .filter(|((f, _), _)| f == field)
            .map(|((_, id), (owner, title))| (id.clone(), title.clone(), owner.clone()))
            .collect()
    }
}
