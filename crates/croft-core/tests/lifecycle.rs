// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The workbench a focused sprout gets (FR-5) and what is expected of its memory (FR-27).

#![allow(clippy::unwrap_used)]

use std::fs;

use croft_core::fields::{FieldSpec, Fields};
use croft_core::lifecycle::{Area, workbench};
use croft_core::paths::Paths;
use croft_core::projects::{StateScope, StateStore};
use croft_core::sprouts::{NoSecrets, Sprouts};

struct World {
    _root: tempfile::TempDir,
    paths: Paths,
    field: String,
    sources: tempfile::TempDir,
}

impl World {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths::under(root.path());
        let field = Fields::new(paths.clone())
            .create(FieldSpec::blank())
            .unwrap()
            .id;
        Self {
            _root: root,
            paths,
            field,
            sources: tempfile::tempdir().unwrap(),
        }
    }

    /// A dev-mode sprout enabled in the field; `extra` is appended to its manifest.
    fn sprout(&self, name: &str, extra: &str) -> String {
        let id = format!("test.{name}");
        let folder = self.sources.path().join(&id);
        fs::create_dir_all(&folder).unwrap();
        fs::write(
            folder.join("sprout.toml"),
            format!(
                "id = \"{id}\"\nname = \"{name}\"\nversion = \"1.0.0\"\napi = \"^0.7\"\n\
                 license = \"Apache-2.0\"\n{extra}"
            ),
        )
        .unwrap();
        for file in ["list.html", "side.html", "preview.html"] {
            fs::write(folder.join(file), "<!doctype html>").unwrap();
        }
        let sprouts = Sprouts::new(self.paths.clone());
        sprouts.add_dev(&folder).unwrap();
        sprouts.enable(&self.field, &id).unwrap();
        id
    }
}

const PARTS: &str = r#"
[[parts]]
id = "list"
required = true
memory = { views = "30MB" }

[[parts]]
id = "preview"
default = false
memory = { views = "40MB" }

[scope]
state = "field"

[workbench]
# ADR-71: Croft draws no file tree, so this old key is ignored and the workbench is the same.
fileTree = "replace"
layout = ["side:side"]

[[contributes.views]]
id = "list"
part = "list"
entry = "list.html"

[[contributes.views]]
id = "side"
part = "list"
entry = "side.html"

[[contributes.views]]
id = "preview"
part = "preview"
area = "bottom"
entry = "preview.html"
"#;

#[test]
fn fr5_the_workbench_holds_the_views_of_the_parts_that_are_on() {
    let world = World::new();
    let id = world.sprout("notes", PARTS);
    let sprouts = Sprouts::new(world.paths.clone());

    let bench = workbench(&sprouts, &world.field, &id).unwrap();
    let placed: Vec<_> = bench
        .views
        .iter()
        .map(|v| (v.id.as_str(), v.area))
        .collect();
    assert_eq!(placed, [("list", Area::Main), ("side", Area::Side)]);
    assert_eq!(bench.scope, StateScope::Field);
    assert_eq!(bench.expected_mb, 30);
    assert!(!bench.keep_alive);

    sprouts
        .set_parts(&world.field, &id, &["list".into(), "preview".into()])
        .unwrap();
    let bench = workbench(&sprouts, &world.field, &id).unwrap();
    assert_eq!(bench.views[2].area, Area::Bottom);
    assert_eq!(bench.expected_mb, 70);
}

#[test]
fn nfr_5_picture_in_picture_follows_the_parts_that_ask_and_are_on() {
    let world = World::new();
    let plain = world.sprout(
        "plain",
        "[[contributes.views]]\nid = \"list\"\npart = \"main\"\nentry = \"list.html\"\n",
    );
    let player = world.sprout(
        "player",
        r#"
[[parts]]
id = "list"
required = true

[[parts]]
id = "video"
default = false
permissions = { ui = { pictureInPicture = true } }

[[contributes.views]]
id = "list"
part = "list"
entry = "list.html"
"#,
    );
    let sprouts = Sprouts::new(world.paths.clone());
    let pip = |id: &str| {
        workbench(&sprouts, &world.field, id)
            .unwrap()
            .picture_in_picture
    };

    assert!(!pip(&plain), "a sprout that doesn't ask gets none");
    assert!(!pip(&player), "the part that asks is off");
    sprouts
        .set_parts(&world.field, &player, &["list".into(), "video".into()])
        .unwrap();
    assert!(pip(&player), "the part that asks is on");
    sprouts
        .set_parts(&world.field, &player, &["list".into()])
        .unwrap();
    assert!(!pip(&player), "turning the part off takes it back");
}

#[test]
fn fr27_a_sprout_that_declares_no_memory_is_counted_per_view() {
    let world = World::new();
    let id = world.sprout(
        "clock",
        "[[contributes.views]]\nid = \"list\"\npart = \"main\"\nentry = \"list.html\"\n",
    );
    let bench = workbench(&Sprouts::new(world.paths.clone()), &world.field, &id).unwrap();
    // A sprout without parts has the implicit part `main`.
    assert_eq!(bench.views.len(), 1);
    assert_eq!(bench.expected_mb, 50);
    assert_eq!(bench.scope, StateScope::Project);
}

#[test]
fn fr6_the_manifests_window_scope_is_honoured_not_read_as_field() {
    let world = World::new();
    let manifest = PARTS.replace("state = \"field\"", "state = \"window\"");
    let id = world.sprout("windowed", &manifest);
    let sprouts = Sprouts::new(world.paths.clone());
    assert_eq!(
        workbench(&sprouts, &world.field, &id).unwrap().scope,
        StateScope::Window
    );
}

#[test]
fn fr23_uninstalling_drops_the_state_the_sprout_saved() {
    let world = World::new();
    let gone = world.sprout("gone", "");
    let stays = world.sprout("stays", "");
    let store = StateStore::new(world.paths.clone());
    for sprout in [&gone, &stays] {
        for scope in [StateScope::Project, StateScope::Field] {
            store
                .save_sprout(&world.field, "p1", sprout, scope, serde_json::json!(1))
                .unwrap();
        }
    }
    let mut state = store.load(&world.field, "p1").unwrap();
    state.focused_sprout = Some(gone.clone());
    store.save(&world.field, "p1", &state).unwrap();

    Sprouts::new(world.paths.clone())
        .uninstall(&gone, &NoSecrets)
        .unwrap();

    for scope in [StateScope::Project, StateScope::Field] {
        assert_eq!(
            store.sprout(&world.field, "p1", &gone, scope).unwrap(),
            None
        );
        assert!(
            store
                .sprout(&world.field, "p1", &stays, scope)
                .unwrap()
                .is_some()
        );
    }
    assert_eq!(store.load(&world.field, "p1").unwrap().focused_sprout, None);
}
