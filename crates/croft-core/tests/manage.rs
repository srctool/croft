// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The Sprouts page and Configure parts (FR-21, FR-23; H14, H16).

#![allow(clippy::unwrap_used)]

mod support;

use std::fs;
use std::path::PathBuf;

use croft_core::fields::{FieldSpec, Fields};
use croft_core::installer::{self, Choice};
use croft_core::lifecycle::workbench;
use croft_core::manage::{self, Signer};
use croft_core::package::Confirmed;
use croft_core::paths::Paths;
use croft_core::sprouts::Sprouts;

struct World {
    root: tempfile::TempDir,
    paths: Paths,
}

impl World {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths::under(root.path());
        Self { root, paths }
    }

    fn field(&self, name: &str) -> String {
        let mut spec = FieldSpec::blank();
        spec.name = name.into();
        Fields::new(self.paths.clone()).create(spec).unwrap().id
    }

    /// A dev folder with a required part `list` and an optional part `preview`.
    fn dev(&self, name: &str) -> PathBuf {
        let folder = self.root.path().join("src").join(name);
        fs::create_dir_all(&folder).unwrap();
        fs::write(
            folder.join("sprout.toml"),
            format!(
                r#"id = "test.{name}"
name = "{name}"
version = "1.0.0"
api = "^0.7"
license = "Apache-2.0"
icon = "icon.svg"
icon_art = "art.svg"

[[parts]]
id = "list"
title = "List"
required = true

[[parts]]
id = "preview"
title = "Preview"
default = true
permissions = {{ network = ["example.com"] }}

[[contributes.views]]
id = "list"
part = "list"
entry = "list.html"

[[contributes.views]]
id = "preview"
part = "preview"
entry = "preview.html"

[[contributes.commands]]
id = "test.{name}.show"
part = "preview"
title = "Show preview"
"#
            ),
        )
        .unwrap();
        for file in ["list.html", "preview.html"] {
            fs::write(folder.join(file), "<!doctype html>").unwrap();
        }
        fs::write(folder.join("icon.svg"), "<svg/>").unwrap();
        fs::write(folder.join("art.svg"), "<svg>art</svg>").unwrap();
        folder
    }

    fn install(&self, field: &str, name: &str) -> String {
        let folder = self.dev(name);
        let sprouts = Sprouts::new(self.paths.clone());
        sprouts.add_dev(&folder).unwrap();
        let id = format!("test.{name}");
        sprouts.enable(field, &id).unwrap();
        id
    }
}

#[test]
fn fr23_turning_a_part_off_removes_its_views_and_commands_without_reinstalling() {
    let world = World::new();
    let field = world.field("Work");
    let id = world.install(&field, "notes");
    let sprouts = Sprouts::new(world.paths.clone());
    let views = || -> Vec<String> {
        workbench(&sprouts, &field, &id)
            .unwrap()
            .views
            .into_iter()
            .map(|v| v.id)
            .collect()
    };
    assert_eq!(views(), ["list", "preview"]);
    let installed = sprouts.get(&id).unwrap();

    manage::set_parts(&world.paths, &field, &id, &["list".into()]).unwrap();
    assert_eq!(views(), ["list"]);
    let left = sprouts.contributions(&field, &id).unwrap();
    assert_eq!(left["commands"].as_array().map(Vec::len), Some(0));
    assert_eq!(sprouts.get(&id).unwrap(), installed);
}

#[test]
fn fr21_configure_parts_lists_what_each_part_asks() {
    let world = World::new();
    let field = world.field("Work");
    let id = world.install(&field, "notes");
    let found = manage::parts(&world.paths, &field, &id).unwrap();
    assert_eq!(found.on, Some(vec!["list".into(), "preview".into()]));
    assert!(found.parts[0].permissions.is_empty());
    assert_eq!(found.parts[1].permissions, ["Connect to: example.com"]);
    let other = world.field("Home");
    assert_eq!(manage::parts(&world.paths, &other, &id).unwrap().on, None);
}

#[test]
fn fr23_choosing_parts_turns_a_sprout_on_in_this_field_only() {
    let world = World::new();
    let work = world.field("Work");
    let home = world.field("Home");
    let id = world.install(&work, "notes");

    // A part that doesn't exist leaves the field as it was.
    assert!(manage::set_parts(&world.paths, &home, &id, &["nope".into()]).is_err());
    assert!(manage::page(&world.paths, &home).unwrap().here.is_empty());

    manage::set_parts(&world.paths, &home, &id, &["list".into()]).unwrap();
    assert_eq!(
        manage::page(&world.paths, &home).unwrap().here[0].parts,
        ["List"]
    );
    assert_eq!(
        manage::page(&world.paths, &work).unwrap().here[0].parts,
        ["List", "Preview"]
    );
}

#[test]
fn fr23_the_page_splits_sprouts_on_here_from_the_others() {
    let world = World::new();
    let work = world.field("Work");
    let home = world.field("Home");
    let mine = world.install(&work, "mine");
    let theirs = world.install(&home, "theirs");

    let page = manage::page(&world.paths, &work).unwrap();
    assert_eq!(page.here.len(), 1);
    assert_eq!(page.here[0].id, mine);
    assert_eq!(page.here[0].signer, Signer::Dev);
    assert_eq!(page.here[0].icon.as_deref(), Some("<svg/>"));
    assert_eq!(page.here[0].icon_art.as_deref(), Some("<svg>art</svg>"));
    assert!(page.here[0].elsewhere.is_empty());
    assert_eq!(page.others[0].id, theirs);
    assert_eq!(page.others[0].elsewhere, ["Home"]);
    assert!(page.others[0].parts.is_empty());
}

#[test]
fn fr21_an_installed_package_shows_the_key_it_was_signed_with_and_its_icon() {
    let world = World::new();
    let field = world.field("Work");
    let key = support::key();
    let mut builder = support::Builder::new("test.signed", "1.0.0");
    let manifest = support::manifest("test.signed", "1.0.0", "^0.7", false).replace(
        "license = \"MIT\"",
        "license = \"MIT\"\nicon = \"icon.svg\"",
    );
    builder
        .manifest(&manifest)
        .file("icon.svg", b"<svg/>")
        .signed(&key);
    let file = world.root.path().join("signed.sprout");
    fs::write(&file, builder.build()).unwrap();

    let review = installer::inspect(&world.paths, &file).unwrap();
    assert_eq!(review.icon.as_deref(), Some("<svg/>"));
    installer::install(
        &world.paths,
        &file,
        &review.digest,
        &field,
        &Choice {
            parts: vec!["main".into()],
            confirmed: Confirmed {
                new_key: true,
                ..Confirmed::default()
            },
            allow_downgrade: false,
            computer: false,
        },
    )
    .unwrap();
    let page = manage::page(&world.paths, &field).unwrap();
    assert!(matches!(&page.here[0].signer, Signer::Key(k) if !k.is_empty()));
}

#[test]
fn us_6_a_grant_is_shown_in_plain_words() {
    assert_eq!(
        manage::grant_words("network:api.example.com"),
        "Connect to api.example.com"
    );
    assert_eq!(manage::grant_words("process:cargo"), "Run cargo");
    assert_eq!(
        manage::grant_words("system.open"),
        "Open files in your computer's default apps"
    );
}
