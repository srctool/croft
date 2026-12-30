// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Projects: the folders a window has open, one of them active (FR-6, ADR-15, ADR-16).
//!
//! A field keeps its open and recent folders in `fields/<field>/projects.toml`. The first window
//! showing a field owns that list; further windows of the same field (New Window with Field, Move
//! to New Window) keep their own open list in memory and only add to the recent folders.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use ignore::Match;
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::atomic;
use crate::paths::{Paths, PathsError};

/// How many closed folders a field remembers.
pub const RECENT_LIMIT: usize = 10;

#[derive(Debug, Error)]
pub enum ProjectsError {
    #[error("`{0}` isn't a folder")]
    NotFolder(PathBuf),
    #[error("project `{0}` isn't open in this window")]
    NotOpen(String),
    #[error("`{0}` is outside the project")]
    Outside(String),
    #[error(transparent)]
    Paths(#[from] PathsError),
    #[error("couldn't read or write projects: {0}")]
    Io(#[from] io::Error),
    #[error("couldn't write projects: {0}")]
    Encode(String),
}

impl ProjectsError {
    /// The stable code (`module-layer-function-type`).
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::NotFolder(_) => "croft-projects-open-notFolder",
            Self::NotOpen(_) => "croft-projects-get-notOpen",
            Self::Outside(_) => "croft-projects-list-outsideRoot",
            Self::Paths(_) => "croft-projects-paths-badId",
            Self::Io(_) => "croft-projects-store-io",
            Self::Encode(_) => "croft-projects-store-encode",
        }
    }
}

/// A folder where a piece of work lives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    /// Stable for a folder: the same root has the same id in every field and run.
    pub id: String,
    pub root: PathBuf,
    pub name: String,
    /// What sprouts can activate on: `git`, `node`, `cargo`, `gradle`.
    pub kinds: Vec<String>,
    /// Git submodules: nested roots, relative to `root` with `/`.
    pub nested: Vec<String>,
}

impl Project {
    /// The project of the folder `root`, read from disk.
    #[must_use]
    pub fn at(root: &Path) -> Self {
        Self {
            id: project_id(root),
            root: root.to_path_buf(),
            name: root.file_name().map_or_else(
                || root.display().to_string(),
                |n| n.to_string_lossy().into_owned(),
            ),
            kinds: kinds_of(root),
            nested: submodules_of(root),
        }
    }
}

/// The id of the project at `root`.
#[must_use]
pub fn project_id(root: &Path) -> String {
    Sha256::digest(root.as_os_str().as_encoded_bytes())
        .iter()
        .take(8)
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn kinds_of(root: &Path) -> Vec<String> {
    let markers: [(&str, &[&str]); 4] = [
        ("git", &[".git"]),
        ("node", &["package.json"]),
        ("cargo", &["Cargo.toml"]),
        (
            "gradle",
            &[
                "build.gradle",
                "build.gradle.kts",
                "settings.gradle",
                "settings.gradle.kts",
            ],
        ),
    ];
    markers
        .iter()
        .filter(|(_, files)| files.iter().any(|f| root.join(f).exists()))
        .map(|(kind, _)| (*kind).to_string())
        .collect()
}

fn submodules_of(root: &Path) -> Vec<String> {
    let Ok(text) = fs::read_to_string(root.join(".gitmodules")) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|line| line.trim().strip_prefix("path"))
        .filter_map(|rest| rest.trim_start().strip_prefix('='))
        .map(|path| path.trim().to_string())
        .filter(|path| inside(root, path).is_ok_and(|p| p.is_dir()))
        .collect()
}

/// `canonicalize` without Windows' `\\?\` prefix, which people shouldn't see.
fn canonical(path: &Path) -> io::Result<PathBuf> {
    let full = fs::canonicalize(path)?;
    Ok(match full.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        Some(rest) if !rest.starts_with("UNC") => PathBuf::from(rest),
        _ => full,
    })
}

/// A path inside `root` from a `/`-separated relative one. Refuses `..`, absolute paths and
/// symlinks that lead out of the project.
fn inside(root: &Path, relative: &str) -> Result<PathBuf, ProjectsError> {
    let outside = || ProjectsError::Outside(relative.to_string());
    let rel = Path::new(relative);
    if relative.contains('\\') || !rel.components().all(|c| matches!(c, Component::Normal(_))) {
        return Err(outside());
    }
    let full = canonical(&root.join(rel))?;
    if full.starts_with(canonical(root)?) {
        Ok(full)
    } else {
        Err(outside())
    }
}

/// One line of the file tree. Only relative paths leave the core (ADR-58).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    /// Relative to the project root, with `/`.
    pub path: String,
    pub dir: bool,
}

/// The ignore files that apply inside `dir`, strongest first: `.ignore` before `.gitignore`,
/// deeper before shallower, then `.git/info/exclude`. Nothing outside the project is read.
fn ignore_rules(root: &Path, dir: &Path) -> Vec<Gitignore> {
    let mut folders: Vec<&Path> = dir
        .ancestors()
        .take_while(|p| p.starts_with(root))
        .collect();
    if folders.is_empty() {
        folders.push(root);
    }
    let load = |base: &Path, file: PathBuf| {
        // A symlinked ignore file could point anywhere.
        if !canonical(&file).is_ok_and(|f| f.starts_with(root) && f.is_file()) {
            return None;
        }
        let mut builder = GitignoreBuilder::new(base);
        // A line git can't parse is skipped; the rest of the file still applies.
        let _ = builder.add(file);
        builder.build().ok()
    };
    let mut rules = Vec::new();
    for name in [".ignore", ".gitignore"] {
        rules.extend(folders.iter().filter_map(|f| load(f, f.join(name))));
    }
    rules.extend(load(root, root.join(".git/info/exclude")));
    rules
}

fn ignored(rules: &[Gitignore], path: &Path, dir: bool) -> bool {
    for rule in rules {
        match rule.matched_path_or_any_parents(path, dir) {
            Match::Ignore(_) => return true,
            Match::Whitelist(_) => return false,
            Match::None => {}
        }
    }
    false
}

/// The entries of one folder of a project, folders first. Ignored files, `.git` and symlinks that
/// leave the project are not listed.
///
/// # Errors
///
/// [`ProjectsError::Outside`] for a path that leaves the project; I/O errors otherwise.
pub fn list_dir(root: &Path, relative: &str) -> Result<Vec<Entry>, ProjectsError> {
    let root = canonical(root)?;
    let dir = if relative.is_empty() {
        root.clone()
    } else {
        inside(&root, relative)?
    };
    if relative.split('/').any(|part| part == ".git") {
        return Err(ProjectsError::Outside(relative.to_string()));
    }
    let rules = ignore_rules(&root, &dir);
    let mut entries = Vec::new();
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if name == ".git" {
            continue;
        }
        let Ok(target) = canonical(&entry.path()) else {
            continue;
        };
        if !target.starts_with(&root) {
            continue;
        }
        let is_dir = target.is_dir();
        if ignored(&rules, &dir.join(&name), is_dir) {
            continue;
        }
        let path = if relative.is_empty() {
            name.clone()
        } else {
            format!("{relative}/{name}")
        };
        entries.push(Entry {
            name,
            path,
            dir: is_dir,
        });
    }
    entries.sort_by_cached_key(|e| (!e.dir, e.name.to_lowercase(), e.name.clone()));
    Ok(entries)
}

/// How many files [`list_files`] returns at most, so a huge folder can't stall the palette.
pub const FILE_LIMIT: usize = 20_000;

/// Every file of a project as relative `/` paths, for the palette's file search: the same ignore
/// rules as the tree, nothing outside the project, no symlinks followed, at most `limit`.
///
/// # Errors
///
/// When the root can't be read.
pub fn list_files(root: &Path, limit: usize) -> Result<Vec<String>, ProjectsError> {
    let root = canonical(root)?;
    let walk = ignore::WalkBuilder::new(&root)
        .hidden(false)
        // Ignore files above the project or in the user's home are not read.
        .parents(false)
        .git_global(false)
        .require_git(false)
        .follow_links(false)
        .sort_by_file_name(Ord::cmp)
        .filter_entry(|e| e.file_name() != ".git")
        .build();
    Ok(walk
        // A folder that can't be read is left out, not the whole search.
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_some_and(|t| t.is_file()))
        .filter_map(|e| {
            let relative = e.path().strip_prefix(&root).ok()?;
            let parts: Option<Vec<&str>> = relative.iter().map(|p| p.to_str()).collect();
            Some(parts?.join("/"))
        })
        .take(limit)
        .collect())
}

/// What a field keeps on disk.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    open: Vec<PathBuf>,
    active: Option<PathBuf>,
    recent: Vec<PathBuf>,
}

#[derive(Debug, Clone)]
struct WindowProjects {
    field: String,
    open: Vec<Project>,
    active: Option<String>,
    /// Whether this window's open list is the field's saved one.
    owner: bool,
}

/// What a window's title bar shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    pub open: Vec<Project>,
    pub active: Option<String>,
    pub recent: Vec<Project>,
}

/// The open projects of every window.
pub struct Projects {
    paths: Paths,
    windows: HashMap<String, WindowProjects>,
}

impl Projects {
    #[must_use]
    pub fn new(paths: Paths) -> Self {
        Self {
            paths,
            windows: HashMap::new(),
        }
    }

    fn file(&self, field: &str) -> Result<PathBuf, ProjectsError> {
        Ok(self.paths.field_dir(field)?.join("projects.toml"))
    }

    fn saved(&self, field: &str) -> Result<Saved, ProjectsError> {
        match fs::read_to_string(self.file(field)?) {
            // A damaged list is only a list of folders: start over rather than refuse to open.
            Ok(text) => Ok(toml::from_str(&text).unwrap_or_default()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Saved::default()),
            Err(e) => Err(e.into()),
        }
    }

    fn write(&self, field: &str, saved: &Saved) -> Result<(), ProjectsError> {
        let text = toml::to_string(saved).map_err(|e| ProjectsError::Encode(e.to_string()))?;
        Ok(atomic::write(&self.file(field)?, text.as_bytes())?)
    }

    /// The window's projects for `field`, loading them when it first shows that field.
    fn window(&mut self, window: &str, field: &str) -> Result<&mut WindowProjects, ProjectsError> {
        if self.windows.get(window).is_none_or(|w| w.field != field) {
            let saved = self.saved(field)?;
            let owner = !self
                .windows
                .iter()
                .any(|(label, w)| label != window && w.field == field && w.owner);
            // A folder that is gone or on an unplugged drive is left out.
            let open: Vec<Project> = saved
                .open
                .iter()
                .filter(|p| p.is_dir())
                .map(|p| Project::at(p))
                .collect();
            let active = saved
                .active
                .map(|p| project_id(&p))
                .filter(|id| open.iter().any(|p| &p.id == id))
                .or_else(|| open.first().map(|p| p.id.clone()));
            self.windows.insert(
                window.to_string(),
                WindowProjects {
                    field: field.to_string(),
                    open,
                    active,
                    owner,
                },
            );
        }
        self.windows
            .get_mut(window)
            .ok_or_else(|| ProjectsError::NotOpen(window.to_string()))
    }

    /// Saves the window's list when it owns it, and updates the recent folders.
    fn persist(
        &mut self,
        window: &str,
        closed: Option<&Path>,
        opened: Option<&Path>,
    ) -> Result<(), ProjectsError> {
        let Some(w) = self.windows.get(window) else {
            return Ok(());
        };
        let mut saved = self.saved(&w.field)?;
        if w.owner {
            saved.open = w.open.iter().map(|p| p.root.clone()).collect();
            saved.active = w
                .open
                .iter()
                .find(|p| Some(&p.id) == w.active.as_ref())
                .map(|p| p.root.clone());
        }
        saved
            .recent
            .retain(|p| Some(p.as_path()) != closed && Some(p.as_path()) != opened);
        if let Some(root) = closed {
            saved.recent.insert(0, root.to_path_buf());
            saved.recent.truncate(RECENT_LIMIT);
        }
        let field = w.field.clone();
        self.write(&field, &saved)
    }

    /// What `window` has open in `field`, with the field's recent folders.
    ///
    /// # Errors
    ///
    /// When the field's list can't be read.
    pub fn view(&mut self, window: &str, field: &str) -> Result<View, ProjectsError> {
        let w = self.window(window, field)?;
        let (open, active) = (w.open.clone(), w.active.clone());
        let recent = self
            .saved(field)?
            .recent
            .iter()
            .filter(|p| p.is_dir() && !open.iter().any(|o| &o.root == *p))
            .map(|p| Project::at(p))
            .collect();
        Ok(View {
            open,
            active,
            recent,
        })
    }

    /// Whether any window has the project open.
    #[must_use]
    pub fn is_open_anywhere(&self, id: &str) -> bool {
        self.windows
            .values()
            .any(|w| w.open.iter().any(|p| p.id == id))
    }

    /// Opens a folder and makes it active; a folder already open is only activated.
    ///
    /// # Errors
    ///
    /// [`ProjectsError::NotFolder`] when `folder` isn't one.
    pub fn open(
        &mut self,
        window: &str,
        field: &str,
        folder: &Path,
    ) -> Result<String, ProjectsError> {
        let root = canonical(folder)
            .ok()
            .filter(|p| p.is_dir())
            .ok_or_else(|| ProjectsError::NotFolder(folder.to_path_buf()))?;
        let project = Project::at(&root);
        let id = project.id.clone();
        let w = self.window(window, field)?;
        if !w.open.iter().any(|p| p.id == id) {
            w.open.push(project);
        }
        w.active = Some(id.clone());
        self.persist(window, None, Some(&root))?;
        Ok(id)
    }

    /// The open project `id` of this window.
    ///
    /// # Errors
    ///
    /// [`ProjectsError::NotOpen`] otherwise.
    pub fn get(&self, window: &str, id: &str) -> Result<&Project, ProjectsError> {
        self.windows
            .get(window)
            .and_then(|w| w.open.iter().find(|p| p.id == id))
            .ok_or_else(|| ProjectsError::NotOpen(id.to_string()))
    }

    /// # Errors
    ///
    /// [`ProjectsError::NotOpen`] when the window doesn't have the project.
    pub fn activate(&mut self, window: &str, id: &str) -> Result<(), ProjectsError> {
        self.get(window, id)?;
        if let Some(w) = self.windows.get_mut(window) {
            w.active = Some(id.to_string());
        }
        self.persist(window, None, None)
    }

    fn take(&mut self, window: &str, id: &str) -> Result<Project, ProjectsError> {
        let missing = || ProjectsError::NotOpen(id.to_string());
        let w = self.windows.get_mut(window).ok_or_else(missing)?;
        let at = w.open.iter().position(|p| p.id == id).ok_or_else(missing)?;
        let project = w.open.remove(at);
        if w.active.as_deref() == Some(id) {
            // The neighbour to the right takes over, else the one to the left.
            w.active = w
                .open
                .get(at)
                .or_else(|| w.open.last())
                .map(|p| p.id.clone());
        }
        Ok(project)
    }

    /// # Errors
    ///
    /// As [`Projects::activate`].
    pub fn close(&mut self, window: &str, id: &str) -> Result<(), ProjectsError> {
        let project = self.take(window, id)?;
        self.persist(window, Some(&project.root), None)
    }

    /// Moves a chip to `index` (the user's order).
    ///
    /// # Errors
    ///
    /// As [`Projects::activate`].
    pub fn reorder(&mut self, window: &str, id: &str, index: usize) -> Result<(), ProjectsError> {
        self.get(window, id)?;
        if let Some(w) = self.windows.get_mut(window)
            && let Some(at) = w.open.iter().position(|p| p.id == id)
        {
            let project = w.open.remove(at);
            w.open.insert(index.min(w.open.len()), project);
        }
        self.persist(window, None, None)
    }

    /// Takes a project out of `window` into `new_window`, which shows the same field (ADR-33).
    ///
    /// # Errors
    ///
    /// As [`Projects::activate`].
    pub fn move_to_new_window(
        &mut self,
        window: &str,
        id: &str,
        new_window: &str,
    ) -> Result<(), ProjectsError> {
        let field = self
            .windows
            .get(window)
            .map(|w| w.field.clone())
            .ok_or_else(|| ProjectsError::NotOpen(id.to_string()))?;
        let project = self.take(window, id)?;
        self.windows.insert(
            new_window.to_string(),
            WindowProjects {
                field,
                active: Some(project.id.clone()),
                open: vec![project],
                owner: false,
            },
        );
        self.persist(window, None, None)
    }

    /// A window closed. The field's saved list stays as the owner left it.
    pub fn close_window(&mut self, window: &str) {
        self.windows.remove(window);
    }
}

/// Where a sprout's state follows (ADR-24).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateScope {
    /// Switches with the project (the default).
    Project,
    /// One state across projects, as for a chat overlay.
    Field,
    /// One state for the window, across fields and projects (ADR-62). Saved by window id, so for
    /// this scope the "project" argument of [`StateStore::sprout`] and
    /// [`StateStore::save_sprout`] names the window.
    Window,
}

/// Where you were in a project (Container › Per-project state).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectState {
    pub focused_sprout: Option<String>,
    /// Relative paths, shared by all sprouts.
    pub selection: Vec<String>,
    /// Folders open in the file tree.
    pub expanded: Vec<String>,
    pub active_resource: Option<String>,
    /// Each sprout's own tabs and layout.
    pub sprouts: BTreeMap<String, serde_json::Value>,
    /// The workbench layout each sprout shows in this project (ADR-68), by sprout id.
    pub layouts: BTreeMap<String, String>,
    /// The companion area: which companion is open and how (ADR-52).
    pub companion: crate::companions::CompanionState,
}

/// What a field's state is kept under while no project is open in it (a general field, or a field
/// before its first project): the "project" slot of the store, like the window id for window state.
pub const NO_PROJECT: &str = "_none";

/// The folder under `state/` that holds window state; not a field id (those are made by Croft).
const WINDOWS_DIR: &str = "_windows";

/// `state/<field>/<project>.json`; the same folder in two fields has two states.
pub struct StateStore {
    paths: Paths,
}

impl StateStore {
    #[must_use]
    pub fn new(paths: Paths) -> Self {
        Self { paths }
    }

    fn file(&self, field: &str, name: &str) -> Result<PathBuf, ProjectsError> {
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err(ProjectsError::NotOpen(name.to_string()));
        }
        Ok(self.paths.state_dir(field)?.join(format!("{name}.json")))
    }

    /// `state/_windows/<window>.json`: a sprout's state for each window it lives in, whatever
    /// field that window shows. The folder name can't clash with a field id.
    fn window_file(&self, window: &str) -> Result<PathBuf, ProjectsError> {
        let safe = !window.is_empty()
            && window
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'));
        if !safe {
            return Err(ProjectsError::NotOpen(window.to_string()));
        }
        Ok(self
            .paths
            .state_dir(WINDOWS_DIR)?
            .join(format!("{window}.json")))
    }

    fn read_window(
        &self,
        window: &str,
    ) -> Result<BTreeMap<String, serde_json::Value>, ProjectsError> {
        match fs::read(self.window_file(window)?) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes).unwrap_or_default()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(BTreeMap::new()),
            Err(e) => Err(e.into()),
        }
    }

    /// A window closed for good: what its sprouts saved for it goes with it.
    ///
    /// # Errors
    ///
    /// When the id isn't safe or the file can't be removed.
    pub fn forget_window(&self, window: &str) -> Result<(), ProjectsError> {
        match fs::remove_file(self.window_file(window)?) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }

    fn read<T: Default + serde::de::DeserializeOwned>(
        &self,
        field: &str,
        name: &str,
    ) -> Result<T, ProjectsError> {
        match fs::read(self.file(field, name)?) {
            // Saved state is a convenience: a damaged file means starting fresh.
            Ok(bytes) => Ok(serde_json::from_slice(&bytes).unwrap_or_default()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(T::default()),
            Err(e) => Err(e.into()),
        }
    }

    fn write<T: Serialize>(&self, field: &str, name: &str, value: &T) -> Result<(), ProjectsError> {
        let bytes = serde_json::to_vec(value).map_err(|e| ProjectsError::Encode(e.to_string()))?;
        Ok(atomic::write(&self.file(field, name)?, &bytes)?)
    }

    /// # Errors
    ///
    /// When the file exists and can't be read, or an id isn't safe.
    pub fn load(&self, field: &str, project: &str) -> Result<ProjectState, ProjectsError> {
        self.read(field, project)
    }

    /// # Errors
    ///
    /// When the file can't be written.
    pub fn save(
        &self,
        field: &str,
        project: &str,
        state: &ProjectState,
    ) -> Result<(), ProjectsError> {
        self.write(field, project, state)
    }

    /// Drops what one sprout saved in a field, in every project: part of uninstalling it.
    ///
    /// The sprout that had the focus in this project last time, or in the field when `project` is
    /// `None` (no project open): what coming back to it shows again.
    ///
    /// # Errors
    ///
    /// When the state file can't be read.
    pub fn remembered_focus(
        &self,
        field: &str,
        project: Option<&str>,
    ) -> Result<Option<String>, ProjectsError> {
        Ok(self
            .load(field, project.unwrap_or(NO_PROJECT))?
            .focused_sprout)
    }

    /// Writes down which sprout has the focus in this project, or in the field when `project` is
    /// `None`. Nothing is written when it is already so.
    ///
    /// # Errors
    ///
    /// When a state file can't be read or written.
    pub fn remember_focus(
        &self,
        field: &str,
        project: Option<&str>,
        sprout: &str,
    ) -> Result<(), ProjectsError> {
        let key = project.unwrap_or(NO_PROJECT);
        let mut state = self.load(field, key)?;
        if state.focused_sprout.as_deref() != Some(sprout) {
            state.focused_sprout = Some(sprout.to_owned());
            self.save(field, key, &state)?;
        }
        Ok(())
    }

    /// # Errors
    ///
    /// When a state file can't be read or written.
    pub fn forget_sprout(&self, field: &str, sprout: &str) -> Result<(), ProjectsError> {
        self.forget_sprout_in_windows(sprout)?;
        let dir = self.paths.state_dir(field)?;
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e.into()),
        };
        for entry in entries {
            let path = entry?.path();
            let Some(name) = path.file_stem().and_then(|name| name.to_str()) else {
                continue;
            };
            if path.extension().is_none_or(|ext| ext != "json") || self.file(field, name).is_err() {
                continue;
            }
            if name == "_field" {
                let mut all: BTreeMap<String, serde_json::Value> = self.read(field, name)?;
                if all.remove(sprout).is_some() {
                    self.write(field, name, &all)?;
                }
                continue;
            }
            let mut state = self.load(field, name)?;
            let saved = state.sprouts.remove(sprout).is_some();
            let laid_out = state.layouts.remove(sprout).is_some();
            let focused = state.focused_sprout.as_deref() == Some(sprout);
            if focused {
                state.focused_sprout = None;
            }
            // Only rewrite files that held something of this sprout.
            if saved || focused || laid_out {
                self.save(field, name, &state)?;
            }
        }
        Ok(())
    }

    fn forget_sprout_in_windows(&self, sprout: &str) -> Result<(), ProjectsError> {
        let dir = self.paths.state_dir(WINDOWS_DIR)?;
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e.into()),
        };
        for entry in entries {
            let path = entry?.path();
            let Some(window) = path.file_stem().and_then(|name| name.to_str()) else {
                continue;
            };
            if path.extension().is_none_or(|ext| ext != "json") || self.window_file(window).is_err()
            {
                continue;
            }
            let mut all = self.read_window(window)?;
            if all.remove(sprout).is_some() {
                atomic::write(
                    &self.window_file(window)?,
                    &serde_json::to_vec(&all).map_err(|e| ProjectsError::Encode(e.to_string()))?,
                )?;
            }
        }
        Ok(())
    }

    /// # Errors
    ///
    /// As [`StateStore::load`].
    pub fn sprout(
        &self,
        field: &str,
        project: &str,
        sprout: &str,
        scope: StateScope,
    ) -> Result<Option<serde_json::Value>, ProjectsError> {
        Ok(match scope {
            StateScope::Project => self.load(field, project)?.sprouts.remove(sprout),
            StateScope::Field => self
                .read::<BTreeMap<String, serde_json::Value>>(field, "_field")?
                .remove(sprout),
            StateScope::Window => self.read_window(project)?.remove(sprout),
        })
    }

    /// # Errors
    ///
    /// When the state can't be read or written.
    pub fn save_sprout(
        &self,
        field: &str,
        project: &str,
        sprout: &str,
        scope: StateScope,
        value: serde_json::Value,
    ) -> Result<(), ProjectsError> {
        match scope {
            StateScope::Project => {
                let mut state = self.load(field, project)?;
                state.sprouts.insert(sprout.to_string(), value);
                self.save(field, project, &state)
            }
            StateScope::Field => {
                let mut all: BTreeMap<String, serde_json::Value> = self.read(field, "_field")?;
                all.insert(sprout.to_string(), value);
                self.write(field, "_field", &all)
            }
            StateScope::Window => {
                let mut all = self.read_window(project)?;
                all.insert(sprout.to_string(), value);
                let bytes =
                    serde_json::to_vec(&all).map_err(|e| ProjectsError::Encode(e.to_string()))?;
                Ok(atomic::write(&self.window_file(project)?, &bytes)?)
            }
        }
    }
}
