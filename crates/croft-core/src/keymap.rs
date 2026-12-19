// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The keymap (FR-46, ADR-50): every command can be bound, per field, on a preset. The user's
//! changes are `keymap.toml` in the field's folder, so they are exported with the field. This
//! module knows nothing about windows: it normalizes keys, lists what can be bound (the
//! catalog), puts the preset, the sprouts' defaults and the user's changes together, and says
//! what a key would collide with. The shell draws the page and listens for the keys.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::atomic;

/// Keys the OS owns. `mod` is ⌘ on macOS and Ctrl elsewhere, and a field moves between them, so
/// the list is the union.
const RESERVED: &[&str] = &[
    "mod+q",
    "mod+h",
    "mod+tab",
    "mod+space",
    "alt+f4",
    "alt+tab",
    "ctrl+alt+delete",
];

const MODIFIERS: &[&str] = &["mod", "ctrl", "alt", "shift"];

#[derive(Debug, Error)]
pub enum KeymapError {
    #[error("`{0}` isn't a key like `mod+alt+P`: {1}")]
    BadKey(String, &'static str),
    #[error("{0} is kept by the system and can't be set")]
    Reserved(String),
    #[error("{key} is used by {}", describe(.with))]
    Conflict { key: String, with: Vec<Conflict> },
    #[error("there is no command `{0}`")]
    UnknownCommand(String),
    #[error("`{0}` isn't a keymap preset (croft, jetbrains or vscode)")]
    UnknownPreset(String),
    #[error("{0} isn't valid keymap.toml: {1}")]
    BadFile(PathBuf, String),
    #[error("couldn't read or write {0}: {1}")]
    Io(PathBuf, io::Error),
}

impl KeymapError {
    /// The stable code, `croft-keymap-<function>-<type>`.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::BadKey(..) => "croft-keymap-bind-badKey",
            Self::Reserved(_) => "croft-keymap-bind-reserved",
            Self::Conflict { .. } => "croft-keymap-bind-conflict",
            Self::UnknownCommand(_) => "croft-keymap-bind-unknownCommand",
            Self::UnknownPreset(_) => "croft-keymap-preset-unknown",
            Self::BadFile(..) => "croft-keymap-load-badFile",
            Self::Io(..) => "croft-keymap-state-io",
        }
    }
}

fn describe(with: &[Conflict]) -> String {
    with.iter()
        .map(|c| format!("{} › {}", c.source, c.title))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Writes a key in its one form: modifiers in the order `mod ctrl alt shift`, then the key, all
/// lower case (`mod+alt+P` is `mod+alt+p`). Chords are for presets only and can't be recorded.
///
/// # Errors
///
/// [`KeymapError::BadKey`] for an empty key, a chord, a repeated or missing part.
pub fn normalize(key: &str) -> Result<String, KeymapError> {
    let bad = |why| KeymapError::BadKey(key.to_owned(), why);
    if key.trim().is_empty() {
        return Err(bad("it is empty"));
    }
    if key.contains(char::is_whitespace) {
        return Err(bad("chords can't be recorded"));
    }
    let mut held: Vec<&str> = Vec::new();
    let mut main: Option<String> = None;
    let lower = key.to_lowercase();
    // A `+` key is written `mod+plus`; split on every `+`.
    for part in lower.split('+') {
        if part.is_empty() {
            return Err(bad("a part is empty"));
        }
        let part = match part {
            "cmd" | "command" | "meta" | "super" => "mod",
            "control" => "ctrl",
            "option" => "alt",
            "esc" => "escape",
            "return" => "enter",
            other => other,
        };
        if let Some(modifier) = MODIFIERS.iter().find(|m| **m == part) {
            if held.contains(modifier) {
                return Err(bad("a modifier is repeated"));
            }
            held.push(modifier);
        } else if main.replace(part.to_owned()).is_some() {
            return Err(bad("there is more than one key"));
        }
    }
    let main = main.ok_or_else(|| bad("there is no key, only modifiers"))?;
    held.sort_by_key(|m| MODIFIERS.iter().position(|x| x == m));
    held.push(&main);
    Ok(held.join("+"))
}

/// Where a binding works (ADR-50).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    /// Whichever sprout is focused.
    Anywhere,
    /// Only when the owning sprout is focused.
    Sprout,
    /// Only while the owning sprout's `when` condition holds.
    When,
}

/// What a binding is limited to: the scope, the sprout it belongs to, and its `when`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Reach {
    pub scope: Scope,
    pub sprout: Option<String>,
    pub when: Option<String>,
}

impl Reach {
    /// Whether one key press could mean both. `when` conditions are not evaluated here: two
    /// different ones are taken to exclude each other, as in the editor and the diff.
    #[must_use]
    pub fn overlaps(&self, other: &Self) -> bool {
        if self.scope == Scope::Anywhere || other.scope == Scope::Anywhere {
            return true;
        }
        if self.sprout != other.sprout {
            return false;
        }
        match (&self.when, &other.when) {
            (Some(a), Some(b)) => a == b,
            _ => true,
        }
    }
}

/// One thing that can be bound.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub title: String,
    /// `Croft` or the sprout's name; the page lists by it.
    pub source: String,
    /// The sprout it belongs to; `None` for Croft's own.
    pub sprout: Option<String>,
    /// The keys it has before the user changes anything.
    pub keys: Vec<String>,
    pub when: Option<String>,
    /// Where it works until the user widens it.
    pub scope: Scope,
}

impl Entry {
    fn reach(&self, scope: Option<&Scope>) -> Reach {
        let scope = scope.unwrap_or(&self.scope).clone();
        Reach {
            when: (scope == Scope::When).then(|| self.when.clone()).flatten(),
            sprout: self.sprout.clone(),
            scope,
        }
    }
}

/// Croft's own bindable commands and their keys in the Croft preset (Keymap, "What you can
/// bind"). `{n}` is 1 to 9.
const HOST: &[(&str, &str, &str)] = &[
    ("croft.sprout.next", "Next Sprout", "mod+alt+]"),
    ("croft.sprout.previous", "Previous Sprout", "mod+alt+["),
    ("croft.sprout.last", "Last Sprout", "mod+alt+;"),
    ("croft.sprout.show", "Show Sprouts", "mod+shift+d"),
    ("croft.field.switch", "Switch Field…", "mod+alt+s"),
    ("croft.field.new", "New Field…", "mod+alt+n"),
    (
        "croft.field.newWindow",
        "New Window with Field…",
        "mod+shift+n",
    ),
    ("croft.project.quickSwitch", "Switch Project…", "mod+p"),
    ("croft.project.next", "Next Project", "ctrl+tab"),
    ("croft.palette.open", "Command Palette", "mod+shift+p"),
    ("croft.settings.open", "Open Settings", "mod+,"),
];

/// Where the presets differ from the Croft one: `(preset, command, key)`.
const PRESETS: &[(&str, &str, &str)] = &[("jetbrains", "croft.palette.open", "mod+shift+a")];

/// The presets a field can sit on.
pub const PRESET_NAMES: &[&str] = &["croft", "jetbrains", "vscode"];

fn preset_key(preset: &str, id: &str, default: &str) -> String {
    PRESETS
        .iter()
        .find(|(p, c, _)| *p == preset && *c == id)
        .map_or_else(|| default.to_owned(), |(_, _, key)| (*key).to_owned())
}

/// What a sprout contributes to the catalog.
#[derive(Debug, Clone, Default)]
pub struct SproutCommands {
    pub id: String,
    pub name: String,
    /// `(id, title, keybinding, when)` from `contributes.commands`.
    pub commands: Vec<(String, String, Option<String>, Option<String>)>,
    /// `(id, title, keybinding)` from `contributes.switchers`.
    pub switchers: Vec<(String, String, Option<String>)>,
    /// What the sprout reported for each switcher: `(switcher id, [(item id, label)])`.
    pub items: Vec<(String, Vec<(String, String)>)>,
}

/// The id a switcher's commands start with: the sprout's last id segment, so
/// `srctool.farmhand` and switcher `profile` give `farmhand.switcher.profile`.
#[must_use]
pub fn switcher_prefix(sprout: &str, switcher: &str) -> String {
    let short = sprout.rsplit('.').next().unwrap_or(sprout);
    format!("{short}.switcher.{switcher}")
}

/// Everything that can be bound in a field, host first, then each sprout, with the preset's
/// default keys.
#[must_use]
pub fn catalog(preset: &str, sprouts: &[SproutCommands], dock_order: &[String]) -> Vec<Entry> {
    let host = |id: String, title: String, keys: Vec<String>| Entry {
        id,
        title,
        source: "Croft".into(),
        sprout: None,
        keys,
        when: None,
        scope: Scope::Anywhere,
    };
    let mut out = Vec::new();
    for n in 1..=9 {
        out.push(host(
            format!("croft.sprout.focusAt:{n}"),
            format!("Focus Sprout {n}"),
            vec![format!("mod+{n}")],
        ));
    }
    for (id, title, key) in HOST {
        out.push(host(
            (*id).to_owned(),
            (*title).to_owned(),
            vec![preset_key(preset, id, key)],
        ));
    }
    for id in dock_order {
        let name = sprouts
            .iter()
            .find(|s| s.id == *id)
            .map_or(id.as_str(), |s| s.name.as_str());
        out.push(host(
            format!("croft.sprout.focus:{id}"),
            format!("Focus {name}"),
            Vec::new(),
        ));
    }
    for sprout in sprouts {
        let mut own = |id: String, title: String, key: Option<&String>, when: Option<String>| {
            out.push(Entry {
                id,
                title,
                source: sprout.name.clone(),
                sprout: Some(sprout.id.clone()),
                keys: key.and_then(|k| normalize(k).ok()).into_iter().collect(),
                scope: if when.is_some() {
                    Scope::When
                } else {
                    Scope::Sprout
                },
                when,
            });
        };
        for (id, title, key, when) in &sprout.commands {
            own(id.clone(), title.clone(), key.as_ref(), when.clone());
        }
        for (switcher, title, key) in &sprout.switchers {
            let base = switcher_prefix(&sprout.id, switcher);
            own(
                base.clone(),
                format!("Switch {}…", title.to_lowercase()),
                key.as_ref(),
                None,
            );
            own(
                format!("{base}.next"),
                format!("Next {}", title.to_lowercase()),
                None,
                None,
            );
            own(
                format!("{base}.previous"),
                format!("Previous {}", title.to_lowercase()),
                None,
                None,
            );
            let items = sprout
                .items
                .iter()
                .find(|(id, _)| id == switcher)
                .map(|(_, items)| items.as_slice())
                .unwrap_or_default();
            for (item, label) in items {
                own(
                    format!("{base}:{item}"),
                    format!("Switch to {label}"),
                    None,
                    None,
                );
            }
        }
    }
    out
}

/// One change the user made, from `keymap.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bind {
    pub command: String,
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<Scope>,
}

/// A key freed: for one command, or (no `command`) for every command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unbind {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    pub key: String,
}

/// A field's `keymap.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Keymap {
    #[serde(default = "default_preset")]
    pub preset: String,
    #[serde(default, rename = "bind", skip_serializing_if = "Vec::is_empty")]
    pub binds: Vec<Bind>,
    #[serde(default, rename = "unbind", skip_serializing_if = "Vec::is_empty")]
    pub unbinds: Vec<Unbind>,
}

fn default_preset() -> String {
    "croft".into()
}

impl Default for Keymap {
    fn default() -> Self {
        Self {
            preset: default_preset(),
            binds: Vec::new(),
            unbinds: Vec::new(),
        }
    }
}

/// Who else uses a key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflict {
    pub command: String,
    pub title: String,
    pub source: String,
    pub when: Option<String>,
}

/// One key of a row on the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowKey {
    pub key: String,
    pub scope: Scope,
    /// The user set it (it isn't the preset's or the sprout's).
    pub changed: bool,
    pub conflicts: Vec<Conflict>,
}

/// One command on the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub entry: Entry,
    pub keys: Vec<RowKey>,
    /// A key is kept for an item (or a command) that isn't there now.
    pub missing: bool,
}

impl Keymap {
    /// Reads `keymap.toml`; a missing file is the Croft preset with no changes.
    ///
    /// # Errors
    ///
    /// [`KeymapError::BadFile`] for text that isn't a keymap, [`KeymapError::UnknownPreset`].
    pub fn load(path: &Path) -> Result<Self, KeymapError> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(KeymapError::Io(path.to_owned(), e)),
        };
        let mut keymap: Self = toml::from_str(&text)
            .map_err(|e| KeymapError::BadFile(path.to_owned(), e.message().to_owned()))?;
        if !PRESET_NAMES.contains(&keymap.preset.as_str()) {
            return Err(KeymapError::UnknownPreset(keymap.preset));
        }
        for bind in &mut keymap.binds {
            bind.key = normalize(&bind.key)?;
        }
        for unbind in &mut keymap.unbinds {
            unbind.key = normalize(&unbind.key)?;
        }
        Ok(keymap)
    }

    /// Writes `keymap.toml`, or removes it when it says nothing but the default preset.
    ///
    /// # Errors
    ///
    /// [`KeymapError::Io`].
    pub fn save(&self, path: &Path) -> Result<(), KeymapError> {
        let io = |e| KeymapError::Io(path.to_owned(), e);
        if *self == Self::default() {
            return match fs::remove_file(path) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => Err(io(e)),
                _ => Ok(()),
            };
        }
        let text = toml::to_string(self)
            .map_err(|e| KeymapError::BadFile(path.to_owned(), e.to_string()))?;
        atomic::write(path, text.as_bytes()).map_err(io)
    }

    /// Moves to another preset; the user's changes stay on top of it.
    ///
    /// # Errors
    ///
    /// [`KeymapError::UnknownPreset`].
    pub fn set_preset(&mut self, preset: &str) -> Result<(), KeymapError> {
        if !PRESET_NAMES.contains(&preset) {
            return Err(KeymapError::UnknownPreset(preset.to_owned()));
        }
        preset.clone_into(&mut self.preset);
        Ok(())
    }

    fn freed(&self, command: &str, key: &str) -> bool {
        self.unbinds
            .iter()
            .any(|u| u.key == key && u.command.as_deref().is_none_or(|c| c == command))
    }

    /// The keys a command has now: its defaults that weren't freed, then the user's.
    fn keys_of(&self, entry: &Entry) -> Vec<(String, Scope, bool)> {
        let mut keys: Vec<(String, Scope, bool)> = entry
            .keys
            .iter()
            .filter(|k| !self.freed(&entry.id, k))
            .map(|k| (k.clone(), entry.scope.clone(), false))
            .collect();
        for bind in self.binds.iter().filter(|b| b.command == entry.id) {
            keys.retain(|(k, ..)| *k != bind.key);
            keys.push((
                bind.key.clone(),
                bind.scope.clone().unwrap_or_else(|| entry.scope.clone()),
                true,
            ));
        }
        keys
    }

    /// Who else would answer `key` if `entry` took it with `scope`.
    #[must_use]
    pub fn conflicts(
        &self,
        catalog: &[Entry],
        entry: &Entry,
        key: &str,
        scope: Option<&Scope>,
    ) -> Vec<Conflict> {
        let mine = entry.reach(scope);
        catalog
            .iter()
            .filter(|other| other.id != entry.id)
            .filter(|other| {
                self.keys_of(other)
                    .iter()
                    .any(|(k, s, _)| k == key && other.reach(Some(s)).overlaps(&mine))
            })
            .map(|other| Conflict {
                command: other.id.clone(),
                title: other.title.clone(),
                source: other.source.clone(),
                when: other.when.clone(),
            })
            .collect()
    }

    /// The page: every command with its keys and what each key collides with, and the keys kept
    /// for commands that are gone (an item removed, a sprout off) as `missing` rows.
    #[must_use]
    pub fn rows(&self, catalog: &[Entry]) -> Vec<Row> {
        let mut rows: Vec<Row> = catalog
            .iter()
            .map(|entry| Row {
                keys: self
                    .keys_of(entry)
                    .into_iter()
                    .map(|(key, scope, changed)| RowKey {
                        conflicts: self.conflicts(catalog, entry, &key, Some(&scope)),
                        key,
                        scope,
                        changed,
                    })
                    .collect(),
                entry: entry.clone(),
                missing: false,
            })
            .collect();
        let known: BTreeSet<&str> = catalog.iter().map(|e| e.id.as_str()).collect();
        for command in self
            .binds
            .iter()
            .map(|b| b.command.as_str())
            .filter(|c| !known.contains(c))
            .collect::<BTreeSet<_>>()
        {
            let entry = Entry {
                id: command.to_owned(),
                title: command.to_owned(),
                source: command.split('.').next().unwrap_or(command).to_owned(),
                sprout: None,
                keys: Vec::new(),
                when: None,
                scope: Scope::Anywhere,
            };
            rows.push(Row {
                keys: self
                    .keys_of(&entry)
                    .into_iter()
                    .map(|(key, scope, changed)| RowKey {
                        key,
                        scope,
                        changed,
                        conflicts: Vec::new(),
                    })
                    .collect(),
                entry,
                missing: true,
            });
        }
        rows
    }

    /// Gives a command a key. A reserved key is refused. A key another command answers in an
    /// overlapping scope is refused with who has it, unless `replace`, which frees it for them.
    ///
    /// # Errors
    ///
    /// [`KeymapError::BadKey`], [`KeymapError::Reserved`], [`KeymapError::UnknownCommand`],
    /// [`KeymapError::Conflict`].
    pub fn bind(
        &mut self,
        catalog: &[Entry],
        command: &str,
        key: &str,
        scope: Option<Scope>,
        replace: bool,
    ) -> Result<(), KeymapError> {
        let key = normalize(key)?;
        if RESERVED.contains(&key.as_str()) {
            return Err(KeymapError::Reserved(key));
        }
        // A command kept for an item that isn't there can still be bound again.
        let entry = catalog
            .iter()
            .find(|e| e.id == command)
            .ok_or_else(|| KeymapError::UnknownCommand(command.to_owned()))?;
        let others = self.conflicts(catalog, entry, &key, scope.as_ref());
        if !others.is_empty() {
            if !replace {
                return Err(KeymapError::Conflict { key, with: others });
            }
            for other in &others {
                self.binds
                    .retain(|b| !(b.command == other.command && b.key == key));
                self.unbinds.push(Unbind {
                    command: Some(other.command.clone()),
                    key: key.clone(),
                });
            }
        }
        self.unbinds
            .retain(|u| !(u.key == key && u.command.as_deref() == Some(command)));
        self.binds
            .retain(|b| !(b.command == command && b.key == key));
        // `None` is the entry's own scope, so a plain bind stays plain.
        let scope = scope.filter(|s| *s != entry.scope);
        self.binds.push(Bind {
            command: command.to_owned(),
            key,
            scope,
        });
        Ok(())
    }

    /// Takes a key off a command: the user's own is dropped, a default is freed for it.
    ///
    /// # Errors
    ///
    /// [`KeymapError::BadKey`].
    pub fn unbind(&mut self, command: &str, key: &str) -> Result<(), KeymapError> {
        let key = normalize(key)?;
        let had = self.binds.len();
        self.binds
            .retain(|b| !(b.command == command && b.key == key));
        if self.binds.len() == had
            && !self
                .unbinds
                .iter()
                .any(|u| u.key == key && u.command.as_deref() == Some(command))
        {
            self.unbinds.push(Unbind {
                command: Some(command.to_owned()),
                key,
            });
        }
        Ok(())
    }

    /// Back to the preset for the commands `matching` picks (one command, one sprout's, or all).
    pub fn reset(&mut self, matching: impl Fn(&str) -> bool) {
        self.binds.retain(|b| !matching(&b.command));
        self.unbinds
            .retain(|u| !u.command.as_deref().is_some_and(&matching));
    }
}

/// The reserved keys, for the page to say so while recording.
#[must_use]
pub fn is_reserved(key: &str) -> bool {
    normalize(key).is_ok_and(|k| RESERVED.contains(&k.as_str()))
}
