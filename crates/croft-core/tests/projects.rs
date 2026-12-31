// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Projects and the file tree (FR-4, FR-6), in temp directories only.

// The helpers are test code too; clippy only exempts the `#[test]` functions themselves.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

use croft_core::paths::Paths;
use croft_core::projects::{
    ProjectState, Projects, ProjectsError, RECENT_LIMIT, StateScope, StateStore, list_dir,
    list_files,
};
use serde_json::json;
use tempfile::TempDir;

struct Fixture {
    dir: TempDir,
    paths: Paths,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::under(&dir.path().join("data"));
    for field in ["software", "streaming"] {
        fs::create_dir_all(paths.field_dir(field).unwrap()).unwrap();
    }
    Fixture { dir, paths }
}

impl Fixture {
    fn folder(&self, name: &str) -> PathBuf {
        let path = self.dir.path().join("work").join(name);
        fs::create_dir_all(&path).unwrap();
        path
    }
}

fn write(root: &Path, file: &str, text: &str) {
    let path = root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn names(root: &Path, relative: &str) -> Vec<String> {
    list_dir(root, relative)
        .unwrap()
        .into_iter()
        .map(|e| e.name)
        .collect()
}

#[test]
fn fr6_open_activate_reorder_close_and_remember() {
    let f = fixture();
    let mut projects = Projects::new(f.paths.clone());
    let croft = projects
        .open("main", "software", &f.folder("croft"))
        .unwrap();
    let graft = projects
        .open("main", "software", &f.folder("graft"))
        .unwrap();
    assert_eq!(
        projects
            .open("main", "software", &f.folder("croft"))
            .unwrap(),
        croft
    );
    let view = projects.view("main", "software").unwrap();
    assert_eq!(view.open.len(), 2);
    assert_eq!(view.active.as_deref(), Some(croft.as_str()));

    projects.reorder("main", &graft, 0).unwrap();
    projects.close("main", &croft).unwrap();
    let view = projects.view("main", "software").unwrap();
    assert_eq!(view.active.as_deref(), Some(graft.as_str()));
    assert_eq!(view.recent[0].name, "croft");

    // A new run reads the field's list back.
    let view = Projects::new(f.paths.clone())
        .view("main", "software")
        .unwrap();
    assert_eq!(view.open[0].name, "graft");
    assert_eq!(view.recent.len(), 1);
}

#[test]
fn fr6_each_field_has_its_own_open_projects() {
    let f = fixture();
    let mut projects = Projects::new(f.paths.clone());
    projects
        .open("main", "software", &f.folder("croft"))
        .unwrap();
    assert!(projects.view("main", "streaming").unwrap().open.is_empty());
    assert_eq!(projects.view("main", "software").unwrap().open.len(), 1);
}

#[test]
fn fr6_recent_is_capped_and_a_vanished_folder_is_left_out() {
    let f = fixture();
    let mut projects = Projects::new(f.paths.clone());
    for n in 0..=RECENT_LIMIT {
        let id = projects
            .open("main", "software", &f.folder(&format!("p{n}")))
            .unwrap();
        projects.close("main", &id).unwrap();
    }
    assert_eq!(
        projects.view("main", "software").unwrap().recent.len(),
        RECENT_LIMIT
    );
    projects
        .open("main", "software", &f.folder("gone"))
        .unwrap();
    fs::remove_dir_all(f.folder("gone")).unwrap();
    assert!(
        Projects::new(f.paths.clone())
            .view("main", "software")
            .unwrap()
            .open
            .is_empty()
    );
}

#[test]
fn fr6_move_to_new_window() {
    let f = fixture();
    let mut projects = Projects::new(f.paths.clone());
    let croft = projects
        .open("main", "software", &f.folder("croft"))
        .unwrap();
    let graft = projects
        .open("main", "software", &f.folder("graft"))
        .unwrap();
    projects
        .move_to_new_window("main", &graft, "window-1")
        .unwrap();
    let first = projects.view("main", "software").unwrap();
    let second = projects.view("window-1", "software").unwrap();
    assert_eq!(first.active.as_deref(), Some(croft.as_str()));
    assert_eq!(second.active.as_deref(), Some(graft.as_str()));
    assert_eq!(second.open.len(), 1);
    // The second window doesn't overwrite what the first one saved.
    projects.close("window-1", &graft).unwrap();
    projects.close_window("window-1");
    let reopened = Projects::new(f.paths.clone())
        .view("main", "software")
        .unwrap();
    assert_eq!(reopened.open.len(), 1);
    assert_eq!(reopened.open[0].id, croft);
}

#[test]
fn fr6_two_projects_each_restore_their_sprout_tabs_and_selection() {
    let f = fixture();
    let store = StateStore::new(f.paths.clone());
    let state = |sprout: &str, file: &str| ProjectState {
        focused_sprout: Some(sprout.to_string()),
        selection: vec![file.to_string()],
        ..ProjectState::default()
    };
    store
        .save("software", "aaaa", &state("tend", "src/a.rs"))
        .unwrap();
    store
        .save("software", "bbbb", &state("graft", "src/b.rs"))
        .unwrap();
    store
        .save_sprout(
            "software",
            "aaaa",
            "tend",
            StateScope::Project,
            json!({"tabs": ["a.rs"]}),
        )
        .unwrap();
    let a = store.load("software", "aaaa").unwrap();
    assert_eq!(a.focused_sprout.as_deref(), Some("tend"));
    assert_eq!(a.selection, ["src/a.rs"]);
    assert_eq!(a.sprouts["tend"], json!({"tabs": ["a.rs"]}));
    assert_eq!(
        store
            .load("software", "bbbb")
            .unwrap()
            .focused_sprout
            .as_deref(),
        Some("graft")
    );
    // The same folder in another field starts clean.
    assert_eq!(
        store.load("streaming", "aaaa").unwrap(),
        ProjectState::default()
    );
}

#[test]
fn fr6_a_field_scoped_sprout_keeps_one_state_across_projects() {
    let f = fixture();
    let store = StateStore::new(f.paths.clone());
    store
        .save_sprout("software", "aaaa", "chat", StateScope::Field, json!(1))
        .unwrap();
    assert_eq!(
        store
            .sprout("software", "bbbb", "chat", StateScope::Field)
            .unwrap(),
        Some(json!(1))
    );
    assert_eq!(
        store
            .sprout("software", "bbbb", "chat", StateScope::Project)
            .unwrap(),
        None
    );
    assert!(store.load("software", "../x").is_err());
}

#[test]
fn fr6_a_window_scoped_sprout_keeps_its_state_per_window_across_fields_and_projects() {
    let f = fixture();
    let store = StateStore::new(f.paths.clone());
    // For this scope the third argument is the window, not a project.
    store
        .save_sprout("software", "main", "chat", StateScope::Window, json!("one"))
        .unwrap();
    store
        .save_sprout(
            "software",
            "window-2",
            "chat",
            StateScope::Window,
            json!("two"),
        )
        .unwrap();
    // The other field of the same window sees it, which is the point of the scope (ADR-62).
    assert_eq!(
        store
            .sprout("personal", "main", "chat", StateScope::Window)
            .unwrap(),
        Some(json!("one"))
    );
    assert_eq!(
        store
            .sprout("software", "window-2", "chat", StateScope::Window)
            .unwrap(),
        Some(json!("two"))
    );
    // Not the project's state and not the field's.
    assert_eq!(
        store
            .sprout("software", "main", "chat", StateScope::Field)
            .unwrap(),
        None
    );
    assert_eq!(
        store
            .sprout("software", "main", "chat", StateScope::Project)
            .unwrap(),
        None
    );
    // A window id is one safe file name.
    assert!(
        store
            .save_sprout("software", "../x", "chat", StateScope::Window, json!(1))
            .is_err()
    );
    // A closed window forgets its state; the others keep theirs.
    store.forget_window("window-2").unwrap();
    assert_eq!(
        store
            .sprout("software", "window-2", "chat", StateScope::Window)
            .unwrap(),
        None
    );
    assert!(
        store
            .sprout("software", "main", "chat", StateScope::Window)
            .unwrap()
            .is_some()
    );
    // Uninstalling a sprout drops what it saved in every window.
    store.forget_sprout("software", "chat").unwrap();
    assert_eq!(
        store
            .sprout("software", "main", "chat", StateScope::Window)
            .unwrap(),
        None
    );
}

#[test]
fn fr4_the_tree_lists_folders_first_and_hides_ignored_files() {
    let f = fixture();
    let root = f.folder("p");
    write(&root, ".gitignore", "target/\n*.log\n");
    write(&root, "src/.gitignore", "generated.rs\n!keep.log\n");
    write(&root, "src/main.rs", "");
    write(&root, "src/generated.rs", "");
    write(&root, "src/keep.log", "");
    write(&root, "target/out", "");
    write(&root, "a.log", "");
    write(&root, "README.md", "");
    write(&root, ".git/info/exclude", "secret.txt\n");
    write(&root, "secret.txt", "");
    assert_eq!(names(&root, ""), ["src", ".gitignore", "README.md"]);
    assert_eq!(names(&root, "src"), [".gitignore", "keep.log", "main.rs"]);
    assert_eq!(list_dir(&root, "src").unwrap()[2].path, "src/main.rs");
}

#[test]
fn fr4_paths_that_leave_the_project_are_refused() {
    let f = fixture();
    let root = f.folder("p");
    f.folder("other");
    write(&root, ".git/config", "");
    for path in ["..", "../other", "a/../../other", "/etc", ".git"] {
        assert!(
            matches!(list_dir(&root, path), Err(ProjectsError::Outside(_))),
            "{path}"
        );
    }
}

#[cfg(unix)]
#[test]
fn fr4_a_symlink_out_of_the_project_is_neither_listed_nor_followed() {
    let f = fixture();
    let root = f.folder("p");
    let other = f.folder("other");
    write(&other, "secret", "");
    std::os::unix::fs::symlink(&other, root.join("out")).unwrap();
    assert!(names(&root, "").is_empty());
    assert!(matches!(
        list_dir(&root, "out"),
        Err(ProjectsError::Outside(_))
    ));
}

#[test]
fn fr6_kinds_and_submodules_are_detected() {
    let f = fixture();
    let root = f.folder("p");
    write(&root, ".git/HEAD", "");
    write(&root, "Cargo.toml", "");
    write(&root, "vendor/lib/x", "");
    write(
        &root,
        ".gitmodules",
        "[submodule \"lib\"]\n\tpath = vendor/lib\n[submodule \"bad\"]\n\tpath = ../p\n",
    );
    let mut projects = Projects::new(f.paths.clone());
    let id = projects.open("main", "software", &root).unwrap();
    let project = projects.get("main", &id).unwrap();
    assert_eq!(project.kinds, ["git", "cargo"]);
    assert_eq!(project.nested, ["vendor/lib"]);
    assert!(matches!(
        projects.open("main", "software", &root.join("Cargo.toml")),
        Err(ProjectsError::NotFolder(_))
    ));
}

#[test]
fn fr10_file_search_follows_the_tree_s_ignore_rules_and_is_bounded() {
    let f = fixture();
    let root = f.folder("p");
    // An ignore file above the project must not count.
    write(root.parent().unwrap(), ".gitignore", "*.rs\n");
    write(&root, ".gitignore", "target/\n");
    write(&root, "src/main.rs", "");
    write(&root, "target/out", "");
    write(&root, ".git/HEAD", "");
    write(&root, ".env", "");
    assert_eq!(
        list_files(&root, 100).unwrap(),
        [".env", ".gitignore", "src/main.rs"]
    );
    assert_eq!(list_files(&root, 2).unwrap().len(), 2);
}

#[test]
fn fr6_a_field_with_no_project_remembers_its_last_sprout_too() {
    let f = fixture();
    let store = StateStore::new(f.paths.clone());
    // Nothing yet: the field shows its own page.
    assert_eq!(store.remembered_focus("software", None).unwrap(), None);
    store.remember_focus("software", None, "tend").unwrap();
    store
        .remember_focus("software", Some("aaaa"), "graft")
        .unwrap();
    assert_eq!(
        store.remembered_focus("software", None).unwrap().as_deref(),
        Some("tend")
    );
    // A project's own memory is separate from the no-project one, and from another field's.
    assert_eq!(
        store
            .remembered_focus("software", Some("aaaa"))
            .unwrap()
            .as_deref(),
        Some("graft")
    );
    assert_eq!(store.remembered_focus("streaming", None).unwrap(), None);
    // Taking the sprout away from the field forgets it there as well.
    store.forget_sprout("software", "tend").unwrap();
    assert_eq!(store.remembered_focus("software", None).unwrap(), None);
    assert_eq!(
        store
            .remembered_focus("software", Some("aaaa"))
            .unwrap()
            .as_deref(),
        Some("graft")
    );
}
