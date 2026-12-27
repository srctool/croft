// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Fields: one setup of Croft per kind of work, one field per window (FR-7, ADR-23, Fields note).
//!
//! A field is a folder `fields/<id>/` with a `field.toml` (name, icon, color, purpose, look) that
//! this module reads and writes through [`Settings`]. Which sprouts are on in a field is the
//! `sprouts` module's business (L1-6); open projects and recents are `projects`' (L1-11).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::paths::{Paths, PathsError, check_id};
use crate::settings::{Kind, Schema, ScopeKind, SettingValue, Settings, SettingsError};

/// Field icons: a fixed set of Material Symbols names (Fields › In the window).
pub const ICONS: &[&str] = &[
    "folder",
    "code",
    "terminal",
    "edit_note",
    "brush",
    "palette",
    "movie",
    "photo_camera",
    "podcasts",
    "music_note",
    "sports_esports",
    "science",
    "school",
    "work",
    "home",
    "rocket_launch",
];
/// Field colors, by name.
pub const COLORS: &[&str] = &[
    "blue", "green", "red", "orange", "purple", "teal", "pink", "gray",
];
pub const DENSITIES: &[&str] = &["compact", "comfortable"];
pub const THEMES: &[&str] = &["one-dark", "one-light"];
pub const SKINS: &[&str] = &["material"];

/// The name of the field "Blank" creates.
pub const BLANK_NAME: &str = "My field";
const MAX_NAME_CHARS: usize = 60;

/// How a field looks: skin, density, theme and keymap preset (ADR-37).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Look {
    pub skin: String,
    pub density: String,
    pub theme: String,
    pub keymap: String,
    /// A color from [`COLORS`] to use instead of the theme's own; empty for the theme's.
    #[serde(default)]
    pub accent: String,
    /// The interface font; empty for the platform's.
    #[serde(default)]
    pub font: String,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            skin: "material".into(),
            density: "compact".into(),
            theme: "one-dark".into(),
            keymap: "default".into(),
            accent: String::new(),
            font: String::new(),
        }
    }
}

impl Look {
    /// # Errors
    ///
    /// [`FieldsError::Invalid`] naming the first value outside its set.
    pub fn validate(&self) -> Result<(), FieldsError> {
        in_set("look.skin", &self.skin, SKINS)?;
        in_set("look.density", &self.density, DENSITIES)?;
        in_set("look.theme", &self.theme, THEMES)?;
        check_id(&self.keymap).map_err(|_| FieldsError::Invalid("look.keymap"))?;
        if !self.accent.is_empty() {
            in_set("look.accent", &self.accent, COLORS)?;
        }
        if !font_name(&self.font) {
            return Err(FieldsError::Invalid("look.font"));
        }
        Ok(())
    }
}

/// A font family's name, or empty. It ends up in a style sheet, so nothing that could end a
/// declaration is accepted.
#[must_use]
pub fn font_name(value: &str) -> bool {
    value.chars().count() <= MAX_NAME_CHARS
        && value
            .chars()
            .all(|c| c.is_alphanumeric() || " -_".contains(c))
}

fn in_set(what: &'static str, value: &str, set: &[&str]) -> Result<(), FieldsError> {
    if set.contains(&value) {
        Ok(())
    } else {
        Err(FieldsError::Invalid(what))
    }
}

/// How a field treats projects (plans/field-modes.md): a project field has Croft manage them, a
/// general field has none and each sprout opens the folders it needs. A string so another mode
/// can be added later without breaking a sprout that treats an unknown one as project.
pub const MODES: &[&str] = &["project", "general"];

/// What a field is, without its id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldSpec {
    pub name: String,
    pub icon: String,
    pub color: String,
    /// "What is this field for?", optional.
    pub purpose: String,
    /// One of [`MODES`]; a field made before modes existed reads as `"project"`.
    pub mode: String,
    pub look: Look,
}

impl FieldSpec {
    /// The field "Blank" creates in onboarding.
    #[must_use]
    pub fn blank() -> Self {
        Self {
            name: BLANK_NAME.into(),
            icon: "folder".into(),
            color: "blue".into(),
            purpose: String::new(),
            mode: "project".into(),
            look: Look::default(),
        }
    }

    /// # Errors
    ///
    /// [`FieldsError::Invalid`] naming the first bad value.
    pub fn validate(&self) -> Result<(), FieldsError> {
        let name = self.name.trim();
        if name.is_empty()
            || name.chars().count() > MAX_NAME_CHARS
            || name.chars().any(char::is_control)
        {
            return Err(FieldsError::Invalid("name"));
        }
        in_set("icon", &self.icon, ICONS)?;
        in_set("color", &self.color, COLORS)?;
        in_set("mode", &self.mode, MODES)?;
        self.look.validate()
    }
}

/// A field with its id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Field {
    pub id: String,
    pub spec: FieldSpec,
}

/// A change to a field; `None` keeps the current value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FieldPatch {
    pub name: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub purpose: Option<String>,
    pub mode: Option<String>,
    pub look: Option<Look>,
}

/// Errors from fields. Codes follow `module-layer-function-type`.
#[derive(Debug, Error)]
pub enum FieldsError {
    #[error("`{0}` isn't a valid value for this field")]
    Invalid(&'static str),
    #[error("there is no field `{0}`")]
    NotFound(String),
    #[error("the field `{0}` is open in a window; close it there first")]
    InUse(String),
    #[error("couldn't change the field's files: {0}")]
    Io(#[from] io::Error),
    #[error(transparent)]
    Settings(#[from] SettingsError),
    #[error(transparent)]
    Path(#[from] PathsError),
}

impl FieldsError {
    /// The stable error code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Invalid(_) => "croft-fields-validate-invalid",
            Self::NotFound(_) => "croft-fields-get-notFound",
            Self::InUse(_) => "croft-fields-delete-inUse",
            Self::Io(_) => "croft-fields-store-io",
            Self::Settings(e) => e.code(),
            Self::Path(e) => e.code(),
        }
    }
}

fn schema() -> Schema {
    let choice = |set: &[&str]| Kind::Choice(set.iter().map(|s| (*s).to_string()).collect());
    let default = |v: &str| Some(SettingValue::String(v.to_string()));
    Schema::new()
        .key("name", Kind::String, None)
        .key("icon", choice(ICONS), default("folder"))
        .key("color", choice(COLORS), default("blue"))
        .key("purpose", Kind::String, default(""))
        .key("mode", choice(MODES), default("project"))
        .key("look.skin", choice(SKINS), default("material"))
        .key("look.density", choice(DENSITIES), default("compact"))
        .key("look.theme", choice(THEMES), default("one-dark"))
        .key("look.keymap", Kind::String, default("default"))
        .key("look.accent", Kind::String, default(""))
        .key("look.font", Kind::String, default(""))
}

fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-');
    let out: String = out.chars().take(40).collect();
    if out.is_empty() { "field".into() } else { out }
}

/// The fields on disk. Nothing is cached: every call reads the files, so a field that no window
/// has open costs no memory (Performance › What's allowed to run).
pub struct Fields {
    paths: Paths,
    settings: Settings,
}

impl Fields {
    #[must_use]
    pub fn new(paths: Paths) -> Self {
        let settings = Settings::new(paths.clone()).with_schema(ScopeKind::Field, schema());
        Self { paths, settings }
    }

    fn scope(id: &str) -> crate::settings::Scope {
        crate::settings::Scope::Field(id.to_string())
    }

    fn exists(&self, id: &str) -> Result<bool, FieldsError> {
        Ok(self.paths.field_dir(id)?.join("field.toml").is_file())
    }

    fn str_of(&self, id: &str, key: &str) -> Result<String, FieldsError> {
        match self.settings.get(&Self::scope(id), key)? {
            Some(SettingValue::String(s)) => Ok(s),
            _ => Ok(String::new()),
        }
    }

    /// One field.
    ///
    /// # Errors
    ///
    /// [`FieldsError::NotFound`] when there's no such field, or the file's errors.
    pub fn get(&self, id: &str) -> Result<Field, FieldsError> {
        if !self.exists(id)? {
            return Err(FieldsError::NotFound(id.to_string()));
        }
        let s = |key: &str| self.str_of(id, key);
        Ok(Field {
            id: id.to_string(),
            spec: FieldSpec {
                name: s("name")?,
                icon: s("icon")?,
                color: s("color")?,
                purpose: s("purpose")?,
                mode: s("mode")?,
                look: Look {
                    skin: s("look.skin")?,
                    density: s("look.density")?,
                    theme: s("look.theme")?,
                    keymap: s("look.keymap")?,
                    accent: s("look.accent")?,
                    font: s("look.font")?,
                },
            },
        })
    }

    /// Every field, by name. A folder without a readable `field.toml` is skipped.
    ///
    /// # Errors
    ///
    /// An unreadable fields folder.
    pub fn list(&self) -> Result<Vec<Field>, FieldsError> {
        let dir = self.paths.fields_dir();
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e.into()),
        };
        let mut fields = Vec::new();
        for entry in entries.flatten() {
            let Some(id) = entry.file_name().to_str().map(str::to_string) else {
                continue;
            };
            if check_id(&id).is_err() {
                continue;
            }
            if let Ok(field) = self.get(&id) {
                fields.push(field);
            }
        }
        fields.sort_by_key(|f| (f.spec.name.to_lowercase(), f.id.clone()));
        Ok(fields)
    }

    fn free_id(&self, name: &str) -> Result<String, FieldsError> {
        let base = slug(name);
        let mut id = base.clone();
        let mut n = 2;
        while self.paths.field_dir(&id)?.exists() {
            id = format!("{base}-{n}");
            n += 1;
        }
        Ok(id)
    }

    fn write_spec(&self, id: &str, spec: &FieldSpec) -> Result<(), FieldsError> {
        let v = |s: &str| SettingValue::String(s.to_string());
        self.settings.set_many(
            &Self::scope(id),
            vec![
                ("name".into(), v(spec.name.trim())),
                ("icon".into(), v(&spec.icon)),
                ("color".into(), v(&spec.color)),
                ("purpose".into(), v(spec.purpose.trim())),
                ("mode".into(), v(&spec.mode)),
                ("look.skin".into(), v(&spec.look.skin)),
                ("look.density".into(), v(&spec.look.density)),
                ("look.theme".into(), v(&spec.look.theme)),
                ("look.keymap".into(), v(&spec.look.keymap)),
                ("look.accent".into(), v(&spec.look.accent)),
                ("look.font".into(), v(&spec.look.font)),
            ],
        )?;
        Ok(())
    }

    /// Creates a field with a fresh id made from its name.
    ///
    /// # Errors
    ///
    /// [`FieldsError::Invalid`] for a bad value, or the file's errors.
    pub fn create(&self, spec: FieldSpec) -> Result<Field, FieldsError> {
        spec.validate()?;
        let id = self.free_id(&spec.name)?;
        self.write_spec(&id, &spec)?;
        self.get(&id)
    }

    /// Changes name, icon, color, purpose or look.
    ///
    /// # Errors
    ///
    /// [`FieldsError::NotFound`], [`FieldsError::Invalid`], or the file's errors; nothing changes
    /// on error.
    pub fn edit(&self, id: &str, patch: FieldPatch) -> Result<Field, FieldsError> {
        let mut spec = self.get(id)?.spec;
        if let Some(v) = patch.name {
            spec.name = v;
        }
        if let Some(v) = patch.icon {
            spec.icon = v;
        }
        if let Some(v) = patch.color {
            spec.color = v;
        }
        if let Some(v) = patch.purpose {
            spec.purpose = v;
        }
        if let Some(v) = patch.mode {
            spec.mode = v;
        }
        if let Some(v) = patch.look {
            spec.look = v;
        }
        spec.validate()?;
        self.write_spec(id, &spec)?;
        self.get(id)
    }

    /// Copies a field's setup under a new name: `field.toml`, `keymap.toml` and each sprout's
    /// `settings.toml`. Nothing else is copied (no history, no recent projects), and secrets live
    /// in the keychain, so they never travel.
    ///
    /// # Errors
    ///
    /// [`FieldsError::NotFound`], [`FieldsError::Invalid`] for a bad new name, or I/O errors.
    pub fn duplicate(&self, id: &str, new_name: &str) -> Result<Field, FieldsError> {
        let mut spec = self.get(id)?.spec;
        spec.name = new_name.to_string();
        spec.validate()?;
        let new_id = self.free_id(new_name)?;
        let from = self.paths.field_dir(id)?;
        let to = self.paths.field_dir(&new_id)?;
        copy_setup(&from, &to)?;
        self.write_spec(&new_id, &spec)?;
        self.get(&new_id)
    }

    /// Deletes a field's files, its sprouts' private data and its saved project state. Installed
    /// sprouts are shared and stay. The caller says whether a window has it open.
    ///
    /// # Errors
    ///
    /// [`FieldsError::NotFound`], [`FieldsError::InUse`], or I/O errors.
    pub fn delete(&self, id: &str, open_in_a_window: bool) -> Result<(), FieldsError> {
        if !self.exists(id)? {
            return Err(FieldsError::NotFound(id.to_string()));
        }
        if open_in_a_window {
            return Err(FieldsError::InUse(id.to_string()));
        }
        // Per-field data first: if this fails halfway, the field still lists and can be retried.
        for dir in [self.paths.state_dir(id)?, self.paths.field_data_dir(id)?] {
            if dir.is_dir() {
                fs::remove_dir_all(dir)?;
            }
        }
        fs::remove_dir_all(self.paths.field_dir(id)?)?;
        Ok(())
    }
}

fn copy_setup(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for file in ["field.toml", "keymap.toml", "sprouts.toml"] {
        let src = from.join(file);
        if src.is_file() {
            fs::copy(&src, to.join(file))?;
        }
    }
    let sprouts = from.join("sprouts");
    if let Ok(entries) = fs::read_dir(&sprouts) {
        for entry in entries.flatten() {
            let src = entry.path().join("settings.toml");
            if src.is_file() {
                let dir = to.join("sprouts").join(entry.file_name());
                fs::create_dir_all(&dir)?;
                fs::copy(&src, dir.join("settings.toml"))?;
            }
        }
    }
    Ok(())
}

/// Which window shows which field. One field per window; the same field may be open in several
/// windows, and then it is marked (Fields › In the window).
#[derive(Debug, Default)]
pub struct Windows {
    map: BTreeMap<String, String>,
    next: u32,
}

impl Windows {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Shows `field` in `window`, replacing what it showed.
    pub fn assign(&mut self, window: &str, field: &str) {
        self.map.insert(window.to_string(), field.to_string());
    }

    pub fn close(&mut self, window: &str) {
        self.map.remove(window);
    }

    #[must_use]
    pub fn field_of(&self, window: &str) -> Option<&str> {
        self.map.get(window).map(String::as_str)
    }

    #[must_use]
    pub fn windows_of(&self, field: &str) -> Vec<String> {
        self.map
            .iter()
            .filter(|(_, f)| f.as_str() == field)
            .map(|(w, _)| w.clone())
            .collect()
    }

    /// The fields some window has open: the only ones with anything loaded.
    #[must_use]
    pub fn active_fields(&self) -> BTreeSet<&str> {
        self.map.values().map(String::as_str).collect()
    }

    /// A window id not used before.
    pub fn fresh_window_id(&mut self) -> String {
        loop {
            self.next += 1;
            let id = format!("window-{}", self.next);
            if !self.map.contains_key(&id) {
                return id;
            }
        }
    }
}

/// A field and the windows it is open in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldInfo {
    pub field: Field,
    pub open_in: Vec<String>,
}

/// Fields and windows together: what the field menu works on.
pub struct Workspace {
    pub fields: Fields,
    pub windows: Windows,
}

impl Workspace {
    #[must_use]
    pub fn new(paths: Paths) -> Self {
        Self {
            fields: Fields::new(paths),
            windows: Windows::new(),
        }
    }

    /// Every field, marked with the windows it is open in.
    ///
    /// # Errors
    ///
    /// As [`Fields::list`].
    pub fn list(&self) -> Result<Vec<FieldInfo>, FieldsError> {
        Ok(self
            .fields
            .list()?
            .into_iter()
            .map(|field| {
                let open_in = self.windows.windows_of(&field.id);
                FieldInfo { field, open_in }
            })
            .collect())
    }

    /// Switches `window` to `field` (or opens it there first).
    ///
    /// # Errors
    ///
    /// [`FieldsError::NotFound`] when there's no such field.
    pub fn switch(&mut self, window: &str, field: &str) -> Result<(), FieldsError> {
        self.fields.get(field)?;
        self.windows.assign(window, field);
        Ok(())
    }

    /// "New Window with Field": a new window id showing `field`.
    ///
    /// # Errors
    ///
    /// [`FieldsError::NotFound`] when there's no such field.
    pub fn new_window_with_field(&mut self, field: &str) -> Result<String, FieldsError> {
        self.fields.get(field)?;
        let window = self.windows.fresh_window_id();
        self.windows.assign(&window, field);
        Ok(window)
    }

    /// # Errors
    ///
    /// As [`Fields::delete`]; a field open in a window is refused.
    pub fn delete(&self, id: &str) -> Result<(), FieldsError> {
        self.fields
            .delete(id, !self.windows.windows_of(id).is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn spec(name: &str) -> FieldSpec {
        FieldSpec {
            name: name.into(),
            ..FieldSpec::blank()
        }
    }

    fn ws(dir: &TempDir) -> Workspace {
        Workspace::new(Paths::under(dir.path()))
    }

    #[test]
    fn fr_7_create_switch_and_delete_a_field() {
        let dir = TempDir::new().expect("tempdir");
        let mut w = ws(&dir);
        let a = w.fields.create(spec("Software")).expect("create");
        let b = w.fields.create(spec("Streaming")).expect("create");
        assert_eq!((a.id.as_str(), b.id.as_str()), ("software", "streaming"));
        assert_eq!(w.fields.get("software").expect("get").spec.name, "Software");
        w.switch("main", "software").expect("switch");
        w.switch("main", "streaming").expect("switch again");
        assert_eq!(w.windows.field_of("main"), Some("streaming"));
        w.delete("software")
            .expect("delete the one no window shows");
        assert_eq!(w.fields.list().expect("list").len(), 1);
        let err = w.delete("streaming").expect_err("open in a window");
        assert_eq!(err.code(), "croft-fields-delete-inUse");
        assert_eq!(
            w.switch("main", "software").expect_err("gone").code(),
            "croft-fields-get-notFound"
        );
    }

    #[test]
    fn fr_7_ids_come_from_names_and_stay_unique() {
        let dir = TempDir::new().expect("tempdir");
        let f = Fields::new(Paths::under(dir.path()));
        let ids: Vec<String> = ["My field", "My field", "My  Field!", "ÄÖ", "  "]
            .iter()
            .map(|n| match f.create(spec(n)) {
                Ok(field) => field.id,
                Err(e) => e.code().to_string(),
            })
            .collect();
        assert_eq!(
            ids,
            [
                "my-field",
                "my-field-2",
                "my-field-3",
                "field",
                "croft-fields-validate-invalid"
            ]
        );
    }

    #[test]
    fn fr_7_new_window_with_field_opens_a_second_window_and_marks_the_field() {
        let dir = TempDir::new().expect("tempdir");
        let mut w = ws(&dir);
        w.fields.create(spec("Software")).expect("create");
        w.fields.create(spec("Streaming")).expect("create");
        w.switch("main", "software").expect("switch");
        let second = w.new_window_with_field("streaming").expect("new window");
        assert_ne!(second, "main");
        let info = w.list().expect("list");
        let by_id = |id: &str| {
            info.iter()
                .find(|i| i.field.id == id)
                .expect("field")
                .open_in
                .clone()
        };
        assert_eq!(by_id("software"), ["main"]);
        assert_eq!(by_id("streaming"), std::slice::from_ref(&second));
        // The same field in a third window is allowed and shows in both.
        let third = w.new_window_with_field("software").expect("new window");
        assert_eq!(by_id_after(&w, "software"), vec!["main".to_string(), third]);
        assert_eq!(
            w.new_window_with_field("nope").expect_err("unknown").code(),
            "croft-fields-get-notFound"
        );
    }

    fn by_id_after(w: &Workspace, id: &str) -> Vec<String> {
        let mut v = w.windows.windows_of(id);
        v.sort();
        v
    }

    #[test]
    fn nfr_4_only_fields_open_in_a_window_are_active() {
        let dir = TempDir::new().expect("tempdir");
        let mut w = ws(&dir);
        for n in ["A", "B", "C", "D", "E"] {
            w.fields.create(spec(n)).expect("create");
        }
        assert!(w.windows.active_fields().is_empty());
        w.switch("main", "b").expect("switch");
        w.new_window_with_field("d").expect("new window");
        assert_eq!(
            w.windows.active_fields().into_iter().collect::<Vec<_>>(),
            ["b", "d"]
        );
        // Listing reads files but leaves the five fields unloaded.
        w.list().expect("list");
        assert_eq!(w.windows.active_fields().len(), 2);
    }

    #[test]
    fn fr_7_a_field_has_a_mode_and_an_old_field_reads_as_project() {
        let dir = TempDir::new().expect("tempdir");
        let paths = Paths::under(dir.path());
        let f = Fields::new(paths.clone());
        // A field made before modes existed has no `mode` key.
        let old = f.create(spec("Old")).expect("create");
        let file = paths.field_dir(&old.id).expect("dir").join("field.toml");
        let text = fs::read_to_string(&file).expect("read");
        let without: String = text
            .lines()
            .filter(|l| !l.trim_start().starts_with("mode"))
            .map(|l| format!("{l}\n"))
            .collect();
        fs::write(&file, without).expect("write");
        assert_eq!(f.get(&old.id).expect("get").spec.mode, "project");
        // Each mode is written and read back; another value is refused.
        for mode in MODES {
            let made = f
                .create(FieldSpec {
                    mode: (*mode).into(),
                    ..spec(&format!("Made {mode}"))
                })
                .expect("create");
            assert_eq!(f.get(&made.id).expect("get").spec.mode, *mode);
        }
        let err = f
            .create(FieldSpec {
                mode: "remote".into(),
                ..spec("Bad")
            })
            .expect_err("unknown mode");
        assert_eq!(err.code(), "croft-fields-validate-invalid");
    }

    #[test]
    fn fr_7_edit_changes_a_fields_mode_and_refuses_an_unknown_one() {
        let dir = TempDir::new().expect("tempdir");
        let f = Fields::new(Paths::under(dir.path()));
        let field = f.create(spec("Files")).expect("create");
        assert_eq!(field.spec.mode, "project");
        let edited = f
            .edit(
                &field.id,
                FieldPatch {
                    mode: Some("general".into()),
                    ..FieldPatch::default()
                },
            )
            .expect("edit");
        assert_eq!(edited.spec.mode, "general");
        let bad = FieldPatch {
            mode: Some("nope".into()),
            ..FieldPatch::default()
        };
        assert_eq!(
            f.edit(&field.id, bad).expect_err("bad").code(),
            "croft-fields-validate-invalid"
        );
        assert_eq!(f.get(&field.id).expect("get").spec.mode, "general");
    }

    #[test]
    fn fr_7_edit_changes_only_what_it_is_given_and_refuses_bad_values() {
        let dir = TempDir::new().expect("tempdir");
        let f = Fields::new(Paths::under(dir.path()));
        let field = f.create(spec("Software")).expect("create");
        let edited = f
            .edit(
                &field.id,
                FieldPatch {
                    icon: Some("code".into()),
                    color: Some("green".into()),
                    ..FieldPatch::default()
                },
            )
            .expect("edit");
        assert_eq!(
            (
                edited.spec.icon.as_str(),
                edited.spec.color.as_str(),
                edited.spec.name.as_str()
            ),
            ("code", "green", "Software")
        );
        for bad in [
            FieldPatch {
                icon: Some("not-an-icon".into()),
                ..FieldPatch::default()
            },
            FieldPatch {
                color: Some("plaid".into()),
                ..FieldPatch::default()
            },
            FieldPatch {
                name: Some("   ".into()),
                ..FieldPatch::default()
            },
            FieldPatch {
                look: Some(Look {
                    density: "tiny".into(),
                    ..Look::default()
                }),
                ..FieldPatch::default()
            },
        ] {
            assert_eq!(
                f.edit(&field.id, bad).expect_err("bad").code(),
                "croft-fields-validate-invalid"
            );
        }
        assert_eq!(f.get(&field.id).expect("get"), edited);
    }

    #[test]
    fn fr_7_duplicate_copies_settings_but_not_history_or_recent_projects() {
        let dir = TempDir::new().expect("tempdir");
        let f = Fields::new(Paths::under(dir.path()));
        let field = f.create(spec("Software")).expect("create");
        let from = Paths::under(dir.path()).field_dir(&field.id).expect("dir");
        fs::write(from.join("keymap.toml"), "preset = \"jetbrains\"\n").expect("keymap");
        fs::create_dir_all(from.join("sprouts/srctool.tend")).expect("mkdir");
        fs::write(
            from.join("sprouts/srctool.tend/settings.toml"),
            "fontSize = 13\n",
        )
        .expect("sprout settings");
        fs::write(from.join("recent.toml"), "projects = [\"/secret/path\"]\n").expect("recent");
        fs::create_dir_all(from.join("history")).expect("mkdir");
        fs::write(from.join("history/log"), "x").expect("history");

        let copy = f
            .duplicate(&field.id, "Software (copy)")
            .expect("duplicate");
        assert_eq!(copy.id, "software-copy");
        assert_eq!(copy.spec.name, "Software (copy)");
        let to = Paths::under(dir.path()).field_dir(&copy.id).expect("dir");
        assert_eq!(
            fs::read_to_string(to.join("keymap.toml")).expect("keymap"),
            "preset = \"jetbrains\"\n"
        );
        assert_eq!(
            fs::read_to_string(to.join("sprouts/srctool.tend/settings.toml")).expect("settings"),
            "fontSize = 13\n"
        );
        assert!(!to.join("recent.toml").exists());
        assert!(!to.join("history").exists());
        assert_eq!(
            f.get(&field.id).expect("original untouched").spec.name,
            "Software"
        );
    }

    #[test]
    fn fr_7_delete_removes_the_fields_files_data_and_state_only() {
        let dir = TempDir::new().expect("tempdir");
        let paths = Paths::under(dir.path());
        let f = Fields::new(paths.clone());
        let a = f.create(spec("A")).expect("create");
        let b = f.create(spec("B")).expect("create");
        for id in [&a.id, &b.id] {
            fs::create_dir_all(paths.storage_dir(id, "s.x").expect("dir")).expect("mkdir");
            fs::create_dir_all(paths.state_dir(id).expect("dir")).expect("mkdir");
        }
        fs::create_dir_all(paths.sprout_dir("s.x", "1.0.0").expect("dir"))
            .expect("installed sprout");
        f.delete(&a.id, false).expect("delete");
        assert!(!paths.field_dir(&a.id).expect("dir").exists());
        assert!(!paths.storage_dir(&a.id, "s.x").expect("dir").exists());
        assert!(!paths.state_dir(&a.id).expect("dir").exists());
        assert!(paths.field_dir(&b.id).expect("dir").exists());
        assert!(paths.storage_dir(&b.id, "s.x").expect("dir").exists());
        assert!(
            paths.sprout_dir("s.x", "1.0.0").expect("dir").exists(),
            "installed sprouts are shared"
        );
    }

    #[test]
    fn nfr_5_a_field_id_that_could_escape_is_refused_everywhere() {
        let dir = TempDir::new().expect("tempdir");
        let f = Fields::new(Paths::under(dir.path()));
        assert_eq!(
            f.get("../x").expect_err("bad id").code(),
            "croft-paths-id-badId"
        );
        assert_eq!(
            f.delete("../x", false).expect_err("bad id").code(),
            "croft-paths-id-badId"
        );
    }

    #[test]
    fn fr_7_the_blank_field_is_valid_and_has_the_documented_name() {
        let dir = TempDir::new().expect("tempdir");
        let f = Fields::new(Paths::under(dir.path()));
        let field = f.create(FieldSpec::blank()).expect("create");
        assert_eq!(field.spec.name, "My field");
        assert_eq!(field.spec.look, Look::default());
    }
}
