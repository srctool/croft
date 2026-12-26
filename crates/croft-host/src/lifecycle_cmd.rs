// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The typed commands behind focusing, freezing and restoring sprouts (FR-5, FR-27). The policy
//! is `croft_core::lifecycle` and the saved state is `croft_core::projects::StateStore`; this
//! file converts types. The shell owns the frames and reports what `saveState` did.

use std::sync::{Mutex, MutexGuard};

use croft_core::installer::InstallerError;
use croft_core::lifecycle::{
    Area, Instance, Kept, Lifecycle, LiveState, Surface, Was, Workbench, workbench,
};
use croft_core::paths::Paths;
use croft_core::projects::{ProjectsError, StateScope, StateStore};
use croft_core::sidecars::Sidecars;
use croft_core::sprouts::Sprouts;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Manager, State, Window};

use crate::fields_cmd::CommandError;
use crate::usage_cmd::{self, UsageState};

/// The saved state's name when no project is open.
const NO_PROJECT: &str = "_none";

pub struct LifecycleState {
    paths: Paths,
    lifecycle: Mutex<Lifecycle>,
    /// Told which sprouts have views loaded, so a sidecar isn't stopped for being idle while one
    /// does (FR-26).
    sidecars: Sidecars,
}

impl LifecycleState {
    pub fn new(paths: Paths, sidecars: Sidecars) -> Self {
        Self {
            paths,
            lifecycle: Mutex::new(Lifecycle::new()),
            sidecars,
        }
    }

    /// Passes on whether any window still has a view of `sprout` loaded.
    fn sync_sidecars(&self, sprout: &str) {
        let live = self
            .lifecycle
            .lock()
            .is_ok_and(|lifecycle| lifecycle.has_live(sprout));
        self.sidecars.set_views_live(sprout, live);
    }

    fn lifecycle(&self) -> Result<MutexGuard<'_, Lifecycle>, CommandError> {
        self.lifecycle.lock().map_err(|_| CommandError::state())
    }

    fn workbench(&self, field: &str, sprout: &str) -> Result<Workbench, CommandError> {
        workbench(&Sprouts::new(self.paths.clone()), field, sprout)
            .map_err(|e| InstallerError::from(e).into())
    }

    fn store(&self) -> StateStore {
        StateStore::new(self.paths.clone())
    }
}

pub fn window_closed(app: &AppHandle, label: &str) {
    if let Some(state) = app.try_state::<LifecycleState>()
        && let Ok(mut lifecycle) = state.lifecycle()
    {
        let sprouts = lifecycle.live_sprouts();
        lifecycle.close_window(label);
        drop(lifecycle);
        for sprout in sprouts {
            state.sync_sidecars(&sprout);
        }
    }
}

/// A sprout was removed: nothing of it counts as live in any window. Turning it off in one field
/// needs nothing here, since each window closes its own views.
pub fn forget(app: &AppHandle, sprout: &str) {
    if let Some(state) = app.try_state::<LifecycleState>()
        && let Ok(mut lifecycle) = state.lifecycle()
    {
        lifecycle.forget(sprout);
        drop(lifecycle);
        state.sync_sidecars(sprout);
    }
}

fn state_error(e: ProjectsError) -> CommandError {
    CommandError {
        code: e.code().to_string(),
        message: e.to_string(),
    }
}

/// One sprout's views in the calling window.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct InstanceDto {
    pub sprout: String,
    /// `null` for the workbench, or a companion's id (ADR-52).
    #[serde(default)]
    pub companion: Option<String>,
    /// `null` for state that follows the field, or when no project is open.
    pub project: Option<String>,
}

impl InstanceDto {
    fn surface(&self) -> Surface {
        match &self.companion {
            Some(id) => Surface::Companion(id.clone()),
            None => Surface::Workbench,
        }
    }

    fn in_window(&self, window: &Window) -> Instance {
        Instance {
            window: window.label().to_string(),
            sprout: self.sprout.clone(),
            project: self.project.clone(),
            surface: self.surface(),
        }
    }

    fn of(instance: Instance) -> Self {
        Self {
            sprout: instance.sprout,
            companion: match instance.surface {
                Surface::Workbench => None,
                Surface::Companion(id) => Some(id),
            },
            project: instance.project,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ViewDto {
    pub id: String,
    pub entry: String,
    /// `side`, `main` or `bottom`.
    pub area: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct LayoutDto {
    pub id: String,
    pub title: String,
    /// `area:view` entries, such as `side:folders`.
    pub views: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct OpeningDto {
    pub instance: InstanceDto,
    pub name: String,
    pub version: String,
    /// The views' frames may use picture-in-picture (the sprout asked, `ui.pictureInPicture`).
    pub picture_in_picture: bool,
    /// `[scope] state = "window"`: the sprout belongs to the window and stays across field
    /// switches (ADR-62).
    pub window_scoped: bool,
    pub views: Vec<ViewDto>,
    /// The layouts the manifest declares (ADR-68); none for a sprout with a fixed workbench.
    pub layouts: Vec<LayoutDto>,
    /// The layout to show first: the one chosen in this project, else the first declared.
    pub layout: Option<String>,
    /// `new`, `live` or `frozen`.
    pub was: String,
    /// What `saveState` returned last time, as JSON.
    pub state: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct RunningDto {
    pub instance: InstanceDto,
    /// `active`, `hidden` or `frozen`.
    pub state: String,
    pub mb: u32,
    /// Never frozen: no `saveState`, or `keepAlive`.
    pub always_live: bool,
}

/// What the store's "project" argument names: the window for a window-scoped sprout (ADR-62),
/// else the project, or a placeholder when there is none.
fn state_key<'a>(scope: StateScope, window: &'a str, project: Option<&'a str>) -> &'a str {
    match scope {
        StateScope::Window => window,
        _ => project.unwrap_or(NO_PROJECT),
    }
}

fn open(
    state: &LifecycleState,
    window: &Window,
    field: &str,
    project: Option<&str>,
    sprout: &str,
) -> Result<OpeningDto, CommandError> {
    let bench = state.workbench(field, sprout)?;
    let store = state.store();
    if let Some(project) = project {
        let mut saved = store.load(field, project).map_err(state_error)?;
        if saved.focused_sprout.as_deref() != Some(sprout) {
            saved.focused_sprout = Some(sprout.to_string());
            store.save(field, project, &saved).map_err(state_error)?;
        }
    }
    let instance = Instance {
        window: window.label().to_string(),
        sprout: sprout.to_string(),
        project: match bench.scope {
            StateScope::Project => project.map(str::to_string),
            StateScope::Field | StateScope::Window => None,
        },
        surface: Surface::Workbench,
    };
    let was = state
        .lifecycle()?
        .focus(instance.clone(), bench.expected_mb, bench.keep_alive);
    // Sent even for live views: the shell uses it only when it has to make them, which it also
    // does after a reload.
    let saved = store
        .sprout(
            field,
            state_key(bench.scope, window.label(), instance.project.as_deref()),
            sprout,
            bench.scope,
        )
        .map_err(state_error)?
        .map(|value| value.to_string());
    let chosen = project
        .and_then(|project| store.load(field, project).ok())
        .and_then(|saved| saved.layouts.get(sprout).cloned())
        .filter(|id| bench.layouts.iter().any(|l| l.id == *id))
        .or_else(|| bench.layouts.first().map(|l| l.id.clone()));
    let layouts = bench
        .layouts
        .iter()
        .map(|layout| LayoutDto {
            id: layout.id.clone(),
            title: layout.title.clone(),
            views: layout
                .views
                .iter()
                .map(|(area, view)| {
                    let area = match area {
                        Area::Side => "side",
                        Area::Main => "main",
                        Area::Bottom => "bottom",
                    };
                    format!("{area}:{view}")
                })
                .collect(),
        })
        .collect();
    Ok(OpeningDto {
        instance: InstanceDto::of(instance),
        name: bench.name,
        version: bench.version,
        picture_in_picture: bench.picture_in_picture,
        window_scoped: bench.scope == StateScope::Window,
        views: bench
            .views
            .into_iter()
            .map(|view| ViewDto {
                id: view.id,
                entry: view.entry,
                area: match view.area {
                    Area::Side => "side",
                    Area::Main => "main",
                    Area::Bottom => "bottom",
                }
                .into(),
            })
            .collect(),
        layouts,
        layout: chosen,
        was: match was {
            Was::New => "new",
            Was::Live => "live",
            Was::Frozen => "frozen",
        }
        .into(),
        state: saved,
    })
}

/// Focuses a sprout. The shell then asks what to freeze, before it makes the views.
#[tauri::command]
#[specta::specta]
pub fn lifecycle_focus(
    window: Window,
    state: State<'_, LifecycleState>,
    projects: State<'_, crate::projects_cmd::ProjectsState>,
    field: String,
    project: Option<String>,
    sprout: String,
) -> Result<OpeningDto, CommandError> {
    // The sprout wakes to references that are current, whether files moved while it was frozen
    // through Croft (already followed) or outside it (found again by content here, ADR-63).
    if let Some(id) = project.as_deref()
        && let Ok(Some(found)) = projects.open_project(window.label(), id)
    {
        crate::assets_cmd::reconcile(&found.root);
    }
    let opening = open(&state, &window, &field, project.as_deref(), &sprout)?;
    state.sync_sidecars(&sprout);
    Ok(opening)
}

#[tauri::command]
#[specta::specta]
pub fn lifecycle_blur(
    window: Window,
    state: State<'_, LifecycleState>,
) -> Result<(), CommandError> {
    state.lifecycle()?.blur(window.label());
    Ok(())
}

/// The sprout that had the focus in this project, last time.
#[tauri::command]
#[specta::specta]
pub fn lifecycle_remembered(
    state: State<'_, LifecycleState>,
    field: String,
    project: String,
) -> Result<Option<String>, CommandError> {
    Ok(state
        .store()
        .load(&field, &project)
        .map_err(state_error)?
        .focused_sprout)
}

/// Async: the memory is read to find the default budget.
#[tauri::command]
#[specta::specta]
pub async fn lifecycle_next_freeze(
    window: Window,
    state: State<'_, LifecycleState>,
    usage: State<'_, UsageState>,
) -> Result<Option<InstanceDto>, CommandError> {
    let budget = usage_cmd::budget_mb(&usage)?;
    Ok(state
        .lifecycle()?
        .next_freeze(window.label(), budget)
        .map(InstanceDto::of))
}

/// Keeps what `saveState` returned; `state` is JSON.
#[tauri::command]
#[specta::specta]
pub fn lifecycle_save(
    window: Window,
    state: State<'_, LifecycleState>,
    field: String,
    instance: InstanceDto,
    saved: String,
) -> Result<(), CommandError> {
    let value = serde_json::from_str(&saved).map_err(|e| CommandError {
        code: "croft-host-lifecycle-state".into(),
        message: e.to_string(),
    })?;
    let surface = instance.surface();
    // A companion follows the field, like a sprout whose state does.
    let scope = if instance.companion.is_some() {
        StateScope::Field
    } else {
        state.workbench(&field, &instance.sprout)?.scope
    };
    state
        .store()
        .save_sprout(
            &field,
            state_key(scope, window.label(), instance.project.as_deref()),
            &surface.state_key(&instance.sprout),
            scope,
            value,
        )
        .map_err(state_error)
}

/// A companion is shown beside the focused sprout (FR-48): it is live now, and the other
/// companions are hidden. Gives back what `saveState` returned last time, as JSON, if the
/// companion was frozen or never shown in this field before.
#[tauri::command]
#[specta::specta]
pub fn lifecycle_companion_show(
    window: Window,
    state: State<'_, LifecycleState>,
    field: String,
    sprout: String,
    companion: String,
) -> Result<Option<String>, CommandError> {
    let bench = state.workbench(&field, &sprout)?;
    let instance = Instance {
        window: window.label().to_string(),
        sprout: sprout.clone(),
        project: None,
        surface: Surface::Companion(companion),
    };
    let saved = state
        .store()
        .sprout(
            &field,
            NO_PROJECT,
            &instance.surface.state_key(&sprout),
            StateScope::Field,
        )
        .map_err(state_error)?
        .map(|value| value.to_string());
    state
        .lifecycle()?
        .focus(instance, bench.expected_mb, bench.keep_alive);
    state.sync_sidecars(&sprout);
    Ok(saved)
}

/// No companion is shown (collapsed, or none beside the focused sprout): the one that was is
/// hidden, and may be frozen like any hidden view.
#[tauri::command]
#[specta::specta]
pub fn lifecycle_companion_hide(
    window: Window,
    state: State<'_, LifecycleState>,
) -> Result<(), CommandError> {
    state.lifecycle()?.blur_companions(window.label());
    Ok(())
}

/// The views were saved and unloaded.
#[tauri::command]
#[specta::specta]
pub fn lifecycle_frozen(
    window: Window,
    state: State<'_, LifecycleState>,
    instance: InstanceDto,
) -> Result<(), CommandError> {
    state.lifecycle()?.freeze(&instance.in_window(&window));
    state.sync_sidecars(&instance.sprout);
    Ok(())
}

/// The views couldn't be saved, so they stay; `no_hooks` says they never can be.
#[tauri::command]
#[specta::specta]
pub fn lifecycle_kept(
    window: Window,
    state: State<'_, LifecycleState>,
    instance: InstanceDto,
    no_hooks: bool,
) -> Result<(), CommandError> {
    let why = if no_hooks {
        Kept::NoHooks
    } else {
        Kept::SaveFailed
    };
    state.lifecycle()?.keep(&instance.in_window(&window), why);
    Ok(())
}

/// The views are gone without being frozen: another field, or a sprout turned off.
#[tauri::command]
#[specta::specta]
pub fn lifecycle_close(
    window: Window,
    state: State<'_, LifecycleState>,
    instance: InstanceDto,
) -> Result<(), CommandError> {
    state.lifecycle()?.close(&instance.in_window(&window));
    state.sync_sidecars(&instance.sprout);
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn lifecycle_running(
    window: Window,
    state: State<'_, LifecycleState>,
) -> Result<Vec<RunningDto>, CommandError> {
    Ok(state
        .lifecycle()?
        .rows(window.label())
        .into_iter()
        .map(|row| RunningDto {
            state: match row.state {
                LiveState::Active => "active",
                LiveState::Hidden => "hidden",
                LiveState::Frozen => "frozen",
            }
            .into(),
            mb: row.mb,
            always_live: row.keep_alive || row.kept == Some(Kept::NoHooks),
            instance: InstanceDto::of(row.instance),
        })
        .collect())
}
