// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The typed commands behind Settings › Keymap (L2-8, FR-46, H25): what can be bound, with its
//! keys and conflicts, and the changes. The changes are `keymap.toml` in the field's folder.

use croft_core::dock::Dock;
use croft_core::keymap::{self, Entry, Keymap, KeymapError, Row, Scope, SproutCommands};
use croft_core::paths::Paths;
use croft_core::sprouts::Sprouts;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use specta::Type;
use tauri::State;
use tauri_specta::Event as _;

use crate::api_cmd::ApiState;
use crate::fields_cmd::CommandError;
use crate::install_cmd::InstallState;

/// A sprout reported switcher items, or the keymap changed: read the page again.
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct KeymapChanged {
    pub field: String,
}

impl From<KeymapError> for CommandError {
    fn from(e: KeymapError) -> Self {
        Self {
            code: e.code().to_owned(),
            message: e.to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ConflictDto {
    pub command: String,
    pub title: String,
    pub source: String,
    pub when: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct KeyDto {
    pub key: String,
    /// `anywhere`, `sprout` or `when`.
    pub scope: String,
    /// The user set it.
    pub changed: bool,
    pub conflicts: Vec<ConflictDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct KeymapRowDto {
    pub id: String,
    pub title: String,
    /// `Croft` or a sprout's name.
    pub source: String,
    pub sprout: Option<String>,
    pub when: Option<String>,
    /// Where it works until the user widens it.
    pub scope: String,
    pub keys: Vec<KeyDto>,
    /// A key is kept for something that isn't there now.
    pub missing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct KeymapPageDto {
    pub preset: String,
    pub presets: Vec<String>,
    pub rows: Vec<KeymapRowDto>,
}

fn scope_name(scope: &Scope) -> &'static str {
    match scope {
        Scope::Anywhere => "anywhere",
        Scope::Sprout => "sprout",
        Scope::When => "when",
    }
}

fn scope_of(name: Option<&str>) -> Result<Option<Scope>, CommandError> {
    match name {
        None => Ok(None),
        Some("anywhere") => Ok(Some(Scope::Anywhere)),
        Some("sprout") => Ok(Some(Scope::Sprout)),
        Some("when") => Ok(Some(Scope::When)),
        Some(other) => Err(CommandError {
            code: "croft-keymap-bind-badScope".into(),
            message: format!("`{other}` isn't a scope (anywhere, sprout or when)"),
        }),
    }
}

fn row_dto(row: Row) -> KeymapRowDto {
    KeymapRowDto {
        id: row.entry.id,
        title: row.entry.title,
        source: row.entry.source,
        sprout: row.entry.sprout,
        when: row.entry.when,
        scope: scope_name(&row.entry.scope).into(),
        missing: row.missing,
        keys: row
            .keys
            .into_iter()
            .map(|k| KeyDto {
                key: k.key,
                scope: scope_name(&k.scope).into(),
                changed: k.changed,
                conflicts: k
                    .conflicts
                    .into_iter()
                    .map(|c| ConflictDto {
                        command: c.command,
                        title: c.title,
                        source: c.source,
                        when: c.when,
                    })
                    .collect(),
            })
            .collect(),
    }
}

fn keymap_path(paths: &Paths, field: &str) -> Result<std::path::PathBuf, CommandError> {
    Ok(paths
        .field_dir(field)
        .map_err(|e| CommandError {
            code: "croft-keymap-state-badField".into(),
            message: e.to_string(),
        })?
        .join("keymap.toml"))
}

/// What the sprouts on in the field contribute, with the items they reported for switchers.
fn sprouts_of(paths: &Paths, api: &croft_core::api::Api, field: &str) -> Vec<SproutCommands> {
    let sprouts = Sprouts::new(paths.clone());
    let reported = api.switchers(field);
    let Ok(on) = sprouts.enabled_in(field) else {
        return Vec::new();
    };
    on.into_iter()
        .filter_map(|enabled| {
            let installed = sprouts.get(&enabled.id).ok()?;
            let contributes = sprouts.contributions(field, &enabled.id).ok()?;
            let text =
                |item: &Value, key: &str| item.get(key).and_then(Value::as_str).map(str::to_owned);
            let list = |point: &str| -> Vec<Value> {
                contributes
                    .get(point)
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default()
            };
            Some(SproutCommands {
                id: enabled.id.clone(),
                name: installed.name,
                commands: list("commands")
                    .iter()
                    .filter_map(|c| {
                        Some((
                            text(c, "id")?,
                            text(c, "title")?,
                            text(c, "keybinding"),
                            text(c, "when"),
                        ))
                    })
                    .collect(),
                switchers: list("switchers")
                    .iter()
                    .filter_map(|s| {
                        Some((text(s, "id")?, text(s, "title")?, text(s, "keybinding")))
                    })
                    .collect(),
                items: reported
                    .iter()
                    .filter(|(sprout, ..)| *sprout == enabled.id)
                    .map(|(_, id, switcher)| (id.clone(), switcher.items.clone()))
                    .collect(),
            })
        })
        .collect()
}

fn catalog_of(paths: &Paths, api: &croft_core::api::Api, field: &str, preset: &str) -> Vec<Entry> {
    let sprouts = sprouts_of(paths, api, field);
    let order: Vec<String> = Dock::new(paths.clone())
        .items(field)
        .map(|items| items.into_iter().map(|i| i.id).collect())
        .unwrap_or_default();
    keymap::catalog(preset, &sprouts, &order)
}

fn page(
    paths: &Paths,
    api: &croft_core::api::Api,
    field: &str,
) -> Result<KeymapPageDto, CommandError> {
    let keymap = Keymap::load(&keymap_path(paths, field)?)?;
    let catalog = catalog_of(paths, api, field, &keymap.preset);
    Ok(KeymapPageDto {
        presets: keymap::PRESET_NAMES
            .iter()
            .map(|p| (*p).to_owned())
            .collect(),
        rows: keymap.rows(&catalog).into_iter().map(row_dto).collect(),
        preset: keymap.preset,
    })
}

#[tauri::command]
#[specta::specta]
pub fn keymap_page(
    install: State<'_, InstallState>,
    api: State<'_, ApiState>,
    field: String,
) -> Result<KeymapPageDto, CommandError> {
    page(&install.0, &api.api, &field)
}

/// What recording a key would collide with, before it is set.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct KeyCheckDto {
    /// The key as it is kept.
    pub key: String,
    pub reserved: bool,
    pub conflicts: Vec<ConflictDto>,
}

#[tauri::command]
#[specta::specta]
pub fn keymap_check(
    install: State<'_, InstallState>,
    api: State<'_, ApiState>,
    field: String,
    command: String,
    key: String,
    scope: Option<String>,
) -> Result<KeyCheckDto, CommandError> {
    let key = keymap::normalize(&key)?;
    let keymap = Keymap::load(&keymap_path(&install.0, &field)?)?;
    let catalog = catalog_of(&install.0, &api.api, &field, &keymap.preset);
    let entry = catalog
        .iter()
        .find(|e| e.id == command)
        .ok_or_else(|| KeymapError::UnknownCommand(command.clone()))?;
    let scope = scope_of(scope.as_deref())?;
    Ok(KeyCheckDto {
        reserved: keymap::is_reserved(&key),
        conflicts: keymap
            .conflicts(&catalog, entry, &key, scope.as_ref())
            .into_iter()
            .map(|c| ConflictDto {
                command: c.command,
                title: c.title,
                source: c.source,
                when: c.when,
            })
            .collect(),
        key,
    })
}

/// A change to the keymap, then the page as it is now.
fn change(
    install: &InstallState,
    api: &ApiState,
    app: &tauri::AppHandle,
    field: &str,
    apply: impl FnOnce(&mut Keymap, &[Entry]) -> Result<(), KeymapError>,
) -> Result<KeymapPageDto, CommandError> {
    let path = keymap_path(&install.0, field)?;
    let mut keymap = Keymap::load(&path)?;
    let catalog = catalog_of(&install.0, &api.api, field, &keymap.preset);
    apply(&mut keymap, &catalog)?;
    keymap.save(&path)?;
    if let Err(e) = (KeymapChanged {
        field: field.to_owned(),
    })
    .emit(app)
    {
        tracing::warn!("couldn't tell the shell the keymap changed: {e}");
    }
    page(&install.0, &api.api, field)
}

#[tauri::command]
#[specta::specta]
#[allow(clippy::too_many_arguments)]
pub fn keymap_bind(
    app: tauri::AppHandle,
    install: State<'_, InstallState>,
    api: State<'_, ApiState>,
    field: String,
    command: String,
    key: String,
    scope: Option<String>,
    replace: bool,
) -> Result<KeymapPageDto, CommandError> {
    let scope = scope_of(scope.as_deref())?;
    change(&install, &api, &app, &field, |keymap, catalog| {
        keymap.bind(catalog, &command, &key, scope, replace)
    })
}

#[tauri::command]
#[specta::specta]
pub fn keymap_unbind(
    app: tauri::AppHandle,
    install: State<'_, InstallState>,
    api: State<'_, ApiState>,
    field: String,
    command: String,
    key: String,
) -> Result<KeymapPageDto, CommandError> {
    change(&install, &api, &app, &field, |keymap, _| {
        keymap.unbind(&command, &key)
    })
}

/// Back to the preset for one command (`command`), one sprout's commands (`sprout`, by the id
/// prefix its commands share), or the whole field (neither).
#[tauri::command]
#[specta::specta]
pub fn keymap_reset(
    app: tauri::AppHandle,
    install: State<'_, InstallState>,
    api: State<'_, ApiState>,
    field: String,
    command: Option<String>,
    sprout: Option<String>,
) -> Result<KeymapPageDto, CommandError> {
    change(&install, &api, &app, &field, |keymap, catalog| {
        let of_sprout: Vec<&str> = sprout
            .as_deref()
            .map(|s| {
                catalog
                    .iter()
                    .filter(|e| e.sprout.as_deref() == Some(s))
                    .map(|e| e.id.as_str())
                    .collect()
            })
            .unwrap_or_default();
        match (&command, &sprout) {
            (Some(c), _) => keymap.reset(|id| id == c),
            (None, Some(_)) => keymap.reset(|id| of_sprout.contains(&id)),
            (None, None) => keymap.reset(|_| true),
        }
        Ok(())
    })
}

#[tauri::command]
#[specta::specta]
pub fn keymap_set_preset(
    app: tauri::AppHandle,
    install: State<'_, InstallState>,
    api: State<'_, ApiState>,
    field: String,
    preset: String,
) -> Result<KeymapPageDto, CommandError> {
    change(&install, &api, &app, &field, |keymap, _| {
        keymap.set_preset(&preset)
    })
}
