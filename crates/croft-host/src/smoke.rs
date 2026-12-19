// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The real-app view check (L2-14b): `CROFT_SMOKE=1 CROFT_SMOKE_SPROUT=<sprout folder> croft`
//! starts the app on a seeded data folder, with that sprout enabled in a new field, a project
//! open and the sprout focused, so its view loads in a real webview. The run succeeds the moment
//! the view's first call reaches the host through the broker, and fails after the smoke timeout.
//! It is a test aid: nothing here runs unless the variable is set.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use croft_core::fields::{FieldSpec, Fields};
use croft_core::paths::Paths;
use croft_core::projects::{ProjectState, Projects, StateStore};
use croft_core::settings::{Scope, SettingValue, Settings};
use croft_core::sprouts::Sprouts;

/// The id of the sprout whose first call ends the run.
static WATCHED: OnceLock<String> = OnceLock::new();

/// The sprout folder named by `CROFT_SMOKE_SPROUT`, when this is a view check.
#[must_use]
pub fn requested() -> Option<PathBuf> {
    std::env::var_os("CROFT_SMOKE_SPROUT").map(PathBuf::from)
}

/// Whether the run goes on after the view's first call (`CROFT_SMOKE_HOLD`), so a harness can
/// measure the app with the view live.
#[must_use]
pub fn hold() -> bool {
    std::env::var_os("CROFT_SMOKE_HOLD").is_some()
}

static DONE: AtomicBool = AtomicBool::new(false);

/// Whether a call from `sprout` is the first one the view check waits for (the view makes several
/// at once, and the run should end, and say so, only once).
#[must_use]
pub fn is_watched(sprout: &str) -> bool {
    WATCHED.get().is_some_and(|id| id == sprout) && !DONE.swap(true, Ordering::SeqCst)
}

/// Seeds a field with the sprout, one open project and the focus, as the user would have left it.
///
/// # Errors
///
/// When the sprout or any of the files can't be read or written.
pub fn seed(paths: &Paths, sprout_folder: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let field = Fields::new(paths.clone()).create(FieldSpec::blank())?.id;
    let sprouts = Sprouts::new(paths.clone());
    let sprout = sprouts.add_dev(sprout_folder)?.id;
    sprouts.enable(&field, &sprout)?;

    // A project with the notes folder the Notes sample lists.
    let project = paths.data().join("smoke-project");
    fs::create_dir_all(project.join("notes"))?;
    fs::write(project.join("notes").join("a.md"), "# a\n")?;
    let id = Projects::new(paths.clone()).open("main", &field, &project)?;
    StateStore::new(paths.clone()).save(
        &field,
        &id,
        &ProjectState {
            focused_sprout: Some(sprout.clone()),
            ..ProjectState::default()
        },
    )?;
    Settings::new(paths.clone()).set(
        &Scope::Croft,
        "windows.main_field",
        SettingValue::String(field),
    )?;
    let _ = WATCHED.set(sprout);
    Ok(())
}
