// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Reload on save for dev-mode sprouts (L2-21, FR-21 to FR-23). A dev folder is run in place, so
//! the files the user edits are the files the sprout loads. This watches those folders and, once
//! the saves stop for a moment, says which sprout changed and whether its sidecar's code was one
//! of the files: the shell then makes the sprout's views again, and the host restarts the sidecar.

use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use notify::{EventKind, RecursiveMode, Watcher};

/// How long the saves of an editor (a temp file, a rename, a write) are gathered into one.
pub const DEBOUNCE: Duration = Duration::from_millis(300);

/// A dev sprout whose folder changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevChange {
    pub sprout: String,
    /// The sidecar's own code changed (or the manifest, which names it): restart it too.
    pub sidecar: bool,
}

type Raised = (String, PathBuf, PathBuf);

/// Watches the dev folders it is given and calls back once per sprout per burst of saves.
pub struct DevWatcher {
    raised: mpsc::Sender<Raised>,
    /// The sprouts watched now. Saves gathered before a folder was dropped are still on their
    /// way when it is (FSEvents delivers late), so the thread checks this before every call and
    /// a sprout that is no longer watched gets nothing.
    active: Arc<Mutex<HashSet<String>>>,
    watchers: Mutex<HashMap<String, (PathBuf, notify::RecommendedWatcher)>>,
}

impl DevWatcher {
    /// Starts the thread that gathers saves for `debounce` and calls `on_change`.
    #[must_use]
    pub fn new(debounce: Duration, on_change: impl Fn(DevChange) + Send + 'static) -> Self {
        let (raised, saved) = mpsc::channel::<Raised>();
        let active = Arc::new(Mutex::new(HashSet::new()));
        let live = Arc::clone(&active);
        let watching = {
            let live = Arc::clone(&live);
            move |sprout: &str| live.lock().is_ok_and(|set| set.contains(sprout))
        };
        std::thread::spawn(move || {
            // Per sprout: whether any gathered file was the sidecar's.
            let mut pending: HashMap<String, bool> = HashMap::new();
            loop {
                match saved.recv_timeout(debounce) {
                    Ok((sprout, folder, path)) => {
                        if !watching(&sprout) {
                            continue;
                        }
                        let entry = pending.entry(sprout).or_insert(false);
                        *entry |= is_sidecar_file(&folder, &path);
                    }
                    Err(RecvTimeoutError::Timeout) => {
                        for (sprout, sidecar) in pending.drain() {
                            // Dropped while its saves were being gathered: nothing to reload.
                            // The check and the call happen under one lock, so a `sync` that
                            // drops the folder either runs before (nothing goes out) or after
                            // (the call was already made), never in between. `on_change` must
                            // not call `sync`.
                            let Ok(active) = live.lock() else { continue };
                            if active.contains(&sprout) {
                                on_change(DevChange { sprout, sidecar });
                            }
                        }
                    }
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        });
        Self {
            raised,
            active,
            watchers: Mutex::new(HashMap::new()),
        }
    }

    /// Watches exactly these folders (`dev_folders`): new ones start, gone ones stop, and one
    /// that moved is watched at its new place.
    pub fn sync(&self, folders: &[(String, PathBuf)]) {
        let Ok(mut watchers) = self.watchers.lock() else {
            return;
        };
        let kept =
            |id: &String, folder: &PathBuf| folders.iter().any(|(i, f)| i == id && f == folder);
        // Stop reporting a dropped sprout first, then drop its watcher: saves still on their way
        // (FSEvents delivers late) meet the guard, not a watcher that is already gone.
        if let Ok(mut active) = self.active.lock() {
            active.retain(|id| watchers.get(id).is_some_and(|(folder, _)| kept(id, folder)));
        }
        watchers.retain(|id, (folder, _)| kept(id, folder));
        for (id, folder) in folders {
            if watchers.contains_key(id) {
                continue;
            }
            let (sprout, root, raised) = (id.clone(), folder.clone(), self.raised.clone());
            let watcher =
                notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                    let Ok(event) = event else { return };
                    if matches!(event.kind, EventKind::Access(_) | EventKind::Other) {
                        return;
                    }
                    for path in event.paths.into_iter().filter(|p| counts(&root, p)) {
                        let _ = raised.send((sprout.clone(), root.clone(), path));
                    }
                });
            let Ok(mut watcher) = watcher else { continue };
            if watcher.watch(folder, RecursiveMode::Recursive).is_ok() {
                watchers.insert(id.clone(), (folder.clone(), watcher));
                if let Ok(mut active) = self.active.lock() {
                    active.insert(id.clone());
                }
            }
        }
    }
}

/// Whether a change at `path` is the sprout's own code: not a tool's folder, a hidden file or a
/// build output (those change without the user saving anything).
fn counts(root: &Path, path: &Path) -> bool {
    let Ok(relative) = path.strip_prefix(root) else {
        return false;
    };
    !relative.components().any(|c| match c {
        Component::Normal(name) => {
            let name = name.to_string_lossy();
            name.starts_with('.') || name == "node_modules" || name == "target"
        }
        _ => false,
    })
}

/// Whether `path` is a file the sidecar runs: a word of its command (the program or a script)
/// or a folder holding one, or the manifest that names the command.
fn is_sidecar_file(folder: &Path, path: &Path) -> bool {
    let Ok(relative) = path.strip_prefix(folder) else {
        return false;
    };
    if relative == Path::new("sprout.toml") {
        return true;
    }
    let Ok(text) = std::fs::read_to_string(folder.join("sprout.toml")) else {
        return false;
    };
    let Ok(manifest) = text.parse::<toml::Table>() else {
        return false;
    };
    let lines: Vec<String> = match manifest.get("sidecar").and_then(|s| s.get("command")) {
        Some(toml::Value::String(line)) => vec![line.clone()],
        Some(toml::Value::Table(by_target)) => by_target
            .values()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect(),
        _ => return false,
    };
    lines
        .iter()
        .flat_map(|line| crate::sidecars::split_command(line))
        .filter(|word| !word.starts_with('-'))
        .any(|word| {
            let word = Path::new(&word);
            // The word names this file, or a folder that holds it.
            relative.starts_with(word)
        })
}
