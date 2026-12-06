// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Settings as TOML files per scope (Croft, field, sprout in a field), with schemas for the keys
//! the host knows, atomic writes and change events (FR-11, ADR-10).
//!
//! Files are the user's: reads keep unknown keys, comments and order, so a hand edit or a key from
//! a newer Croft survives a write.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::PathBuf;

use thiserror::Error;
use tokio::sync::broadcast;
use toml_edit::{DocumentMut, Item, Table, Value};

use crate::atomic;
use crate::paths::{Paths, PathsError};

/// Whose settings a file holds.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Scope {
    /// The whole app: `settings.toml`.
    Croft,
    /// One field: its `field.toml`.
    Field(String),
    /// One sprout's settings in one field: `fields/<field>/sprouts/<sprout>/settings.toml`.
    SproutInField { field: String, sprout: String },
}

/// The kind of scope, which is what a schema is registered for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ScopeKind {
    Croft,
    Field,
    SproutInField,
}

impl Scope {
    #[must_use]
    pub const fn kind(&self) -> ScopeKind {
        match self {
            Self::Croft => ScopeKind::Croft,
            Self::Field(_) => ScopeKind::Field,
            Self::SproutInField { .. } => ScopeKind::SproutInField,
        }
    }

    fn file(&self, paths: &Paths) -> Result<PathBuf, PathsError> {
        Ok(match self {
            Self::Croft => paths.settings_file(),
            Self::Field(field) => paths.field_dir(field)?.join("field.toml"),
            Self::SproutInField { field, sprout } => {
                let sprout = crate::paths::check_id(sprout)?;
                paths
                    .field_dir(field)?
                    .join("sprouts")
                    .join(sprout)
                    .join("settings.toml")
            }
        })
    }
}

/// A setting's value. Only the plain kinds settings use; tables are addressed by dotted keys.
#[derive(Debug, Clone, PartialEq)]
pub enum SettingValue {
    Bool(bool),
    Integer(i64),
    Float(f64),
    String(String),
}

impl SettingValue {
    fn to_item(&self) -> Item {
        Item::Value(match self {
            Self::Bool(b) => Value::from(*b),
            Self::Integer(i) => Value::from(*i),
            Self::Float(f) => Value::from(*f),
            Self::String(s) => Value::from(s.as_str()),
        })
    }

    fn from_item(item: &Item) -> Option<Self> {
        let value = item.as_value()?;
        value
            .as_bool()
            .map(Self::Bool)
            .or_else(|| value.as_integer().map(Self::Integer))
            .or_else(|| value.as_float().map(Self::Float))
            .or_else(|| value.as_str().map(|s| Self::String(s.to_string())))
    }
}

/// What a known key accepts.
#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Bool,
    Integer {
        min: Option<i64>,
        max: Option<i64>,
    },
    String,
    /// One of a fixed set of strings.
    Choice(Vec<String>),
}

impl Kind {
    fn accepts(&self, value: &SettingValue) -> bool {
        match (self, value) {
            (Self::Bool, SettingValue::Bool(_)) | (Self::String, SettingValue::String(_)) => true,
            (Self::Integer { min, max }, SettingValue::Integer(i)) => {
                min.is_none_or(|m| *i >= m) && max.is_none_or(|m| *i <= m)
            }
            (Self::Choice(options), SettingValue::String(s)) => options.contains(s),
            _ => false,
        }
    }
}

#[derive(Debug, Clone)]
struct KeySpec {
    kind: Kind,
    default: Option<SettingValue>,
}

/// The keys of one scope kind the host knows. Unknown keys are allowed and kept as written.
#[derive(Debug, Clone, Default)]
pub struct Schema {
    keys: BTreeMap<String, KeySpec>,
}

impl Schema {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Declares a dotted key (`look.theme`), what it accepts and its default.
    #[must_use]
    pub fn key(mut self, path: &str, kind: Kind, default: Option<SettingValue>) -> Self {
        self.keys
            .insert(path.to_string(), KeySpec { kind, default });
        self
    }
}

/// Announced after a value changed on disk through [`Settings`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub scope: Scope,
    pub key: String,
}

/// Errors from settings. Codes follow `module-layer-function-type`.
#[derive(Debug, Error)]
pub enum SettingsError {
    #[error(transparent)]
    Path(#[from] PathsError),
    #[error("couldn't read the settings file `{path}`")]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("the settings file `{path}` isn't valid TOML: {detail}")]
    Parse { path: PathBuf, detail: String },
    #[error("couldn't save the settings file `{path}`; nothing was changed")]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("`{0}` isn't a valid setting name")]
    BadKey(String),
    #[error("`{key}` doesn't accept that value")]
    InvalidValue { key: String },
    #[error("`{key}` can't be set because `{blocker}` is not a table")]
    Conflict { key: String, blocker: String },
}

impl SettingsError {
    /// The stable error code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Path(e) => e.code(),
            Self::Read { .. } => "croft-settings-read-io",
            Self::Parse { .. } => "croft-settings-read-parse",
            Self::Write { .. } => "croft-settings-write-io",
            Self::BadKey(_) => "croft-settings-key-badKey",
            Self::InvalidValue { .. } => "croft-settings-set-invalidValue",
            Self::Conflict { .. } => "croft-settings-set-conflict",
        }
    }
}

/// Reads and writes settings files.
pub struct Settings {
    paths: Paths,
    schemas: BTreeMap<ScopeKind, Schema>,
    changes: broadcast::Sender<Change>,
}

fn split_key(key: &str) -> Result<Vec<&str>, SettingsError> {
    let parts: Vec<&str> = key.split('.').collect();
    let ok = parts.iter().all(|p| {
        !p.is_empty()
            && p.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
    });
    if ok {
        Ok(parts)
    } else {
        Err(SettingsError::BadKey(key.to_string()))
    }
}

impl Settings {
    #[must_use]
    pub fn new(paths: Paths) -> Self {
        let (changes, _) = broadcast::channel(64);
        Self {
            paths,
            schemas: BTreeMap::new(),
            changes,
        }
    }

    /// Registers the host's keys for one scope kind.
    #[must_use]
    pub fn with_schema(mut self, kind: ScopeKind, schema: Schema) -> Self {
        self.schemas.insert(kind, schema);
        self
    }

    /// Changes made through this value, for the shell and for sprouts that watch a setting.
    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<Change> {
        self.changes.subscribe()
    }

    fn spec(&self, scope: &Scope, key: &str) -> Option<&KeySpec> {
        self.schemas.get(&scope.kind())?.keys.get(key)
    }

    fn load(&self, scope: &Scope) -> Result<(PathBuf, DocumentMut), SettingsError> {
        let path = scope.file(&self.paths)?;
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
            Err(source) => return Err(SettingsError::Read { path, source }),
        };
        let doc = text
            .parse::<DocumentMut>()
            .map_err(|e| SettingsError::Parse {
                path: path.clone(),
                detail: e.message().to_string(),
            })?;
        Ok((path, doc))
    }

    /// The value of a dotted key, its default when unset, or `None`.
    ///
    /// # Errors
    ///
    /// A bad key, an unreadable or invalid file, or a stored value the schema refuses.
    pub fn get(&self, scope: &Scope, key: &str) -> Result<Option<SettingValue>, SettingsError> {
        let parts = split_key(key)?;
        let (_, doc) = self.load(scope)?;
        let mut item = Some(doc.as_item());
        for part in &parts {
            item = item
                .and_then(|i| i.as_table_like())
                .and_then(|t| t.get(part));
        }
        let spec = self.spec(scope, key);
        match item.and_then(SettingValue::from_item) {
            Some(value) => match spec {
                Some(spec) if !spec.kind.accepts(&value) => Err(SettingsError::InvalidValue {
                    key: key.to_string(),
                }),
                _ => Ok(Some(value)),
            },
            None => Ok(spec.and_then(|s| s.default.clone())),
        }
    }

    /// Sets a dotted key and saves the file atomically. Unknown keys, comments and order in the
    /// file are kept.
    ///
    /// # Errors
    ///
    /// A bad key, a value the schema refuses, a key path blocked by a non-table, or a failed
    /// write (the file is then unchanged).
    pub fn set(&self, scope: &Scope, key: &str, value: SettingValue) -> Result<(), SettingsError> {
<<<<<<< HEAD
        self.set_many(scope, vec![(key.to_string(), value)])
    }

    /// Sets several keys in one atomic write: either all of them are saved or none.
    ///
    /// # Errors
    ///
    /// As [`Settings::set`], for any of the entries; nothing is written then.
    pub fn set_many(
        &self,
        scope: &Scope,
        entries: Vec<(String, SettingValue)>,
    ) -> Result<(), SettingsError> {
        let mut parsed = Vec::with_capacity(entries.len());
        for (key, value) in &entries {
            let parts = split_key(key)?;
            if let Some(spec) = self.spec(scope, key)
                && !spec.kind.accepts(value)
            {
                return Err(SettingsError::InvalidValue { key: key.clone() });
            }
            parsed.push(parts);
        }
        let (path, mut doc) = self.load(scope)?;
        for ((key, value), parts) in entries.iter().zip(&parsed) {
            let (last, parents) = parts
                .split_last()
                .ok_or_else(|| SettingsError::BadKey(key.clone()))?;
            let mut table: &mut Table = doc.as_table_mut();
            for (depth, part) in parents.iter().enumerate() {
                let entry = table.entry(part).or_insert_with(|| {
                    let mut t = Table::new();
                    t.set_implicit(true);
                    Item::Table(t)
                });
                table = entry
                    .as_table_mut()
                    .ok_or_else(|| SettingsError::Conflict {
                        key: key.clone(),
                        blocker: parts[..=depth].join("."),
                    })?;
            }
            // Replace in place when the key exists: `insert` would drop the comment above it.
            match table.get_mut(last) {
                Some(existing) => {
                    let decor = existing.as_value().map(|v| v.decor().clone());
                    *existing = value.to_item();
                    if let (Some(decor), Some(new)) = (decor, existing.as_value_mut()) {
                        *new.decor_mut() = decor;
                    }
                }
                None => {
                    table.insert(last, value.to_item());
                }
=======
        let parts = split_key(key)?;
        if let Some(spec) = self.spec(scope, key)
            && !spec.kind.accepts(&value)
        {
            return Err(SettingsError::InvalidValue {
                key: key.to_string(),
            });
        }
        let (path, mut doc) = self.load(scope)?;
        let (last, parents) = parts
            .split_last()
            .ok_or_else(|| SettingsError::BadKey(key.into()))?;
        let mut table: &mut Table = doc.as_table_mut();
        for (depth, part) in parents.iter().enumerate() {
            let entry = table.entry(part).or_insert_with(|| {
                let mut t = Table::new();
                t.set_implicit(true);
                Item::Table(t)
            });
            table = entry
                .as_table_mut()
                .ok_or_else(|| SettingsError::Conflict {
                    key: key.to_string(),
                    blocker: parts[..=depth].join("."),
                })?;
        }
        // Replace in place when the key exists: `insert` would drop the comment above it.
        match table.get_mut(last) {
            Some(existing) => {
                let decor = existing.as_value().map(|v| v.decor().clone());
                *existing = value.to_item();
                if let (Some(decor), Some(new)) = (decor, existing.as_value_mut()) {
                    *new.decor_mut() = decor;
                }
            }
            None => {
                table.insert(last, value.to_item());
>>>>>>> origin/main
            }
        }
        atomic::write(&path, doc.to_string().as_bytes())
            .map_err(|source| SettingsError::Write { path, source })?;
<<<<<<< HEAD
        for (key, _) in entries {
            // No subscriber is fine: nobody is watching.
            let _ = self.changes.send(Change {
                scope: scope.clone(),
                key,
            });
        }
=======
        // No subscriber is fine: nobody is watching.
        let _ = self.changes.send(Change {
            scope: scope.clone(),
            key: key.to_string(),
        });
>>>>>>> origin/main
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn theme_schema() -> Schema {
        Schema::new()
            .key(
                "look.theme",
                Kind::Choice(vec!["one-dark".into(), "one-light".into()]),
                Some(SettingValue::String("one-dark".into())),
            )
            .key(
                "memory.liveBudgetMb",
                Kind::Integer {
                    min: Some(64),
                    max: None,
                },
                None,
            )
            .key("updates.check", Kind::Bool, Some(SettingValue::Bool(true)))
    }

    fn settings(dir: &TempDir) -> Settings {
        Settings::new(Paths::under(dir.path()))
            .with_schema(ScopeKind::Croft, theme_schema())
            .with_schema(ScopeKind::Field, theme_schema())
    }

    fn all_scopes() -> Vec<Scope> {
        vec![
            Scope::Croft,
            Scope::Field("work".into()),
            Scope::SproutInField {
                field: "work".into(),
                sprout: "srctool.sample-notes".into(),
            },
        ]
    }

    #[test]
    fn fr_11_settings_round_trip_per_scope() {
        let dir = TempDir::new().expect("tempdir");
        let s = settings(&dir);
        for scope in all_scopes() {
            s.set(&scope, "editor.fontSize", SettingValue::Integer(13))
                .expect("set");
            s.set(&scope, "editor.ligatures", SettingValue::Bool(true))
                .expect("set");
            s.set(&scope, "name", SettingValue::String("x".into()))
                .expect("set");
            assert_eq!(
                s.get(&scope, "editor.fontSize").expect("get"),
                Some(SettingValue::Integer(13))
            );
            assert_eq!(
                s.get(&scope, "editor.ligatures").expect("get"),
                Some(SettingValue::Bool(true))
            );
            assert_eq!(
                s.get(&scope, "name").expect("get"),
                Some(SettingValue::String("x".into()))
            );
            assert_eq!(s.get(&scope, "editor.other").expect("get"), None);
        }
        // Each scope is its own readable file, as the Architecture note lays out.
        let root = dir.path().join("data");
        assert!(root.join("settings.toml").is_file());
        assert!(root.join("fields/work/field.toml").is_file());
        assert!(
            root.join("fields/work/sprouts/srctool.sample-notes/settings.toml")
                .is_file()
        );
        let text = fs::read_to_string(root.join("settings.toml")).expect("read");
        assert!(
            text.contains("[editor]") && text.contains("fontSize = 13"),
            "{text}"
        );
    }

    #[test]
    fn fr_11_defaults_apply_until_a_value_is_set() {
        let dir = TempDir::new().expect("tempdir");
        let s = settings(&dir);
        assert_eq!(
            s.get(&Scope::Croft, "look.theme").expect("get"),
            Some(SettingValue::String("one-dark".into()))
        );
        s.set(
            &Scope::Croft,
            "look.theme",
            SettingValue::String("one-light".into()),
        )
        .expect("set");
        assert_eq!(
            s.get(&Scope::Croft, "look.theme").expect("get"),
            Some(SettingValue::String("one-light".into()))
        );
    }

    #[test]
    fn fr_11_unknown_keys_and_comments_survive_a_write() {
        let dir = TempDir::new().expect("tempdir");
        let s = settings(&dir);
        let path = dir.path().join("data/settings.toml");
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        fs::write(
            &path,
            "# my notes\nfromNewerCroft = [1, 2]\n\n[look]\n# keep me\ntheme = \"one-dark\"\n",
        )
        .expect("seed");
        s.set(
            &Scope::Croft,
            "look.theme",
            SettingValue::String("one-light".into()),
        )
        .expect("set");
        let text = fs::read_to_string(&path).expect("read");
        assert!(text.contains("# my notes"), "{text}");
        assert!(text.contains("fromNewerCroft = [1, 2]"), "{text}");
        assert!(text.contains("# keep me"), "{text}");
        assert!(text.contains("theme = \"one-light\""), "{text}");
    }

    #[test]
    fn fr_11_a_bad_value_is_refused_with_its_code_and_changes_nothing() {
        let dir = TempDir::new().expect("tempdir");
        let s = settings(&dir);
        let bad = [
            ("look.theme", SettingValue::String("neon".into())),
            ("look.theme", SettingValue::Integer(1)),
            ("memory.liveBudgetMb", SettingValue::Integer(8)),
            ("memory.liveBudgetMb", SettingValue::String("big".into())),
            ("updates.check", SettingValue::String("yes".into())),
        ];
        for (key, value) in bad {
            let err = s.set(&Scope::Croft, key, value).expect_err(key);
            assert_eq!(err.code(), "croft-settings-set-invalidValue", "{key}");
        }
        assert!(!dir.path().join("data/settings.toml").exists());
    }

    #[test]
    fn fr_11_a_hand_edited_bad_value_is_refused_on_read() {
        let dir = TempDir::new().expect("tempdir");
        let s = settings(&dir);
        let path = dir.path().join("data/settings.toml");
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        fs::write(&path, "[look]\ntheme = \"neon\"\n").expect("seed");
        let err = s.get(&Scope::Croft, "look.theme").expect_err("bad");
        assert_eq!(err.code(), "croft-settings-set-invalidValue");
    }

    #[test]
    fn fr_11_invalid_toml_is_reported_without_touching_the_file() {
        let dir = TempDir::new().expect("tempdir");
        let s = settings(&dir);
        let path = dir.path().join("data/settings.toml");
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        fs::write(&path, "this is = = not toml").expect("seed");
        let err = s
            .set(&Scope::Croft, "a.b", SettingValue::Bool(true))
            .expect_err("parse");
        assert_eq!(err.code(), "croft-settings-read-parse");
        assert_eq!(
            fs::read_to_string(&path).expect("read"),
            "this is = = not toml"
        );
    }

    #[test]
    fn fr_11_key_names_and_table_conflicts_are_refused() {
        let dir = TempDir::new().expect("tempdir");
        let s = settings(&dir);
        for bad in ["", ".a", "a.", "a..b", "a b", "a/b"] {
            let err = s
                .set(&Scope::Croft, bad, SettingValue::Bool(true))
                .expect_err(bad);
            assert_eq!(err.code(), "croft-settings-key-badKey", "{bad:?}");
        }
        s.set(&Scope::Croft, "a", SettingValue::Integer(1))
            .expect("set");
        let err = s
            .set(&Scope::Croft, "a.b", SettingValue::Integer(2))
            .expect_err("conflict");
        assert_eq!(err.code(), "croft-settings-set-conflict");
    }

    #[test]
    fn nfr_5_a_field_or_sprout_id_cannot_escape_the_settings_folder() {
        let dir = TempDir::new().expect("tempdir");
        let s = settings(&dir);
        for scope in [
            Scope::Field("../x".into()),
            Scope::SproutInField {
                field: "f".into(),
                sprout: "../../x".into(),
            },
        ] {
            let err = s
                .set(&scope, "a", SettingValue::Bool(true))
                .expect_err("bad id");
            assert_eq!(err.code(), "croft-paths-id-badId");
        }
    }

    #[test]
<<<<<<< HEAD
    fn fr_11_set_many_is_all_or_nothing() {
        let dir = TempDir::new().expect("tempdir");
        let s = settings(&dir);
        let err = s
            .set_many(
                &Scope::Croft,
                vec![
                    (
                        "look.theme".into(),
                        SettingValue::String("one-light".into()),
                    ),
                    ("updates.check".into(), SettingValue::String("nope".into())),
                ],
            )
            .expect_err("second entry is invalid");
        assert_eq!(err.code(), "croft-settings-set-invalidValue");
        assert!(!dir.path().join("data/settings.toml").exists());
        s.set_many(
            &Scope::Croft,
            vec![
                (
                    "look.theme".into(),
                    SettingValue::String("one-light".into()),
                ),
                ("updates.check".into(), SettingValue::Bool(false)),
            ],
        )
        .expect("both valid");
        assert_eq!(
            s.get(&Scope::Croft, "updates.check").expect("get"),
            Some(SettingValue::Bool(false))
        );
    }

    #[test]
=======
>>>>>>> origin/main
    fn fr_11_a_change_event_names_the_scope_and_key() {
        let dir = TempDir::new().expect("tempdir");
        let s = settings(&dir);
        let mut rx = s.subscribe();
        s.set(
            &Scope::Croft,
            "look.theme",
            SettingValue::String("one-light".into()),
        )
        .expect("set");
        assert_eq!(
            rx.try_recv().expect("event"),
            Change {
                scope: Scope::Croft,
                key: "look.theme".into()
            }
        );
        // A refused write announces nothing.
        let _ = s.set(&Scope::Croft, "look.theme", SettingValue::Integer(3));
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn fr_11_a_write_is_atomic_a_crash_before_the_rename_leaves_the_old_file() {
        let dir = TempDir::new().expect("tempdir");
        let path = dir.path().join("settings.toml");
        atomic::write(&path, b"old = 1\n").expect("first write");
        let err = atomic::write_with(&path, b"new = 2\n", || Err(io::Error::other("power cut")))
            .expect_err("crash");
        assert_eq!(err.to_string(), "power cut");
        assert_eq!(fs::read_to_string(&path).expect("read"), "old = 1\n");
        let leftovers: Vec<_> = fs::read_dir(dir.path()).expect("ls").flatten().collect();
        assert_eq!(leftovers.len(), 1, "temp file left behind: {leftovers:?}");
    }
}
