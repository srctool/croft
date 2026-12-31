// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The sprout dock's model (FR-3): who gets an icon, in which order, and what each field keeps.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;

use croft_core::dock::{Dock, DockPrefs};
use croft_core::fields::{FieldSpec, Fields};
use croft_core::paths::Paths;
use croft_core::sprouts::Sprouts;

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
    fn sprout(&self, name: &str, extra: &str, files: &[(&str, &str)]) -> String {
        let id = format!("test.{}", name.to_lowercase());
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
        for (path, text) in files {
            write(&folder, path, text);
        }
        let sprouts = Sprouts::new(self.paths.clone());
        sprouts.add_dev(&folder).unwrap();
        sprouts.enable(&self.field, &id).unwrap();
        id
    }

    fn dock(&self) -> Dock {
        Dock::new(self.paths.clone())
    }

    fn names(&self, field: &str) -> Vec<String> {
        let items = self.dock().items(field).unwrap();
        items.into_iter().map(|item| item.name).collect()
    }
}

fn write(folder: &Path, path: &str, text: &str) {
    let path = folder.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

const COMPANION: &str = "\n[[parts]]\nid = \"main\"\nrequired = true\n\n\
    [[contributes.companions]]\npart = \"main\"\nview = \"mirror\"\n";

#[test]
fn fr3_companion_only_sprouts_have_no_dock_icon() {
    let world = World::new();
    world.sprout("Notes", "", &[]);
    world.sprout("Mirror", COMPANION, &[]);
    world.sprout(
        "Devices",
        // ADR-71: the old `fileTree` key is ignored; the sprout still installs and lists.
        &format!("\n[workbench]\nfileTree = \"hide\"\n{COMPANION}"),
        &[],
    );

    assert_eq!(world.names(&world.field), ["Devices", "Notes"]);
}

#[test]
fn fr3_reorder_persists_per_field_and_new_sprouts_go_last() {
    let world = World::new();
    let clock = world.sprout("Clock", "", &[]);
    let notes = world.sprout("Notes", "", &[]);
    assert_eq!(world.names(&world.field), ["Clock", "Notes"]);

    let prefs = DockPrefs {
        order: vec![notes.clone(), clock.clone()],
        ..DockPrefs::default()
    };
    world.dock().set_prefs(&world.field, &prefs).unwrap();
    world.sprout("Abacus", "", &[]);
    assert_eq!(world.names(&world.field), ["Notes", "Clock", "Abacus"]);

    // Another field keeps its own order.
    let other = Fields::new(world.paths.clone())
        .create(FieldSpec {
            name: "Other".into(),
            ..FieldSpec::blank()
        })
        .unwrap()
        .id;
    let sprouts = Sprouts::new(world.paths.clone());
    for id in [&clock, &notes] {
        sprouts.enable(&other, id).unwrap();
    }
    assert_eq!(world.names(&other), ["Clock", "Notes"]);
}

#[test]
fn fr3_order_and_button_position_are_kept_with_the_sprouts() {
    let world = World::new();
    let id = world.sprout("Clock", "", &[]);
    assert_eq!(
        world.dock().prefs(&world.field).unwrap(),
        DockPrefs::default()
    );

    let prefs = DockPrefs {
        order: vec![id.clone()],
        position: Some((0.25, 0.5)),
    };
    world.dock().set_prefs(&world.field, &prefs).unwrap();
    assert_eq!(world.dock().prefs(&world.field).unwrap(), prefs);

    // Writing the dock leaves the field's sprouts alone, and the other way round.
    let sprouts = Sprouts::new(world.paths.clone());
    assert_eq!(sprouts.enabled_in(&world.field).unwrap().len(), 1);
    sprouts.disable(&world.field, &id).unwrap();
    assert_eq!(world.dock().prefs(&world.field).unwrap(), prefs);
}

#[test]
fn fr3_a_position_off_the_window_is_brought_back() {
    let world = World::new();
    let prefs = DockPrefs {
        position: Some((4.0, -1.0)),
        ..DockPrefs::default()
    };
    world.dock().set_prefs(&world.field, &prefs).unwrap();
    assert_eq!(
        world.dock().prefs(&world.field).unwrap().position,
        Some((1.0, 0.0))
    );
}

#[test]
fn fr3_the_icon_is_the_sprouts_own_svg_and_never_from_outside_it() {
    let world = World::new();
    fs::write(world.sources.path().join("secret.svg"), "<svg>secret</svg>").unwrap();
    world.sprout("Good", "icon = \"icon.svg\"\n", &[("icon.svg", "<svg/>")]);
    world.sprout("Escape", "icon = \"../secret.svg\"\n", &[]);
    world.sprout("Missing", "icon = \"icon.svg\"\n", &[]);
    world.sprout("Raster", "icon = \"icon.png\"\n", &[("icon.png", "png")]);

    let icons: Vec<(String, Option<String>)> = world
        .dock()
        .items(&world.field)
        .unwrap()
        .into_iter()
        .map(|item| (item.name, item.icon))
        .collect();
    assert_eq!(
        icons,
        [
            ("Escape".to_owned(), None),
            ("Good".to_owned(), Some("<svg/>".to_owned())),
            ("Missing".to_owned(), None),
            ("Raster".to_owned(), None),
        ]
    );
}

#[test]
fn fr3_the_art_is_read_with_the_same_checks_as_the_icon() {
    let world = World::new();
    fs::write(world.sources.path().join("secret.svg"), "<svg>secret</svg>").unwrap();
    let big = "x".repeat(64 * 1024 + 1);
    let art = "icon_art = \"art.svg\"\n";
    world.sprout("Big", art, &[("art.svg", &big)]);
    world.sprout("Escape", "icon_art = \"../secret.svg\"\n", &[]);
    world.sprout("Good", art, &[("art.svg", "<svg/>")]);
    world.sprout("Raster", "icon_art = \"art.png\"\n", &[("art.png", "png")]);

    let found: Vec<(String, Option<String>)> = world
        .dock()
        .items(&world.field)
        .unwrap()
        .into_iter()
        .map(|item| (item.name, item.icon_art))
        .collect();
    assert_eq!(
        found,
        [
            ("Big".to_owned(), None),
            ("Escape".to_owned(), None),
            ("Good".to_owned(), Some("<svg/>".to_owned())),
            ("Raster".to_owned(), None),
        ]
    );
}

#[test]
fn fr62_every_sprout_is_offered_in_every_field_and_says_whether_it_needs_a_project() {
    let world = World::new();
    world.sprout("Plain", "", &[]);
    world.sprout(
        "Both",
        "\n[field]\nmodes = [\"project\", \"general\"]\n",
        &[],
    );
    world.sprout("OnlyGeneral", "\n[field]\nmodes = [\"general\"]\n", &[]);
    world.sprout("Needs", "\n[field]\nneedsProject = true\n", &[]);
    world.sprout("Free", "\n[field]\nneedsProject = false\n", &[]);
    // `needsProject` wins over the older `modes`; `general` in `modes` means no project needed.
    world.sprout(
        "Wins",
        "\n[field]\nneedsProject = true\nmodes = [\"general\"]\n",
        &[],
    );
    let found: Vec<(String, bool)> = world
        .dock()
        .items(&world.field)
        .unwrap()
        .into_iter()
        .map(|item| (item.name, item.needs_project))
        .collect();
    assert_eq!(
        found,
        [
            ("Both".to_owned(), false),
            ("Free".to_owned(), false),
            ("Needs".to_owned(), true),
            ("OnlyGeneral".to_owned(), false),
            ("Plain".to_owned(), true),
            ("Wins".to_owned(), true),
        ]
    );
}
