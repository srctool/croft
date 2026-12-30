// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The L1 sample sprouts (Roadmap › L1 sample sprouts): packed from their folders with a
//! throwaway key, installed, configured and removed the way a user would.

#![allow(clippy::unwrap_used)]

mod support;

use std::fs;
use std::path::{Path, PathBuf};

use croft_core::dock::Dock;
use croft_core::fields::{FieldSpec, Fields};
use croft_core::installer::{self, Choice};
use croft_core::lifecycle::workbench;
use croft_core::manage;
use croft_core::package::Confirmed;
use croft_core::paths::Paths;
use croft_core::sprouts::{NoSecrets, Sprouts};

fn folder(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../sprouts")
        .join(name)
}

/// Every file a package of the sprout holds. The sidecar and its `[sidecar]` table are left out:
/// building one isn't part of these tests (the Clock's own tests run its sidecar).
fn pack(name: &str) -> Vec<u8> {
    let source = folder(name);
    let manifest = fs::read_to_string(source.join("sprout.toml")).unwrap();
    let mut doc: toml_edit::DocumentMut = manifest.parse().unwrap();
    doc.remove("sidecar");
    let (report, _) = croft_protocol::manifest::validate_toml(&doc.to_string());
    assert!(
        report.is_valid(),
        "{name}: {:?}",
        report.errors().collect::<Vec<_>>()
    );

    let mut builder = support::Builder::new("replaced", "0.0.0");
    builder.files.clear();
    builder.manifest(&doc.to_string());
    let mut stack = vec![source.join("views")];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let name = path.strip_prefix(&source).unwrap();
                let name = name.to_str().unwrap().replace('\\', "/");
                builder.file(&name, &fs::read(&path).unwrap());
            }
        }
    }
    for file in ["icon.svg", "icon-art.svg"] {
        builder.file(file, &fs::read(source.join(file)).unwrap());
    }
    builder.signed(&support::key()).build()
}

struct World {
    root: tempfile::TempDir,
    paths: Paths,
    field: String,
}

impl World {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths::under(&root.path().join("croft"));
        let field = Fields::new(paths.clone())
            .create(FieldSpec::blank())
            .unwrap()
            .id;
        Self { root, paths, field }
    }

    fn install(&self, name: &str, parts: &[&str]) -> String {
        let file = self.root.path().join(format!("{name}.sprout"));
        fs::write(&file, pack(name)).unwrap();
        let review = installer::inspect(&self.paths, &file).unwrap();
        installer::install(
            &self.paths,
            &file,
            &review.digest,
            &self.field,
            &Choice {
                parts: parts.iter().map(ToString::to_string).collect(),
                confirmed: Confirmed {
                    new_key: true,
                    ..Confirmed::default()
                },
                allow_downgrade: false,
                computer: false,
            },
        )
        .unwrap()
    }

    fn views(&self, id: &str) -> Vec<String> {
        workbench(&Sprouts::new(self.paths.clone()), &self.field, id)
            .unwrap()
            .views
            .into_iter()
            .map(|view| view.id)
            .collect()
    }

    fn dock(&self) -> Vec<String> {
        Dock::new(self.paths.clone())
            .items(&self.field)
            .unwrap()
            .into_iter()
            .map(|item| {
                assert!(item.icon.is_some(), "{} has an icon", item.name);
                item.name
            })
            .collect()
    }
}

#[test]
fn roadmap_l1_notes_installs_with_a_part_choice_and_turning_off_preview_removes_its_view() {
    let world = World::new();
    let id = world.install("sample-notes", &["list"]);
    assert_eq!(world.views(&id), ["list"]);
    manage::set_parts(
        &world.paths,
        &world.field,
        &id,
        &["list".into(), "preview".into()],
    )
    .unwrap();
    assert_eq!(world.views(&id), ["list", "preview"]);
    manage::set_parts(&world.paths, &world.field, &id, &["list".into()]).unwrap();
    assert_eq!(world.views(&id), ["list"]);
}

#[test]
fn roadmap_l1_two_samples_get_two_icons_and_uninstalling_removes_one_whole() {
    let world = World::new();
    let notes = world.install("sample-notes", &["list", "preview"]);
    world.install("sample-clock", &["clock"]);
    assert_eq!(world.dock(), ["Clock", "Notes"]);

    let installed = world.paths.sprouts_dir().join(&notes);
    assert!(installed.exists());
    Sprouts::new(world.paths.clone())
        .uninstall(&notes, &NoSecrets)
        .unwrap();
    assert_eq!(world.dock(), ["Clock"]);
    assert!(!installed.exists());
}
