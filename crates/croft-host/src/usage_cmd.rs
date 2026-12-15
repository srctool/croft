// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The typed commands behind Settings › Storage and Memory (FR-11). The logic is
//! `croft_core::usage`; this file converts types and keeps the budget in `settings.toml`.

use std::sync::{Mutex, MutexGuard};

use croft_core::paths::Paths;
use croft_core::settings::{Scope, SettingValue, Settings};
use croft_core::sprouts::Sprouts;
use croft_core::usage::{self, UsageError, clamp_budget_mb, default_budget_mb};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

use crate::fields_cmd::CommandError;

const BUDGET_KEY: &str = "memory.live_budget_mb";

pub struct UsageState {
    paths: Paths,
    settings: Mutex<Settings>,
}

impl UsageState {
    pub fn new(paths: Paths) -> Self {
        Self {
            settings: Mutex::new(Settings::new(paths.clone())),
            paths,
        }
    }

    fn settings(&self) -> Result<MutexGuard<'_, Settings>, CommandError> {
        self.settings.lock().map_err(|_| CommandError::state())
    }
}

impl From<UsageError> for CommandError {
    fn from(e: UsageError) -> Self {
        Self {
            code: e.code().to_string(),
            message: e.to_string(),
        }
    }
}

fn settings_error(e: impl std::fmt::Display) -> CommandError {
    CommandError {
        code: "croft-host-usage-settings".into(),
        message: e.to_string(),
    }
}

/// Sizes are `f64` for JavaScript: exact up to 2^53 bytes.
#[allow(clippy::cast_precision_loss)]
fn number(bytes: u64) -> f64 {
    bytes as f64
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SproutUsageDto {
    pub id: String,
    pub name: String,
    pub version: String,
    pub files: f64,
    pub previous_version: Option<String>,
    pub previous: f64,
    pub data: f64,
    pub cache: f64,
    pub dev: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct FieldUsageDto {
    pub id: String,
    pub bytes: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct StorageDto {
    pub sprouts: Vec<SproutUsageDto>,
    pub fields: Vec<FieldUsageDto>,
    pub tool_cache: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct MemoryDto {
    pub total_mb: u32,
    pub croft_mb: u32,
    pub children_mb: u32,
    pub includes_webview: bool,
    pub budget_mb: u32,
}

fn small(mb: u64) -> u32 {
    u32::try_from(mb).unwrap_or(u32::MAX)
}

/// The live memory budget in force: the user's, or the default for this machine.
pub fn budget_mb(state: &UsageState) -> Result<u64, CommandError> {
    budget_in(state, usage::memory().total_mb)
}

fn budget_in(state: &UsageState, total_mb: u64) -> Result<u64, CommandError> {
    let set = state
        .settings()?
        .get(&Scope::Croft, BUDGET_KEY)
        .map_err(settings_error)?;
    Ok(match set {
        Some(SettingValue::Integer(mb)) if mb > 0 => clamp_budget_mb(mb.unsigned_abs(), total_mb),
        _ => default_budget_mb(total_mb),
    })
}

/// Async: walking the folders takes a moment.
#[tauri::command]
#[specta::specta]
pub async fn storage_report(state: State<'_, UsageState>) -> Result<StorageDto, CommandError> {
    let report = usage::storage_report(&state.paths)?;
    Ok(StorageDto {
        tool_cache: number(report.tool_cache),
        sprouts: report
            .sprouts
            .into_iter()
            .map(|s| SproutUsageDto {
                files: number(s.files),
                previous: s.previous.as_ref().map_or(0.0, |(_, b)| number(*b)),
                previous_version: s.previous.map(|(v, _)| v),
                data: number(s.data),
                cache: number(s.cache),
                dev: s.dev,
                id: s.id,
                name: s.name,
                version: s.version,
            })
            .collect(),
        fields: report
            .fields
            .into_iter()
            .map(|f| FieldUsageDto {
                id: f.id,
                bytes: number(f.bytes),
            })
            .collect(),
    })
}

#[tauri::command]
#[specta::specta]
pub async fn storage_clear_cache(
    state: State<'_, UsageState>,
    sprout: String,
) -> Result<(), CommandError> {
    Ok(usage::clear_sprout_cache(&state.paths, &sprout)?)
}

#[tauri::command]
#[specta::specta]
pub async fn storage_clear_tools(state: State<'_, UsageState>) -> Result<(), CommandError> {
    Ok(usage::clear_tool_cache(&state.paths)?)
}

#[tauri::command]
#[specta::specta]
pub async fn storage_remove_previous(
    state: State<'_, UsageState>,
    sprout: String,
) -> Result<(), CommandError> {
    Sprouts::new(state.paths.clone())
        .remove_previous(&sprout)
        .map_err(UsageError::from)?;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn memory_report(state: State<'_, UsageState>) -> Result<MemoryDto, CommandError> {
    let memory = usage::memory();
    let budget = budget_in(&state, memory.total_mb)?;
    Ok(MemoryDto {
        total_mb: small(memory.total_mb),
        croft_mb: small(memory.croft_mb),
        children_mb: small(memory.children_mb),
        includes_webview: memory.includes_webview,
        budget_mb: small(budget),
    })
}

#[tauri::command]
#[specta::specta]
pub async fn memory_set_budget(state: State<'_, UsageState>, mb: u32) -> Result<(), CommandError> {
    let budget = clamp_budget_mb(u64::from(mb), usage::memory().total_mb);
    let value = SettingValue::Integer(i64::try_from(budget).unwrap_or(i64::MAX));
    state
        .settings()?
        .set(&Scope::Croft, BUDGET_KEY, value)
        .map_err(settings_error)
}
