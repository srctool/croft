// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The typed commands behind onboarding and installing by drop (FR-1). The logic is
//! `croft_core::installer`; this file converts types and shows the file picker.

use std::path::PathBuf;

use croft_core::field_file;
use croft_core::installer::{self, Change, Choice, Dropped, InstallerError, Review, ReviewPart};
use croft_core::package::{Confirmed, Trust};
use croft_core::paths::Paths;
use croft_core::sprouts::Sprouts;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::fields_cmd::{CommandError, FieldSpecDto};

pub struct InstallState(pub Paths);

impl From<InstallerError> for CommandError {
    fn from(e: InstallerError) -> Self {
        Self {
            code: e.code().to_string(),
            message: e.to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ReviewPartDto {
    pub id: String,
    pub title: String,
    pub required: bool,
    pub default: bool,
    pub needs: Vec<String>,
    pub supported: bool,
    pub permissions: Vec<String>,
    pub memory_mb: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ReviewDto {
    pub path: String,
    pub id: String,
    pub name: String,
    pub version: String,
    /// `new`, `same`, `update` or `downgrade`.
    pub change: String,
    pub from: Option<String>,
    /// `pinned`, `new`, `changed`, `unsigned` or `dev`.
    pub trust: String,
    /// The signing key, to compare with the author's.
    pub key: Option<String>,
    /// Bytes, as `u32`: packages are capped well below 4 GB.
    pub size: u32,
    pub parts: Vec<ReviewPartDto>,
    pub warnings: Vec<String>,
    /// SVG source, or `null` to draw the initial.
    pub icon: Option<String>,
    pub digest: String,
    /// An update that adds access to every file on the computer: it needs its own yes.
    pub adds_computer: bool,
}

impl From<ReviewPart> for ReviewPartDto {
    fn from(p: ReviewPart) -> Self {
        Self {
            id: p.id,
            title: p.title,
            required: p.required,
            default: p.default,
            needs: p.needs,
            supported: p.supported,
            permissions: p.permissions,
            memory_mb: p.memory_mb,
        }
    }
}

fn review_dto(path: String, r: Review) -> ReviewDto {
    let (change, from) = match r.change {
        Change::New => ("new", None),
        Change::Same => ("same", None),
        Change::Update { from } => ("update", Some(from)),
        Change::Downgrade { from } => ("downgrade", Some(from)),
    };
    let (trust, key) = match r.trust {
        None => ("dev", None),
        Some(Trust::Unsigned) => ("unsigned", None),
        Some(Trust::Pinned { key }) => ("pinned", Some(key)),
        Some(Trust::NewKey { key }) => ("new", Some(key)),
        Some(Trust::KeyChanged { offered, .. }) => ("changed", Some(offered)),
    };
    ReviewDto {
        path,
        id: r.id,
        name: r.name,
        version: r.version,
        change: change.into(),
        from,
        trust: trust.into(),
        key,
        size: u32::try_from(r.size).unwrap_or(u32::MAX),
        parts: r.parts.into_iter().map(ReviewPartDto::from).collect(),
        warnings: r.warnings,
        icon: r.icon,
        digest: r.digest,
        adds_computer: r.adds_computer,
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
pub struct ChoiceDto {
    pub parts: Vec<String>,
    pub unsigned: bool,
    pub new_key: bool,
    pub key_change: bool,
    pub downgrade: bool,
    /// The user said yes to an update that adds access to every file on the computer.
    pub computer: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct InstalledDto {
    pub id: String,
    pub name: String,
    pub version: String,
    pub dev: bool,
    /// The parts on in the field.
    pub parts: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct FieldSproutRefDto {
    pub id: String,
    pub download: String,
    pub public_key: String,
    pub parts: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct FieldFileDto {
    pub spec: FieldSpecDto,
    pub sprouts: Vec<FieldSproutRefDto>,
}

/// `sprout`, `field`, `dev`, `folder` or `other`.
#[tauri::command]
#[specta::specta]
pub fn install_classify(path: String) -> String {
    match installer::classify(&PathBuf::from(path)) {
        Dropped::Sprout => "sprout",
        Dropped::Field => "field",
        Dropped::DevFolder => "dev",
        Dropped::Folder => "folder",
        Dropped::Other => "other",
    }
    .into()
}

/// Async: checking a large package takes a moment.
#[tauri::command]
#[specta::specta]
pub async fn install_inspect(
    state: State<'_, InstallState>,
    path: String,
) -> Result<ReviewDto, CommandError> {
    let review = installer::inspect(&state.0, &PathBuf::from(&path))?;
    Ok(review_dto(path, review))
}

#[tauri::command]
#[specta::specta]
pub async fn install_commit(
    app: AppHandle,
    state: State<'_, InstallState>,
    sidecars: State<'_, crate::sidecar_cmd::SidecarState>,
    field: String,
    path: String,
    digest: String,
    choice: ChoiceDto,
) -> Result<(), CommandError> {
    let choice = Choice {
        parts: choice.parts,
        confirmed: Confirmed {
            unsigned: choice.unsigned,
            new_key: choice.new_key,
            key_change: choice.key_change,
        },
        allow_downgrade: choice.downgrade,
        computer: choice.computer,
    };
    let id = installer::install(&state.0, &PathBuf::from(path), &digest, &field, &choice)?;
    // An update's old helper stops; the next call starts the new one.
    sidecars.sidecars.stop_sprout(&id).await;
    crate::dock_cmd::sprouts_changed(&app);
    Ok(())
}

/// "Browse…": the OS's file picker for `.sprout` files. Empty when cancelled.
#[tauri::command]
#[specta::specta]
pub async fn install_pick(
    app: AppHandle,
    window: WebviewWindow,
) -> Result<Vec<String>, CommandError> {
    let picked = app
        .dialog()
        .file()
        .set_parent(&window)
        .add_filter("Croft sprouts and fields", &["sprout", "croft-field"])
        .blocking_pick_files()
        .unwrap_or_default();
    Ok(picked
        .into_iter()
        .filter_map(|p| p.into_path().ok())
        .map(|p| p.display().to_string())
        .collect())
}

/// "Dev folder…": the OS's folder picker for a sprout being written (dev mode). Empty when
/// cancelled.
#[tauri::command]
#[specta::specta]
pub async fn install_pick_folder(
    app: AppHandle,
    window: WebviewWindow,
) -> Result<Vec<String>, CommandError> {
    let picked = app
        .dialog()
        .file()
        .set_parent(&window)
        .blocking_pick_folder()
        .and_then(|p| p.into_path().ok());
    Ok(picked
        .into_iter()
        .map(|p| p.display().to_string())
        .collect())
}

/// The sprouts on in a field.
#[tauri::command]
#[specta::specta]
pub fn sprouts_in_field(
    state: State<'_, InstallState>,
    field: String,
) -> Result<Vec<InstalledDto>, CommandError> {
    let sprouts = Sprouts::new(state.0.clone());
    let on = sprouts.enabled_in(&field).map_err(InstallerError::from)?;
    let installed = sprouts.list().map_err(InstallerError::from)?;
    Ok(installed
        .into_iter()
        .filter_map(|s| {
            let parts = on.iter().find(|o| o.id == s.id)?.parts.clone();
            Some(InstalledDto {
                id: s.id,
                name: s.name,
                version: s.version,
                dev: s.dev,
                parts,
            })
        })
        .collect())
}

/// Reads a `.croft-field` file for review; nothing is fetched or written.
#[tauri::command]
#[specta::specta]
pub fn field_file_read(path: String) -> Result<FieldFileDto, CommandError> {
    let fail = |code: &str, message: String| CommandError {
        code: code.to_string(),
        message,
    };
    let text = std::fs::read_to_string(&path)
        .map_err(|e| fail("croft-installer-inspect-io", e.to_string()))?;
    let file = field_file::parse(&text)
        .map_err(|e| fail("croft-fieldFile-parse-invalid", e.to_string()))?;
    Ok(FieldFileDto {
        spec: file.spec.into(),
        sprouts: file
            .sprouts
            .into_iter()
            .map(|s| FieldSproutRefDto {
                id: s.id,
                download: s.download,
                public_key: s.public_key,
                parts: s.parts,
            })
            .collect(),
    })
}
