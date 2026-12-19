// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The installed sprouts: install, versions side by side, enable per field, parts, dev mode and
//! uninstall (FR-21 to FR-23, US-2).
//!
//! | What | Where |
//! |---|---|
//! | an installed version | `sprouts/<id>/<version>/` (by [`package`](crate::package)) |
//! | which version is current and which is previous | `sprouts/<id>/versions.toml` |
//! | on or off in a field, and the parts chosen | `fields/<field>/sprouts.toml` |
//! | a dev-mode folder | `dev-sprouts.toml` (the folder itself is never copied or deleted) |
//!
//! Only the current and the previous version are kept (Performance › Housekeeping). A newer
//! version is an update; an older one needs the user's yes. Uninstalling removes the sprout's
//! files, its settings, its private data and its secrets in every field, and **leaves data it
//! wrote into projects** (that belongs to the project).

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use croft_protocol::manifest;
use semver::Version;
use serde_json::Value;
use toml_edit::{Array, DocumentMut, Item, Table, value};

use crate::atomic;
use crate::package::{Confirmed, Package, PackageError, PartInfo, TrustStore, parts_of};
use crate::paths::{Paths, PathsError, check_id};
use crate::projects::StateStore;

/// Where a sprout's secrets live (the OS keychain, L2). Uninstall asks it to forget them.
pub trait SecretStore {
    /// Removes every secret of `sprout` in `field`.
    fn forget(&self, field: &str, sprout: &str) -> io::Result<()>;
}

/// No keychain yet: nothing to forget.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoSecrets;

impl SecretStore for NoSecrets {
    fn forget(&self, _field: &str, _sprout: &str) -> io::Result<()> {
        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SproutsError {
    #[error(transparent)]
    Package(#[from] PackageError),
    #[error(transparent)]
    Paths(#[from] PathsError),
    #[error("{id} is not installed")]
    NotInstalled { id: String },
    #[error(
        "{id} {offered} is older than the installed {installed}; installing it needs the user's yes"
    )]
    DowngradeNotConfirmed {
        id: String,
        installed: String,
        offered: String,
    },
    #[error("`{part}` is not a part of {id}")]
    UnknownPart { id: String, part: String },
    #[error("part `{part}` of {id} doesn't work on {os}")]
    PartNotForThisOs {
        id: String,
        part: String,
        os: String,
    },
    #[error("{id} is not on in field `{field}`")]
    NotEnabled { id: String, field: String },
    #[error("the dev folder {0} isn't a valid sprout: {1}")]
    BadDevFolder(PathBuf, String),
    #[error("{0} isn't valid TOML: {1}")]
    BadFile(PathBuf, String),
    #[error("couldn't read or write {path}: {source}")]
    Io { path: PathBuf, source: io::Error },
}

impl SproutsError {
    /// The stable code, `croft-sprouts-<function>-<type>`; package errors keep theirs.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Package(error) => error.code(),
            Self::Paths(_) => "croft-sprouts-paths-badId",
            Self::NotInstalled { .. } => "croft-sprouts-lookup-notInstalled",
            Self::DowngradeNotConfirmed { .. } => "croft-sprouts-install-downgradeNotConfirmed",
            Self::UnknownPart { .. } => "croft-sprouts-parts-unknownPart",
            Self::PartNotForThisOs { .. } => "croft-sprouts-parts-notForThisOs",
            Self::NotEnabled { .. } => "croft-sprouts-parts-notEnabled",
            Self::BadDevFolder(..) => "croft-sprouts-dev-badFolder",
            Self::BadFile(..) => "croft-sprouts-state-badFile",
            Self::Io { .. } => "croft-sprouts-state-io",
        }
    }
}

fn io_at(path: &Path) -> impl FnOnce(io::Error) -> SproutsError + '_ {
    move |source| SproutsError::Io {
        path: path.to_owned(),
        source,
    }
}

/// What an install did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallKind {
    /// The first version of this sprout.
    New,
    /// A newer version; the old one stays as the previous one.
    Update { from: String },
    /// An older version, which the user confirmed.
    Downgrade { from: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub dir: PathBuf,
    pub kind: InstallKind,
    /// Versions deleted to keep only the current and the previous one.
    pub pruned: Vec<String>,
}

/// One installed sprout, as the Sprouts page lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct InstalledSprout {
    pub id: String,
    pub name: String,
    pub version: String,
    pub previous: Option<String>,
    /// The folder the sprout runs from: the version folder, or the dev folder.
    pub dir: PathBuf,
    /// A sprout loaded from a folder, marked "Dev". Never exported, never deleted.
    pub dev: bool,
    pub parts: Vec<PartInfo>,
}

/// What a field has chosen for one sprout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSprout {
    pub id: String,
    pub parts: Vec<String>,
}

/// Names of the current operating system as the manifest's `os` key spells them.
pub fn current_os() -> &'static str {
    match std::env::consts::OS {
        "macos" => "macos",
        "windows" => "windows",
        _ => "linux",
    }
}

/// The installed sprouts of this machine.
#[derive(Debug, Clone)]
pub struct Sprouts {
    paths: Paths,
    os: String,
}

impl Sprouts {
    pub fn new(paths: Paths) -> Self {
        Self {
            paths,
            os: current_os().to_owned(),
        }
    }

    /// Pretends to be another OS, to test the `os` filter on any machine.
    pub fn for_os(mut self, os: &str) -> Self {
        self.os = os.to_owned();
        self
    }

    // ---- Installed versions ------------------------------------------------------------------

    /// Installs a verified package (see [`Package::unpack`] for what needs the user's yes), then
    /// records it as the current version and prunes all but the previous one.
    pub fn install(
        &self,
        package: &Package,
        target: &str,
        confirmed: Confirmed,
        allow_downgrade: bool,
        store: &mut TrustStore,
    ) -> Result<Installed, SproutsError> {
        let id = check_id(&package.id)?.to_owned();
        let offered = parse_version(&package.version);
        let state = self.read_versions(&id)?;
        let kind = match state.current.as_deref() {
            None => InstallKind::New,
            Some(current) => {
                let installed = parse_version(current);
                if offered < installed {
                    if !allow_downgrade {
                        return Err(SproutsError::DowngradeNotConfirmed {
                            id,
                            installed: current.to_owned(),
                            offered: package.version.clone(),
                        });
                    }
                    InstallKind::Downgrade {
                        from: current.to_owned(),
                    }
                } else {
                    InstallKind::Update {
                        from: current.to_owned(),
                    }
                }
            }
        };
        let dir = package.unpack(&self.paths.sprouts_dir(), target, confirmed, store)?;
        let previous = state.current.clone();
        self.write_versions(&id, &package.version, previous.as_deref())?;
        let pruned = self.prune(&id, &package.version, previous.as_deref())?;
        Ok(Installed { dir, kind, pruned })
    }

    /// Every installed sprout: the current version of each, and the dev folders.
    pub fn list(&self) -> Result<Vec<InstalledSprout>, SproutsError> {
        let root = self.paths.sprouts_dir();
        let mut out = Vec::new();
        if let Ok(entries) = fs::read_dir(&root) {
            for entry in entries.flatten() {
                let Some(id) = entry.file_name().to_str().map(str::to_owned) else {
                    continue;
                };
                if id.starts_with('.') || !entry.path().is_dir() {
                    continue;
                }
                if let Some(sprout) = self.installed_version(&id)? {
                    out.push(sprout);
                }
            }
        }
        for (id, folder) in self.dev_folders()? {
            // A dev folder replaces an installed sprout with the same id while it's registered.
            out.retain(|sprout| sprout.id != id);
            if let Ok(sprout) = read_sprout(&folder, true) {
                out.push(sprout);
            }
        }
        out.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then(a.id.cmp(&b.id))
        });
        Ok(out)
    }

    pub fn get(&self, id: &str) -> Result<InstalledSprout, SproutsError> {
        self.list()?
            .into_iter()
            .find(|sprout| sprout.id == id)
            .ok_or_else(|| SproutsError::NotInstalled { id: id.to_owned() })
    }

    fn installed_version(&self, id: &str) -> Result<Option<InstalledSprout>, SproutsError> {
        let state = self.read_versions(id)?;
        let Some(current) = state.current else {
            return Ok(None);
        };
        let dir = self.paths.sprout_dir(id, &current)?;
        let mut sprout = match read_sprout(&dir, false) {
            Ok(sprout) => sprout,
            Err(_) => return Ok(None),
        };
        sprout.previous = state.previous;
        Ok(Some(sprout))
    }

    fn versions_file(&self, id: &str) -> PathBuf {
        self.paths.sprouts_dir().join(id).join("versions.toml")
    }

    fn read_versions(&self, id: &str) -> Result<Versions, SproutsError> {
        let path = self.versions_file(check_id(id)?);
        let doc = read_doc(&path)?;
        let text = |key: &str| doc.get(key).and_then(Item::as_str).map(str::to_owned);
        Ok(Versions {
            current: text("current"),
            previous: text("previous"),
        })
    }

    fn write_versions(
        &self,
        id: &str,
        current: &str,
        previous: Option<&str>,
    ) -> Result<(), SproutsError> {
        let path = self.versions_file(id);
        let mut doc = DocumentMut::new();
        doc["current"] = value(current);
        if let Some(previous) = previous.filter(|previous| *previous != current) {
            doc["previous"] = value(previous);
        }
        write_doc(&path, &doc)
    }

    /// Deletes every version folder but the current and the previous one.
    fn prune(
        &self,
        id: &str,
        current: &str,
        previous: Option<&str>,
    ) -> Result<Vec<String>, SproutsError> {
        let root = self.paths.sprouts_dir().join(id);
        let mut pruned = Vec::new();
        for entry in fs::read_dir(&root).map_err(io_at(&root))?.flatten() {
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if name.starts_with('.')
                || !entry.path().is_dir()
                || name == current
                || Some(name.as_str()) == previous
            {
                continue;
            }
            fs::remove_dir_all(entry.path()).map_err(io_at(&entry.path()))?;
            pruned.push(name);
        }
        pruned.sort();
        Ok(pruned)
    }

    // ---- Per field ---------------------------------------------------------------------------

    fn field_file(&self, field: &str) -> Result<PathBuf, SproutsError> {
        Ok(self.paths.field_dir(field)?.join("sprouts.toml"))
    }

    /// The field's `sprouts.toml` as written, for what else lives there (the dock).
    pub(crate) fn field_doc(&self, field: &str) -> Result<DocumentMut, SproutsError> {
        read_doc(&self.field_file(field)?)
    }

    pub(crate) fn write_field_doc(
        &self,
        field: &str,
        doc: &DocumentMut,
    ) -> Result<(), SproutsError> {
        write_doc(&self.field_file(field)?, doc)
    }

    /// The parsed `sprout.toml` of an installed or dev-mode sprout.
    pub fn manifest(&self, sprout: &InstalledSprout) -> Result<Value, SproutsError> {
        let path = sprout.dir.join("sprout.toml");
        let text = fs::read_to_string(&path).map_err(io_at(&path))?;
        let (_, parsed) = manifest::validate_toml(&text);
        Ok(parsed.unwrap_or(Value::Null))
    }

    /// Turns a sprout on in a field with the parts it asks to be on by default (required parts,
    /// `default = true` parts, and what they need).
    pub fn enable(&self, field: &str, id: &str) -> Result<FieldSprout, SproutsError> {
        let sprout = self.get(id)?;
        let wanted: BTreeSet<String> = sprout
            .parts
            .iter()
            .filter(|part| part.default)
            .map(|part| part.id.clone())
            .collect();
        let parts = self.resolve_parts(&sprout, &wanted, false)?;
        self.write_field_sprout(field, id, &parts)?;
        Ok(FieldSprout {
            id: id.to_owned(),
            parts,
        })
    }

    /// Turns a sprout off in a field. Its settings and data stay until uninstall.
    pub fn disable(&self, field: &str, id: &str) -> Result<(), SproutsError> {
        let path = self.field_file(field)?;
        let mut doc = read_doc(&path)?;
        if let Some(table) = doc.get_mut("sprouts").and_then(Item::as_table_mut)
            && table.remove(id).is_some()
        {
            write_doc(&path, &doc)?;
        }
        Ok(())
    }

    /// The sprouts on in a field, with their chosen parts.
    pub fn enabled_in(&self, field: &str) -> Result<Vec<FieldSprout>, SproutsError> {
        let doc = read_doc(&self.field_file(field)?)?;
        let Some(table) = doc.get("sprouts").and_then(Item::as_table) else {
            return Ok(Vec::new());
        };
        Ok(table
            .iter()
            .map(|(id, item)| FieldSprout {
                id: id.to_owned(),
                parts: item
                    .get("parts")
                    .and_then(Item::as_array)
                    .map(|parts| {
                        parts
                            .iter()
                            .filter_map(|part| part.as_str().map(str::to_owned))
                            .collect()
                    })
                    .unwrap_or_default(),
            })
            .collect())
    }

    /// Sets the parts a field has on for a sprout. Required parts can't be turned off, and what a
    /// chosen part needs comes with it; parts that don't work on this OS are refused.
    pub fn set_parts(
        &self,
        field: &str,
        id: &str,
        wanted: &[String],
    ) -> Result<FieldSprout, SproutsError> {
        if !self
            .enabled_in(field)?
            .iter()
            .any(|enabled| enabled.id == id)
        {
            return Err(SproutsError::NotEnabled {
                id: id.to_owned(),
                field: field.to_owned(),
            });
        }
        let sprout = self.get(id)?;
        let parts = self.resolve_parts(&sprout, &wanted.iter().cloned().collect(), true)?;
        self.write_field_sprout(field, id, &parts)?;
        Ok(FieldSprout {
            id: id.to_owned(),
            parts,
        })
    }

    /// The permissions of the parts that are on, per part: unchecking a part removes its
    /// permissions from what the sprout may do (FR-21).
    pub fn permissions(&self, field: &str, id: &str) -> Result<Vec<(String, Value)>, SproutsError> {
        let (sprout, on) = self.on_parts(field, id)?;
        Ok(sprout
            .parts
            .iter()
            .filter(|part| on.contains(&part.id))
            .filter_map(|part| {
                part.permissions
                    .clone()
                    .map(|permissions| (part.id.clone(), permissions))
            })
            .collect())
    }

    /// The manifest's `contributes`, keeping only items of parts that are on: a part that is off
    /// contributes no views or commands (FR-23).
    pub fn contributions(&self, field: &str, id: &str) -> Result<Value, SproutsError> {
        let (sprout, on) = self.on_parts(field, id)?;
        let text =
            fs::read_to_string(sprout.dir.join("sprout.toml")).map_err(io_at(&sprout.dir))?;
        let (_, parsed) = manifest::validate_toml(&text);
        let mut out = serde_json::Map::new();
        if let Some(Value::Object(points)) = parsed
            .as_ref()
            .and_then(|manifest| manifest.get("contributes"))
        {
            for (point, items) in points {
                let kept: Vec<Value> = items
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|item| {
                        item.get("part")
                            .and_then(Value::as_str)
                            .is_some_and(|part| on.contains(part))
                    })
                    .cloned()
                    .collect();
                out.insert(point.clone(), Value::Array(kept));
            }
        }
        Ok(Value::Object(out))
    }

    fn on_parts(
        &self,
        field: &str,
        id: &str,
    ) -> Result<(InstalledSprout, BTreeSet<String>), SproutsError> {
        let enabled = self
            .enabled_in(field)?
            .into_iter()
            .find(|enabled| enabled.id == id)
            .ok_or_else(|| SproutsError::NotEnabled {
                id: id.to_owned(),
                field: field.to_owned(),
            })?;
        Ok((self.get(id)?, enabled.parts.into_iter().collect()))
    }

    /// The parts that end up on: required, wanted, and what they need, in the manifest's order.
    fn resolve_parts(
        &self,
        sprout: &InstalledSprout,
        wanted: &BTreeSet<String>,
        from_user: bool,
    ) -> Result<Vec<String>, SproutsError> {
        if sprout.parts.is_empty() {
            // No `[[parts]]`: one implicit part.
            return Ok(vec![manifest::IMPLICIT_PART.to_owned()]);
        }
        let find = |part: &str| sprout.parts.iter().find(|candidate| candidate.id == part);
        let works_here = |part: &PartInfo| part.os.is_empty() || part.os.contains(&self.os);
        let mut on: BTreeSet<String> = BTreeSet::new();
        for part in &sprout.parts {
            if part.required {
                on.insert(part.id.clone());
            }
        }
        for part in wanted {
            let info = find(part).ok_or_else(|| SproutsError::UnknownPart {
                id: sprout.id.clone(),
                part: part.clone(),
            })?;
            // A default that can't run here is skipped; one the user asked for is an error.
            if works_here(info) {
                on.insert(part.clone());
            } else if from_user {
                return Err(SproutsError::PartNotForThisOs {
                    id: sprout.id.clone(),
                    part: part.clone(),
                    os: self.os.clone(),
                });
            }
        }
        // What a part needs comes with it, to a fixed point.
        let mut queue: Vec<String> = on.iter().cloned().collect();
        while let Some(part) = queue.pop() {
            for needed in find(&part)
                .map(|info| info.needs.clone())
                .unwrap_or_default()
            {
                let info = find(&needed).ok_or_else(|| SproutsError::UnknownPart {
                    id: sprout.id.clone(),
                    part: needed.clone(),
                })?;
                if !works_here(info) {
                    return Err(SproutsError::PartNotForThisOs {
                        id: sprout.id.clone(),
                        part: needed,
                        os: self.os.clone(),
                    });
                }
                if on.insert(needed.clone()) {
                    queue.push(needed);
                }
            }
        }
        for part in &on {
            if let Some(info) = find(part)
                && !works_here(info)
            {
                return Err(SproutsError::PartNotForThisOs {
                    id: sprout.id.clone(),
                    part: part.clone(),
                    os: self.os.clone(),
                });
            }
        }
        Ok(sprout
            .parts
            .iter()
            .filter(|part| on.contains(&part.id))
            .map(|part| part.id.clone())
            .collect())
    }

    fn write_field_sprout(
        &self,
        field: &str,
        id: &str,
        parts: &[String],
    ) -> Result<(), SproutsError> {
        let path = self.field_file(field)?;
        let mut doc = read_doc(&path)?;
        let sprouts = doc
            .entry("sprouts")
            .or_insert_with(|| Item::Table(Table::new()));
        let table = sprouts.as_table_mut().ok_or_else(|| {
            SproutsError::BadFile(path.clone(), "`sprouts` isn't a table".to_owned())
        })?;
        let mut array = Array::new();
        for part in parts {
            array.push(part.as_str());
        }
        let mut entry = Table::new();
        entry["parts"] = value(array);
        table.insert(id, Item::Table(entry));
        write_doc(&path, &doc)
    }

    // ---- Dev mode ----------------------------------------------------------------------------

    fn dev_file(&self) -> PathBuf {
        self.paths.data().join("dev-sprouts.toml")
    }

    /// The dev folders being loaded, by sprout id.
    ///
    /// # Errors
    ///
    /// When `dev-sprouts.toml` can't be read.
    pub fn dev_folders(&self) -> Result<Vec<(String, PathBuf)>, SproutsError> {
        let doc = read_doc(&self.dev_file())?;
        Ok(doc
            .get("dev")
            .and_then(Item::as_table)
            .map(|table| {
                table
                    .iter()
                    .filter_map(|(id, item)| {
                        Some((id.to_owned(), PathBuf::from(item.get("path")?.as_str()?)))
                    })
                    .collect()
            })
            .unwrap_or_default())
    }

    /// What a dev folder holds, checked as a dev install checks it, without registering it.
    ///
    /// # Errors
    ///
    /// A folder that can't be read or whose manifest isn't valid.
    pub fn read_dev(&self, folder: &Path) -> Result<InstalledSprout, SproutsError> {
        let folder = fs::canonicalize(folder).map_err(io_at(folder))?;
        let sprout = read_sprout(&folder, true)?;
        check_id(&sprout.id)?;
        Ok(sprout)
    }

    /// Loads a sprout from a folder with `sprout.toml`: it must pass the same checks as an
    /// install, and it's marked "Dev". Nothing is copied.
    pub fn add_dev(&self, folder: &Path) -> Result<InstalledSprout, SproutsError> {
        let folder = fs::canonicalize(folder).map_err(io_at(folder))?;
        let sprout = read_sprout(&folder, true)?;
        check_id(&sprout.id)?;
        let path = self.dev_file();
        let mut doc = read_doc(&path)?;
        let table = doc
            .entry("dev")
            .or_insert_with(|| Item::Table(Table::new()));
        let table = table
            .as_table_mut()
            .ok_or_else(|| SproutsError::BadFile(path.clone(), "`dev` isn't a table".to_owned()))?;
        let mut entry = Table::new();
        entry["path"] = value(folder.display().to_string());
        table.insert(&sprout.id, Item::Table(entry));
        write_doc(&path, &doc)?;
        Ok(sprout)
    }

    /// Stops loading a dev folder. The folder is left alone.
    pub fn remove_dev(&self, id: &str) -> Result<(), SproutsError> {
        let path = self.dev_file();
        let mut doc = read_doc(&path)?;
        if let Some(table) = doc.get_mut("dev").and_then(Item::as_table_mut)
            && table.remove(id).is_some()
        {
            write_doc(&path, &doc)?;
        }
        Ok(())
    }

    /// A fingerprint of a dev folder's files (names, sizes and modified times). The host asks again
    /// now and then; when it differs, the sprout reloads (FR-22).
    pub fn dev_fingerprint(&self, id: &str) -> Result<u64, SproutsError> {
        let folder = self
            .dev_folders()?
            .into_iter()
            .find(|(dev_id, _)| dev_id == id)
            .map(|(_, folder)| folder)
            .ok_or_else(|| SproutsError::NotInstalled { id: id.to_owned() })?;
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        fingerprint(&folder, &mut hash);
        Ok(hash)
    }

    /// The sprouts a `.croft-field` export may name: never a dev sprout (FR-22).
    pub fn exportable(&self, field: &str) -> Result<Vec<FieldSprout>, SproutsError> {
        let dev: BTreeSet<String> = self.dev_folders()?.into_iter().map(|(id, _)| id).collect();
        Ok(self
            .enabled_in(field)?
            .into_iter()
            .filter(|sprout| !dev.contains(&sprout.id))
            .collect())
    }

    /// Deletes the version kept for rollback; the current one stays.
    ///
    /// # Errors
    ///
    /// A sprout that isn't installed, or files that can't be removed.
    pub fn remove_previous(&self, id: &str) -> Result<(), SproutsError> {
        let sprout = self.get(id)?;
        let Some(previous) = sprout.previous.filter(|_| !sprout.dev) else {
            return Ok(());
        };
        let dir = self.paths.sprout_dir(id, &previous)?;
        if dir.exists() {
            fs::remove_dir_all(&dir).map_err(io_at(&dir))?;
        }
        self.write_versions(id, &sprout.version, None)
    }

    // ---- Uninstall ---------------------------------------------------------------------------

    /// Removes a sprout: its files, and in every field its on/off state, settings, private data
    /// and secrets. Data it wrote into projects stays. A dev sprout is only unregistered.
    pub fn uninstall(
        &self,
        id: &str,
        secrets: &dyn SecretStore,
    ) -> Result<Vec<String>, SproutsError> {
        check_id(id)?;
        let dev = self.dev_folders()?.iter().any(|(dev_id, _)| dev_id == id);
        let installed = self.paths.sprouts_dir().join(id).exists();
        if !dev && !installed {
            return Err(SproutsError::NotInstalled { id: id.to_owned() });
        }
        if dev {
            self.remove_dev(id)?;
        }
        if installed {
            let dir = self.paths.sprouts_dir().join(id);
            fs::remove_dir_all(&dir).map_err(io_at(&dir))?;
        }
        let mut cleaned = Vec::new();
        for field in self.field_ids() {
            self.disable(&field, id)?;
            let settings = self.paths.field_dir(&field)?.join("sprouts").join(id);
            if settings.exists() {
                fs::remove_dir_all(&settings).map_err(io_at(&settings))?;
            }
            for data in [
                self.paths.storage_dir(&field, id)?,
                self.paths.sprout_cache_dir(&field, id)?,
            ] {
                if data.exists() {
                    fs::remove_dir_all(&data).map_err(io_at(&data))?;
                }
            }
            StateStore::new(self.paths.clone())
                .forget_sprout(&field, id)
                .map_err(|error| {
                    io_at(&self.paths.fields_dir().join(&field))(io::Error::other(
                        error.to_string(),
                    ))
                })?;
            secrets
                .forget(&field, id)
                .map_err(io_at(&self.paths.field_dir(&field)?))?;
            cleaned.push(field);
        }
        cleaned.sort();
        // What it asked the image cache for, in every project.
        crate::images::clear_sprout(&self.paths, id);
        Ok(cleaned)
    }

    fn field_ids(&self) -> Vec<String> {
        fs::read_dir(self.paths.fields_dir())
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| entry.path().is_dir())
            .filter_map(|entry| entry.file_name().to_str().map(str::to_owned))
            .filter(|name| !name.starts_with('.'))
            .collect()
    }
}

#[derive(Debug, Default)]
struct Versions {
    current: Option<String>,
    previous: Option<String>,
}

/// SemVer, with anything unparsable sorting as 0.0.0 (the package check already required SemVer).
fn parse_version(text: &str) -> Version {
    Version::parse(text).unwrap_or_else(|_| Version::new(0, 0, 0))
}

fn read_doc(path: &Path) -> Result<DocumentMut, SproutsError> {
    match fs::read_to_string(path) {
        Ok(text) => text
            .parse::<DocumentMut>()
            .map_err(|error| SproutsError::BadFile(path.to_owned(), error.to_string())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(DocumentMut::new()),
        Err(error) => Err(io_at(path)(error)),
    }
}

fn write_doc(path: &Path, doc: &DocumentMut) -> Result<(), SproutsError> {
    atomic::write(path, doc.to_string().as_bytes()).map_err(io_at(path))
}

/// Reads a sprout folder: validates `sprout.toml` as an install would.
fn read_sprout(dir: &Path, dev: bool) -> Result<InstalledSprout, SproutsError> {
    let path = dir.join("sprout.toml");
    let text = fs::read_to_string(&path).map_err(io_at(&path))?;
    let (report, parsed) = manifest::validate_toml(&text);
    let bad = |why: String| SproutsError::BadDevFolder(dir.to_owned(), why);
    let parsed = match parsed {
        Some(parsed) if report.is_valid() => parsed,
        _ => {
            return Err(bad(report
                .errors()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ")));
        }
    };
    let text = |key: &str| {
        parsed
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    Ok(InstalledSprout {
        id: text("id"),
        name: text("name"),
        version: text("version"),
        previous: None,
        dir: dir.to_owned(),
        dev,
        parts: parts_of(&parsed),
    })
}

/// FNV-1a over `relative path, size, mtime` of every file, so an edit changes it.
fn fingerprint(dir: &Path, hash: &mut u64) {
    let mut entries: Vec<_> = fs::read_dir(dir).into_iter().flatten().flatten().collect();
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') || name == "node_modules" || name == "target" {
            continue;
        }
        let path = entry.path();
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_dir() {
            fingerprint(&path, hash);
        } else {
            let modified = meta
                .modified()
                .ok()
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |elapsed| elapsed.as_nanos());
            for byte in name
                .to_string_lossy()
                .bytes()
                .chain(meta.len().to_le_bytes())
                .chain(modified.to_le_bytes())
            {
                *hash ^= u64::from(byte);
                *hash = hash.wrapping_mul(0x0100_0000_01b3);
            }
        }
    }
}
