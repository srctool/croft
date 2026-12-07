// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! What Croft uses: disk for the Storage page and memory for the Memory page (H20, H21;
//! Performance › Housekeeping, Memory page). Project data is never counted or touched.

use std::fs;
use std::io;
use std::path::Path;

use sysinfo::{ProcessesToUpdate, System};
use thiserror::Error;

use crate::paths::{Paths, PathsError, check_id};
use crate::sprouts::{Sprouts, SproutsError};

/// The default live memory budget's ceiling (Performance › Live by memory).
pub const BUDGET_CEILING_MB: u64 = 600;
/// The default budget's share of the machine's memory, in percent.
pub const BUDGET_SHARE: u64 = 15;
/// A budget below this couldn't keep even the focused sprout and one more.
pub const BUDGET_FLOOR_MB: u64 = 100;

#[derive(Debug, Error)]
pub enum UsageError {
    #[error(transparent)]
    Paths(#[from] PathsError),
    #[error(transparent)]
    Sprouts(#[from] SproutsError),
    #[error("couldn't read or remove files: {0}")]
    Io(#[from] io::Error),
}

impl UsageError {
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Paths(_) => "croft-usage-paths-badId",
            Self::Sprouts(e) => e.code(),
            Self::Io(_) => "croft-usage-store-io",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SproutUsage {
    pub id: String,
    pub name: String,
    pub version: String,
    /// The installed files of the current version.
    pub files: u64,
    /// The version kept for rollback, and its size.
    pub previous: Option<(String, u64)>,
    /// Its private data, over every field.
    pub data: u64,
    /// Its cache, over every field.
    pub cache: u64,
    /// Loaded from a folder: its files are the author's, so they aren't counted.
    pub dev: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldUsage {
    pub id: String,
    /// Its settings, its sprouts' data and caches, and saved project state.
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageReport {
    pub sprouts: Vec<SproutUsage>,
    pub fields: Vec<FieldUsage>,
    pub tool_cache: u64,
}

/// The size of everything under `path`, without following links. Missing means zero.
#[must_use]
pub fn dir_size(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    if meta.is_file() {
        return meta.len();
    }
    if !meta.is_dir() {
        return 0;
    }
    fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| dir_size(&entry.path()))
        .sum()
}

fn subfolders(path: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| check_id(name).is_ok())
        .collect();
    names.sort();
    names
}

/// What is on disk now.
///
/// # Errors
///
/// When the installed sprouts can't be read.
pub fn storage_report(paths: &Paths) -> Result<StorageReport, UsageError> {
    let fields = subfolders(&paths.fields_dir());
    let mut sprouts = Vec::new();
    for sprout in Sprouts::new(paths.clone()).list()? {
        let per_field = |dir: &dyn Fn(&str) -> Result<std::path::PathBuf, PathsError>| {
            fields
                .iter()
                .filter_map(|field| dir(field).ok())
                .map(|d| dir_size(&d))
                .sum()
        };
        let previous = match &sprout.previous {
            Some(version) if !sprout.dev => Some((
                version.clone(),
                dir_size(&paths.sprout_dir(&sprout.id, version)?),
            )),
            _ => None,
        };
        sprouts.push(SproutUsage {
            files: if sprout.dev { 0 } else { dir_size(&sprout.dir) },
            previous,
            data: per_field(&|field| paths.storage_dir(field, &sprout.id)),
            cache: per_field(&|field| paths.sprout_cache_dir(field, &sprout.id)),
            dev: sprout.dev,
            id: sprout.id,
            name: sprout.name,
            version: sprout.version,
        });
    }
    let fields = fields
        .into_iter()
        .map(|id| {
            let bytes = dir_size(&paths.field_dir(&id)?)
                + dir_size(&paths.field_data_dir(&id)?)
                + dir_size(&paths.state_dir(&id)?)
                + dir_size(&paths.field_cache_dir(&id)?);
            Ok(FieldUsage { id, bytes })
        })
        .collect::<Result<_, PathsError>>()?;
    Ok(StorageReport {
        sprouts,
        fields,
        tool_cache: dir_size(&paths.tool_cache()),
    })
}

fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_dir_all(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Empties a sprout's cache in every field.
///
/// # Errors
///
/// A bad id, or a folder that can't be removed.
pub fn clear_sprout_cache(paths: &Paths, sprout: &str) -> Result<(), UsageError> {
    check_id(sprout)?;
    for field in subfolders(&paths.fields_dir()) {
        remove(&paths.sprout_cache_dir(&field, sprout)?)?;
    }
    Ok(())
}

/// Empties Croft's tool cache; tools are downloaded again when a sprout needs them.
///
/// # Errors
///
/// When it can't be removed.
pub fn clear_tool_cache(paths: &Paths) -> Result<(), UsageError> {
    Ok(remove(&paths.tool_cache())?)
}

/// The live memory budget when the user hasn't set one: the smaller of 600 MB or 15% of RAM.
#[must_use]
pub fn default_budget_mb(total_mb: u64) -> u64 {
    BUDGET_CEILING_MB.min(total_mb * BUDGET_SHARE / 100)
}

/// A budget the user may set: at least [`BUDGET_FLOOR_MB`], at most the machine's memory.
#[must_use]
pub fn clamp_budget_mb(wanted: u64, total_mb: u64) -> u64 {
    wanted.clamp(BUDGET_FLOOR_MB, total_mb.max(BUDGET_FLOOR_MB))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Memory {
    pub total_mb: u64,
    /// This process, in megabytes of resident memory.
    pub croft_mb: u64,
    /// Processes Croft started: sidecars, and the webview where the OS runs it as a child.
    pub children_mb: u64,
    /// False where the webview runs as system services that can't be told apart (macOS), so its
    /// memory is not in these numbers.
    pub includes_webview: bool,
}

/// Measures now. Resident memory counts shared pages, so it reads high (NFR-4's method is
/// settled with L1-18).
#[must_use]
pub fn memory() -> Memory {
    let includes_webview = !cfg!(target_os = "macos");
    let none = Memory {
        total_mb: 0,
        croft_mb: 0,
        children_mb: 0,
        includes_webview,
    };
    let Ok(mut system) = System::new() else {
        return none;
    };
    system.refresh_memory();
    system.refresh_processes(ProcessesToUpdate::All, true);
    let me = std::process::id();
    let mut family = std::collections::HashSet::from([me]);
    loop {
        let before = family.len();
        for (pid, process) in system.processes() {
            if process
                .parent()
                .is_some_and(|p| family.contains(&p.as_u32()))
            {
                family.insert(pid.as_u32());
            }
        }
        if family.len() == before {
            break;
        }
    }
    let mb = |bytes: u64| bytes / (1024 * 1024);
    let (mut croft, mut children) = (0, 0);
    for (pid, process) in system.processes() {
        // Linux lists threads as processes; count real processes once.
        if process.thread_kind().is_some() {
            continue;
        }
        if pid.as_u32() == me {
            croft = process.memory();
        } else if family.contains(&pid.as_u32()) {
            children += process.memory();
        }
    }
    Memory {
        total_mb: mb(system.total_memory()),
        croft_mb: mb(croft),
        children_mb: mb(children),
        includes_webview,
    }
}
