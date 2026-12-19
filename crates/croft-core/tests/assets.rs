// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The asset service (L2-13, ADR-63): `.croft/assets.lock` follows renames made through the host
//! while no sprout is running, files moved outside Croft are found again by content, and the
//! lock keeps what it doesn't know.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;
use std::sync::Arc;

use croft_core::api::{Api, Endpoint, Origin};
use croft_core::assets::{AssetsError, Lock, MAX_DEPTH, hash_file};
use croft_core::broker::Broker;
use croft_core::fields::{FieldSpec, Fields};
use croft_core::paths::Paths;
use croft_core::projects::Project;
use croft_core::sprouts::Sprouts;
use serde_json::{Value, json};

fn project() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("project");
    fs::create_dir_all(root.join("design/icons")).unwrap();
    fs::write(
        root.join("design/icons/loader.petal.json"),
        "{\"loader\":1}",
    )
    .unwrap();
    fs::write(root.join("design/icons/check.petal.json"), "{\"check\":1}").unwrap();
    (dir, root)
}

fn lock_with(root: &Path) -> Lock {
    let mut lock = Lock::default();
    lock.register(root, "a1", "design/icons/loader.petal.json", "petal", None)
        .unwrap();
    lock.register(
        root,
        "b2",
        "design/icons/check.petal.json",
        "petal",
        Some("a1"),
    )
    .unwrap();
    lock
}

#[test]
fn adr_63_the_lock_round_trips_and_keeps_what_it_does_not_know() {
    let (_dir, root) = project();
    let mut lock = lock_with(&root);
    lock.save(&root).unwrap();
    let text = fs::read_to_string(root.join(".croft/assets.lock")).unwrap();
    assert!(text.contains("version = 1"));
    assert!(text.contains("sha256:"));

    // A newer host or sprout wrote a key this one doesn't know: it stays.
    let edited = text.replace("kind = \"petal\"\n", "kind = \"petal\"\nartboards = 3\n");
    fs::write(root.join(".croft/assets.lock"), edited).unwrap();
    lock = Lock::load(&root).unwrap();
    lock.rename("design/icons/loader.petal.json", "design/loader.petal.json")
        .unwrap();
    lock.save(&root).unwrap();
    let after = fs::read_to_string(root.join(".croft/assets.lock")).unwrap();
    assert!(after.contains("artboards = 3"));
    assert_eq!(
        Lock::load(&root).unwrap().resolve("a1"),
        Some("design/loader.petal.json")
    );
}

#[test]
fn adr_63_a_lock_from_a_newer_croft_is_read_but_never_written() {
    let (_dir, root) = project();
    fs::create_dir_all(root.join(".croft")).unwrap();
    fs::write(root.join(".croft/assets.lock"), "version = 2\n").unwrap();
    let lock = Lock::load(&root).unwrap();
    assert!(matches!(lock.save(&root), Err(AssetsError::Newer(2))));
}

#[test]
fn adr_63_a_renamed_folder_moves_every_asset_under_it() {
    let (_dir, root) = project();
    let mut lock = lock_with(&root);
    assert_eq!(lock.rename("design/icons", "design/glyphs").unwrap(), 2);
    assert_eq!(lock.resolve("b2"), Some("design/glyphs/check.petal.json"));
    // A name that only starts the same is not under it.
    assert_eq!(lock.rename("design/gly", "x").unwrap(), 0);
}

#[test]
fn adr_63_a_path_outside_the_project_is_refused() {
    let (_dir, root) = project();
    let mut lock = Lock::default();
    for path in ["../x", "/etc/passwd", "a/../../x"] {
        assert!(
            matches!(
                lock.register(&root, "z", path, "petal", None),
                Err(AssetsError::Outside)
            ),
            "{path}"
        );
    }
    assert!(matches!(
        lock.rename("a", "../b"),
        Err(AssetsError::Outside)
    ));
}

#[test]
fn adr_63_a_cycle_or_a_chain_past_sixteen_is_refused() {
    let (_dir, root) = project();
    let mut lock = lock_with(&root);
    // b2 comes from a1, so a1 can't come from b2.
    assert!(matches!(
        lock.register(
            &root,
            "a1",
            "design/icons/loader.petal.json",
            "petal",
            Some("b2")
        ),
        Err(AssetsError::Cycle)
    ));
    assert!(matches!(
        lock.register(
            &root,
            "a1",
            "design/icons/loader.petal.json",
            "petal",
            Some("a1")
        ),
        Err(AssetsError::Cycle)
    ));
    let mut chain = Lock::default();
    let mut previous: Option<String> = None;
    let mut refused = false;
    for n in 0..=MAX_DEPTH + 2 {
        let id = format!("n{n}");
        match chain.register(
            &root,
            &id,
            "design/icons/check.petal.json",
            "petal",
            previous.as_deref(),
        ) {
            Ok(()) => previous = Some(id),
            Err(AssetsError::Cycle) => {
                refused = true;
                break;
            }
            Err(e) => panic!("{e}"),
        }
    }
    assert!(refused);
}

#[test]
fn adr_63_a_file_moved_outside_croft_is_found_again_by_content() {
    let (_dir, root) = project();
    let mut lock = lock_with(&root);
    fs::create_dir_all(root.join("moved")).unwrap();
    fs::rename(
        root.join("design/icons/loader.petal.json"),
        root.join("moved/anim.petal.json"),
    )
    .unwrap();
    let report = lock.reconcile(&root).unwrap();
    assert_eq!(
        report.moved,
        [(
            "a1".to_owned(),
            "design/icons/loader.petal.json".to_owned(),
            "moved/anim.petal.json".to_owned()
        )]
    );
    assert!(report.missing.is_empty());
    assert_eq!(lock.resolve("a1"), Some("moved/anim.petal.json"));

    // Gone for good: reported missing, and kept in the lock so Relink can fix it.
    fs::remove_file(root.join("design/icons/check.petal.json")).unwrap();
    let report = lock.reconcile(&root).unwrap();
    assert_eq!(report.missing, ["b2"]);
    assert!(lock.resolve("b2").is_some());
}

#[test]
fn adr_63_two_files_with_the_same_content_are_left_for_the_user_to_relink() {
    let (_dir, root) = project();
    let mut lock = lock_with(&root);
    fs::remove_file(root.join("design/icons/loader.petal.json")).unwrap();
    fs::write(root.join("one.petal.json"), "{\"loader\":1}").unwrap();
    fs::write(root.join("two.petal.json"), "{\"loader\":1}").unwrap();
    assert_eq!(lock.reconcile(&root).unwrap().missing, ["a1"]);
    assert_eq!(
        Lock::find_by_content(&root, &hash_file(&root.join("one.petal.json")).unwrap())
            .unwrap()
            .len(),
        2
    );
    lock.relink(&root, "a1", "two.petal.json").unwrap();
    assert_eq!(lock.resolve("a1"), Some("two.petal.json"));
}

struct World {
    root: tempfile::TempDir,
    api: Api,
    field: String,
    project: Project,
}

impl World {
    fn new() -> Self {
        let (dir, folder) = project();
        let paths = Paths::under(&dir.path().join("croft"));
        let field = Fields::new(paths.clone())
            .create(FieldSpec::blank())
            .unwrap()
            .id;
        let api = Api::new(paths.clone(), Arc::new(Broker::new(paths.clone())));
        let sprout = dir.path().join("petal");
        fs::create_dir_all(&sprout).unwrap();
        fs::write(
            sprout.join("sprout.toml"),
            "id = \"test.petal\"\nname = \"petal\"\nversion = \"1.0.0\"\napi = \"^0.3\"\nlicense = \"Apache-2.0\"\n\n\
             [[parts]]\nid = \"main\"\nrequired = true\npermissions = { fs = { read = [\"project\"], write = [\"project\"] } }\n",
        )
        .unwrap();
        let sprouts = Sprouts::new(paths);
        sprouts.add_dev(&sprout).unwrap();
        sprouts.enable(&field, "test.petal").unwrap();
        Self {
            project: Project {
                id: "p1".into(),
                root: folder,
                name: "demo".into(),
                kinds: Vec::new(),
                nested: Vec::new(),
            },
            api,
            field,
            root: dir,
        }
    }

    fn rename(&self, from: &str, to: &str) -> Result<Value, i32> {
        self.api
            .call(
                &Origin {
                    field: &self.field,
                    sprout: "test.petal",
                    endpoint: Endpoint::View,
                    project: Some(&self.project),
                    open: std::slice::from_ref(&self.project),
                },
                "fs.rename",
                &json!({ "from": format!("croft://local/p1/{from}"), "to": format!("croft://local/p1/{to}") }),
            )
            .map_err(|e| e.code)
    }
}

#[test]
fn adr_63_a_rename_through_the_host_updates_the_lock_with_no_sprout_running() {
    let world = World::new();
    let root = &world.project.root;
    lock_with(root).save(root).unwrap();
    // Nothing is running that owns the references: the rename is another sprout's, or an agent's.
    world
        .rename("design/icons/loader.petal.json", "design/loader.petal.json")
        .unwrap();
    // When the owner wakes, it resolves its reference through the lock.
    let lock = Lock::load(root).unwrap();
    assert_eq!(lock.resolve("a1"), Some("design/loader.petal.json"));
    assert_eq!(lock.resolve("b2"), Some("design/icons/check.petal.json"));
    let _ = &world.root;
}

#[test]
fn adr_63_a_project_that_never_used_assets_gets_no_lock_from_a_rename() {
    let world = World::new();
    world
        .rename("design/icons/loader.petal.json", "design/loader.petal.json")
        .unwrap();
    assert!(!world.project.root.join(".croft/assets.lock").exists());
}
