// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The typed commands for projects and the file tree (FR-4, FR-6). The logic is
//! `croft_core::projects`; this file converts types, picks folders and creates windows.
//! Every command works on the calling window's field.

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use croft_core::paths::Paths;
use croft_core::projects::{
    FILE_LIMIT, Project, Projects, ProjectsError, StateStore, list_dir, list_files,
};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Manager, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use tauri_specta::Event as _;

use crate::fields_cmd::{self, AppState, CommandError};

pub struct ProjectsState {
    projects: Mutex<Projects>,
    state: StateStore,
}

impl ProjectsState {
    pub fn new(paths: Paths) -> Self {
        Self {
            projects: Mutex::new(Projects::new(paths.clone())),
            state: StateStore::new(paths),
        }
    }

    fn lock(&self) -> Result<MutexGuard<'_, Projects>, CommandError> {
        self.projects.lock().map_err(|_| CommandError::state())
    }

    /// Every project open in this window under `field`.
    pub fn open_in(&self, window: &str, field: &str) -> Result<Vec<Project>, CommandError> {
        Ok(self
            .lock()?
            .view(window, field)
            .map(|view| view.open)
            .unwrap_or_default())
    }

    /// A project open in this window, or `None`.
    pub fn open_project(&self, window: &str, id: &str) -> Result<Option<Project>, CommandError> {
        Ok(self.lock()?.get(window, id).ok().cloned())
    }
}

/// A sprout opened a project in `window` (`projects.open`): its title bar reads the projects again.
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct ProjectsChanged {
    pub window: String,
}

/// `projects.open`: the core asks, the host owns the projects (ADR-58). The project opens in a
/// window that shows the field, as `openers.open` does.
pub struct HostProjectOpener(pub AppHandle);

impl croft_core::api::ProjectOpener for HostProjectOpener {
    fn open(&self, field: &str, root: &std::path::Path) -> Result<Project, String> {
        let window = self
            .0
            .try_state::<AppState>()
            .and_then(|state| {
                state
                    .workspace
                    .lock()
                    .ok()
                    .and_then(|w| w.windows.windows_of(field).into_iter().next())
            })
            .ok_or_else(|| "No window shows this field.".to_owned())?;
        let state = self
            .0
            .try_state::<ProjectsState>()
            .ok_or_else(|| "Projects aren't ready.".to_owned())?;
        let project = {
            let mut projects = state.lock().map_err(|e| e.message)?;
            let id = projects
                .open(&window, field, root)
                .map_err(|e| e.to_string())?;
            projects
                .get(&window, &id)
                .map_err(|e| e.to_string())?
                .clone()
        };
        if let Some(api) = self.0.try_state::<crate::api_cmd::ApiState>() {
            api.api.images_prewarm(&project.id, &project.root);
        }
        if let Err(e) = (ProjectsChanged { window }).emit(&self.0) {
            tracing::warn!("couldn't tell the shell about a new project: {e}");
        }
        Ok(project)
    }
}

/// `projects.open` with no `uri` in a general field: the OS's folder picker. The user choosing
/// the folder is the consent. It blocks the API call's own thread, never the main one.
pub struct HostFolderPicker(pub AppHandle);

impl croft_core::api::FolderPicker for HostFolderPicker {
    fn pick_folder(&self, _field: &str) -> Option<std::path::PathBuf> {
        self.0
            .dialog()
            .file()
            .blocking_pick_folder()
            .and_then(|picked| picked.into_path().ok())
    }
}

impl From<ProjectsError> for CommandError {
    fn from(e: ProjectsError) -> Self {
        Self {
            code: e.code().to_string(),
            message: e.to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ProjectDto {
    pub id: String,
    pub name: String,
    /// Shown in the project menu. Only the shell sees it; sprout views never do (ADR-58).
    pub path: String,
    pub kinds: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
pub struct ProjectsDto {
    pub open: Vec<ProjectDto>,
    pub active: Option<String>,
    pub recent: Vec<ProjectDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct EntryDto {
    pub name: String,
    pub path: String,
    pub dir: bool,
}

/// The file tree's part of a project's saved state.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
pub struct TreeStateDto {
    pub selection: Vec<String>,
    pub expanded: Vec<String>,
}

impl From<Project> for ProjectDto {
    fn from(p: Project) -> Self {
        Self {
            path: p.root.display().to_string(),
            id: p.id,
            name: p.name,
            kinds: p.kinds,
        }
    }
}

/// The calling window's field. Projects belong to a field, so there are none before one exists.
fn field_of(app: &AppState, window: &WebviewWindow) -> Result<Option<String>, CommandError> {
    Ok(fields_cmd::lock(app)?
        .windows
        .field_of(window.label())
        .map(str::to_string))
}

fn require_field(app: &AppState, window: &WebviewWindow) -> Result<String, CommandError> {
    field_of(app, window)?.ok_or_else(|| CommandError {
        code: "croft-projects-open-noField".into(),
        message: "make a field first".into(),
    })
}

#[tauri::command]
#[specta::specta]
pub fn projects_state(
    app: State<'_, AppState>,
    api: State<'_, crate::api_cmd::ApiState>,
    state: State<'_, ProjectsState>,
    window: WebviewWindow,
) -> Result<ProjectsDto, CommandError> {
    let Some(field) = field_of(&app, &window)? else {
        return Ok(ProjectsDto::default());
    };
    let view = state.lock()?.view(window.label(), &field)?;
    // After a restart the open projects get what they were missing made (once per run).
    for project in &view.open {
        api.api.images_prewarm(&project.id, &project.root);
    }
    Ok(ProjectsDto {
        open: view.open.into_iter().map(Into::into).collect(),
        active: view.active,
        recent: view.recent.into_iter().map(Into::into).collect(),
    })
}

#[tauri::command]
#[specta::specta]
pub fn projects_open(
    app: State<'_, AppState>,
    api: State<'_, crate::api_cmd::ApiState>,
    state: State<'_, ProjectsState>,
    window: WebviewWindow,
    path: String,
) -> Result<(), CommandError> {
    let field = require_field(&app, &window)?;
    let mut projects = state.lock()?;
    let id = projects.open(window.label(), &field, &PathBuf::from(path))?;
    prewarm(&api, &projects, window.label(), &id);
    Ok(())
}

/// "Open Folder…": the OS's folder picker. Cancelling does nothing.
/// Async so the blocking picker doesn't run on the main thread.
#[tauri::command]
#[specta::specta]
pub async fn projects_pick_folder(
    app: AppHandle,
    api: State<'_, crate::api_cmd::ApiState>,
    fields: State<'_, AppState>,
    state: State<'_, ProjectsState>,
    window: WebviewWindow,
) -> Result<(), CommandError> {
    let field = require_field(&fields, &window)?;
    let Some(picked) = app
        .dialog()
        .file()
        .set_parent(&window)
        .blocking_pick_folder()
    else {
        return Ok(());
    };
    let folder = picked.into_path().map_err(|e| CommandError {
        code: "croft-projects-open-notFolder".into(),
        message: e.to_string(),
    })?;
    let mut projects = state.lock()?;
    let id = projects.open(window.label(), &field, &folder)?;
    prewarm(&api, &projects, window.label(), &id);
    Ok(())
}

/// A project was opened: the sprouts that made images for it before get what's missing made.
fn prewarm(
    api: &crate::api_cmd::ApiState,
    projects: &croft_core::projects::Projects,
    window: &str,
    id: &str,
) {
    if let Ok(project) = projects.get(window, id) {
        api.api.images_prewarm(&project.id, &project.root);
    }
}

#[tauri::command]
#[specta::specta]
pub fn projects_activate(
    state: State<'_, ProjectsState>,
    window: WebviewWindow,
    id: String,
) -> Result<(), CommandError> {
    Ok(state.lock()?.activate(window.label(), &id)?)
}

#[tauri::command]
#[specta::specta]
pub fn projects_close(
    api: State<'_, crate::api_cmd::ApiState>,
    state: State<'_, ProjectsState>,
    window: WebviewWindow,
    id: String,
) -> Result<(), CommandError> {
    let mut projects = state.lock()?;
    projects.close(window.label(), &id)?;
    // Another window may still have it open; its images stay then.
    if !projects.is_open_anywhere(&id) {
        api.api.images_clear_project(&id);
    }
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn projects_reorder(
    state: State<'_, ProjectsState>,
    window: WebviewWindow,
    id: String,
    index: u32,
) -> Result<(), CommandError> {
    Ok(state.lock()?.reorder(window.label(), &id, index as usize)?)
}

/// "Move to New Window": a second window in the same field with that project (ADR-33).
#[tauri::command]
#[specta::specta]
pub async fn projects_move_to_new_window(
    app: AppHandle,
    fields: State<'_, AppState>,
    state: State<'_, ProjectsState>,
    window: WebviewWindow,
    id: String,
) -> Result<String, CommandError> {
    let field = require_field(&fields, &window)?;
    let root = state.lock()?.get(window.label(), &id)?.root.clone();
    let label = fields_cmd::lock(&fields)?.new_window_with_field(&field)?;
    state
        .lock()?
        .move_to_new_window(window.label(), &id, &label)?;
    if let Err(e) = fields_cmd::build_window(&app, &label) {
        // No window appeared: the project goes back where it was.
        fields_cmd::lock(&fields)?.windows.close(&label);
        let mut projects = state.lock()?;
        projects.close_window(&label);
        projects.open(window.label(), &field, &root)?;
        return Err(e);
    }
    Ok(label)
}

#[tauri::command]
#[specta::specta]
pub fn projects_reveal(
    state: State<'_, ProjectsState>,
    window: WebviewWindow,
    id: String,
) -> Result<(), CommandError> {
    let root = state.lock()?.get(window.label(), &id)?.root.clone();
    tauri_plugin_opener::reveal_item_in_dir(root).map_err(|e| CommandError {
        code: "croft-projects-reveal-failed".into(),
        message: e.to_string(),
    })
}

#[tauri::command]
#[specta::specta]
pub fn projects_list(
    state: State<'_, ProjectsState>,
    window: WebviewWindow,
    id: String,
    path: String,
) -> Result<Vec<EntryDto>, CommandError> {
    let root = state.lock()?.get(window.label(), &id)?.root.clone();
    Ok(list_dir(&root, &path)?
        .into_iter()
        .map(|e| EntryDto {
            name: e.name,
            path: e.path,
            dir: e.dir,
        })
        .collect())
}

/// Every file of the project, for the palette. Async: walking a big folder takes a moment.
#[tauri::command]
#[specta::specta]
pub async fn projects_files(
    state: State<'_, ProjectsState>,
    window: WebviewWindow,
    id: String,
) -> Result<Vec<String>, CommandError> {
    let root = state.lock()?.get(window.label(), &id)?.root.clone();
    Ok(list_files(&root, FILE_LIMIT)?)
}

#[tauri::command]
#[specta::specta]
pub fn projects_tree_state(
    app: State<'_, AppState>,
    state: State<'_, ProjectsState>,
    window: WebviewWindow,
    id: String,
) -> Result<TreeStateDto, CommandError> {
    let field = require_field(&app, &window)?;
    let saved = state.state.load(&field, &id)?;
    Ok(TreeStateDto {
        selection: saved.selection,
        expanded: saved.expanded,
    })
}

#[tauri::command]
#[specta::specta]
pub fn projects_save_tree_state(
    app: State<'_, AppState>,
    state: State<'_, ProjectsState>,
    window: WebviewWindow,
    id: String,
    tree: TreeStateDto,
) -> Result<(), CommandError> {
    let field = require_field(&app, &window)?;
    // The lock keeps two saves of one file from overwriting each other's half.
    let _projects = state.lock()?;
    let mut saved = state.state.load(&field, &id)?;
    saved.selection = tree.selection;
    saved.expanded = tree.expanded;
    Ok(state.state.save(&field, &id, &saved)?)
}

pub fn window_closed(app: &AppHandle, label: &str) {
    if let Some(state) = app.try_state::<ProjectsState>()
        && let Ok(mut projects) = state.projects.lock()
    {
        projects.close_window(label);
    }
}
