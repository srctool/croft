// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The command registry behind the palette (FR-10, ADR-48). Croft registers its own commands
//! here; sprouts' come through the `commands` API (L2-4). The shell runs them.

use std::collections::BTreeMap;

use thiserror::Error;

/// What Croft's own commands are listed under.
pub const CROFT: &str = "Croft";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// `<owner>.<area>.<verb>`, unique across Croft and the sprouts.
    pub id: String,
    pub title: String,
    /// The group it is listed in: Croft, or a sprout's name.
    pub source: String,
}

#[derive(Debug, Error)]
pub enum CommandsError {
    #[error("a command `{0}` is already registered")]
    Duplicate(String),
    #[error("`{0}` isn't a command id (`owner.area.verb`)")]
    BadId(String),
}

impl CommandsError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Duplicate(_) => "croft-commands-register-duplicate",
            Self::BadId(_) => "croft-commands-register-badId",
        }
    }
}

/// Croft's own commands, as `(id, title)`.
pub const HOST_COMMANDS: &[(&str, &str)] = &[
    ("croft.project.open", "Open Folder…"),
    ("croft.project.next", "Next Project"),
    ("croft.project.close", "Close Project"),
    ("croft.project.move", "Move Project to New Window"),
    ("croft.project.reveal", "Reveal Project in File Manager"),
    ("croft.field.new", "New Field…"),
    ("croft.field.newWindow", "New Window with Field…"),
    ("croft.field.duplicate", "Duplicate Field"),
    ("croft.field.edit", "Edit Field…"),
    ("croft.field.delete", "Delete Field…"),
    ("croft.sprout.add", "Add Sprout…"),
    ("croft.sprout.manage", "Install and Configure Sprouts…"),
    ("croft.notifications.show", "Show Notifications"),
    ("croft.settings.open", "Open Settings"),
    ("croft.settings.memory", "Open Settings › Memory"),
    ("croft.settings.keymap", "Open Settings › Keymap"),
    ("croft.palette.open", "Command Palette…"),
    ("croft.app.quit", "Quit Croft"),
    ("croft.window.close", "Close Window"),
];

#[derive(Debug, Default)]
pub struct Registry {
    commands: BTreeMap<String, Command>,
}

impl Registry {
    /// A registry holding Croft's own commands.
    ///
    /// # Errors
    ///
    /// Only if [`HOST_COMMANDS`] is wrong, which a test rules out.
    pub fn with_host_commands() -> Result<Self, CommandsError> {
        let mut registry = Self::default();
        for (id, title) in HOST_COMMANDS {
            registry.register(Command {
                id: (*id).to_string(),
                title: (*title).to_string(),
                source: CROFT.to_string(),
            })?;
        }
        Ok(registry)
    }

    /// # Errors
    ///
    /// A badly formed or already used id.
    pub fn register(&mut self, command: Command) -> Result<(), CommandsError> {
        let parts: Vec<&str> = command.id.split('.').collect();
        if parts.len() < 3 || parts.iter().any(|p| p.is_empty()) {
            return Err(CommandsError::BadId(command.id));
        }
        if self.commands.contains_key(&command.id) {
            return Err(CommandsError::Duplicate(command.id));
        }
        self.commands.insert(command.id.clone(), command);
        Ok(())
    }

    /// Grouped by source with Croft first, then by title.
    #[must_use]
    pub fn list(&self) -> Vec<&Command> {
        let mut all: Vec<&Command> = self.commands.values().collect();
        all.sort_by_key(|c| (c.source != CROFT, c.source.as_str(), c.title.as_str()));
        all
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn command(id: &str, source: &str) -> Command {
        Command {
            id: id.into(),
            title: "T".into(),
            source: source.into(),
        }
    }

    #[test]
    fn fr10_commands_are_grouped_by_source_with_croft_first() {
        let mut registry = Registry::with_host_commands().unwrap();
        registry
            .register(command("srctool.graft.commit", "Graft"))
            .unwrap();
        let list = registry.list();
        assert_eq!(list.len(), HOST_COMMANDS.len() + 1);
        assert_eq!(list.first().unwrap().source, CROFT);
        assert_eq!(list.last().unwrap().source, "Graft");
    }

    #[test]
    fn fr10_ids_are_unique_and_namespaced() {
        let mut registry = Registry::with_host_commands().unwrap();
        for bad in ["commit", "graft.commit", "a..b"] {
            assert!(matches!(
                registry.register(command(bad, "X")),
                Err(CommandsError::BadId(_))
            ));
        }
        assert!(matches!(
            registry.register(command("croft.field.new", "X")),
            Err(CommandsError::Duplicate(_))
        ));
    }
}
