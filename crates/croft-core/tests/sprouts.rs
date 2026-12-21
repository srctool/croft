// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! FR-21 to FR-23, US-2: inspect, commit, enable per field, turn a part off, uninstall, against
//! packages built here (see `support`).

mod support;

use std::fs;
use std::io;
use std::path::Path;
use std::sync::Mutex;

use croft_core::fields::{FieldSpec, Fields};
use croft_core::package::{Confirmed, Limits, Package, TrustStore};
use croft_core::paths::Paths;
use croft_core::projects::{StateScope, StateStore};
use croft_core::sprouts::{InstallKind, SecretStore, Sprouts};
use serde_json::json;
use support::{Builder, TARGET};
use tempfile::TempDir;

const UNSIGNED: Confirmed = Confirmed {
    unsigned: true,
    new_key: false,
    key_change: false,
};

/// A sprout with four parts: a required editor, a default terminal, a run part that needs both,
/// and a part that only works on Windows.
fn manifest(version: &str) -> String {
    format!(
        r#"id = "acme.code"
name = "Code"
version = "{version}"
api = "^0.7"
license = "MIT"

[[parts]]
id = "editor"
title = "Editor"
required = true
permissions = {{ fs = {{ read = ["project"], write = ["project"] }} }}

[[parts]]
id = "terminal"
title = "Terminal"
default = true
permissions = {{ terminal = true }}

[[parts]]
id = "run"
title = "Run"
needs = ["editor", "terminal"]
permissions = {{ process = ["cargo"] }}

[[parts]]
id = "winonly"
title = "Windows tools"
default = true
os = ["windows"]

[[contributes.views]]
id = "editor"
part = "editor"
entry = "views/editor.html"

[[contributes.views]]
id = "terminal"
part = "terminal"
entry = "views/terminal.html"

[[contributes.commands]]
id = "code.save"
part = "editor"
title = "Save"

[[contributes.commands]]
id = "code.run"
part = "run"
title = "Run"
"#
    )
}

struct Setup {
    _dir: TempDir,
    paths: Paths,
    sprouts: Sprouts,
    store: TrustStore,
}

fn setup() -> Setup {
    let dir = tempfile::tempdir().expect("tempdir");
    let paths = Paths::under(dir.path());
    // The sprouts of this test run as on Linux, whatever machine runs it.
    let sprouts = Sprouts::new(paths.clone()).for_os("linux");
    let store = TrustStore::load(&paths.trust_file()).expect("trust");
    Setup {
        _dir: dir,
        paths,
        sprouts,
        store,
    }
}

fn package(version: &str) -> Package {
    let mut builder = Builder::new("acme.code", version);
    builder.manifest(&manifest(version));
    Package::from_bytes(builder.build(), &Limits::default()).expect("package")
}

fn install(setup: &mut Setup, version: &str) -> croft_core::sprouts::Installed {
    setup
        .sprouts
        .install(&package(version), TARGET, UNSIGNED, false, &mut setup.store)
        .expect("installs")
}

fn field(setup: &Setup, name: &str) -> String {
    Fields::new(setup.paths.clone())
        .create(FieldSpec {
            name: name.to_owned(),
            ..FieldSpec::blank()
        })
        .expect("field")
        .id
}

#[derive(Default)]
struct FakeKeychain(Mutex<Vec<(String, String)>>);

impl SecretStore for FakeKeychain {
    fn forget(&self, field: &str, sprout: &str) -> io::Result<()> {
        self.0
            .lock()
            .expect("lock")
            .push((field.to_owned(), sprout.to_owned()));
        Ok(())
    }
}

fn names(parts: &[String]) -> Vec<&str> {
    parts.iter().map(String::as_str).collect()
}

#[test]
fn fr21_inspect_commit_enable_turn_a_part_off_and_uninstall() {
    let mut setup = setup();
    let field = field(&setup, "Software");

    // Inspect: nothing is written.
    let inspected = package("0.1.0");
    assert_eq!(inspected.parts.len(), 4);
    assert!(setup.sprouts.list().expect("list").is_empty());

    // Commit.
    let installed = install(&mut setup, "0.1.0");
    assert_eq!(installed.kind, InstallKind::New);
    let listed = setup.sprouts.get("acme.code").expect("installed");
    assert_eq!(
        (listed.name.as_str(), listed.version.as_str(), listed.dev),
        ("Code", "0.1.0", false)
    );

    // Enable in a field: required and default parts, minus what doesn't work here.
    let enabled = setup.sprouts.enable(&field, "acme.code").expect("enables");
    assert_eq!(names(&enabled.parts), ["editor", "terminal"]);
    assert_eq!(
        setup.sprouts.enabled_in(&field).expect("enabled"),
        vec![enabled]
    );

    // Turn a part off.
    let after = setup
        .sprouts
        .set_parts(&field, "acme.code", &["editor".to_owned()])
        .expect("parts");
    assert_eq!(names(&after.parts), ["editor"]);

    // Uninstall.
    let keychain = FakeKeychain::default();
    let cleaned = setup
        .sprouts
        .uninstall("acme.code", &keychain)
        .expect("uninstalls");
    assert_eq!(cleaned, std::slice::from_ref(&field));
    assert!(setup.sprouts.list().expect("list").is_empty());
    assert!(
        setup
            .sprouts
            .enabled_in(&field)
            .expect("enabled")
            .is_empty()
    );
    assert!(!setup.paths.sprouts_dir().join("acme.code").exists());
}

#[test]
fn fr21_unchecking_a_part_removes_its_permissions_from_the_list() {
    let mut setup = setup();
    let field = field(&setup, "Software");
    install(&mut setup, "0.1.0");
    setup.sprouts.enable(&field, "acme.code").expect("enables");
    let parts_with = |permissions: Vec<(String, serde_json::Value)>| {
        permissions
            .into_iter()
            .map(|(part, _)| part)
            .collect::<Vec<_>>()
    };

    assert_eq!(
        parts_with(
            setup
                .sprouts
                .permissions(&field, "acme.code")
                .expect("permissions")
        ),
        ["editor", "terminal"]
    );
    setup
        .sprouts
        .set_parts(&field, "acme.code", &["editor".to_owned()])
        .expect("parts");
    let permissions = setup
        .sprouts
        .permissions(&field, "acme.code")
        .expect("permissions");
    assert_eq!(parts_with(permissions.clone()), ["editor"]);
    assert_eq!(
        permissions[0].1,
        json!({ "fs": { "read": ["project"], "write": ["project"] } })
    );

    setup
        .sprouts
        .set_parts(&field, "acme.code", &["run".to_owned()])
        .expect("parts");
    assert_eq!(
        parts_with(
            setup
                .sprouts
                .permissions(&field, "acme.code")
                .expect("permissions")
        ),
        ["editor", "terminal", "run"]
    );
}

#[test]
fn fr21_required_parts_cannot_be_unchecked_and_dependencies_follow() {
    let mut setup = setup();
    let field = field(&setup, "Software");
    install(&mut setup, "0.1.0");
    setup.sprouts.enable(&field, "acme.code").expect("enables");

    // Asking for nothing still keeps the required part.
    assert_eq!(
        names(
            &setup
                .sprouts
                .set_parts(&field, "acme.code", &[])
                .expect("parts")
                .parts
        ),
        ["editor"]
    );
    // Choosing `run` brings what it needs, in the manifest's order.
    assert_eq!(
        names(
            &setup
                .sprouts
                .set_parts(&field, "acme.code", &["run".to_owned()])
                .expect("parts")
                .parts
        ),
        ["editor", "terminal", "run"]
    );
    // A part the sprout doesn't have.
    let error = setup
        .sprouts
        .set_parts(&field, "acme.code", &["nope".to_owned()])
        .expect_err("unknown");
    assert_eq!(error.code(), "croft-sprouts-parts-unknownPart");
    // A field that doesn't have the sprout on.
    let other = self::field(&setup, "Media");
    assert_eq!(
        setup
            .sprouts
            .set_parts(&other, "acme.code", &[])
            .expect_err("off")
            .code(),
        "croft-sprouts-parts-notEnabled"
    );
}

#[test]
fn fr21_parts_for_another_os_are_skipped_by_default_and_refused_when_asked_for() {
    let mut setup = setup();
    let field = field(&setup, "Software");
    install(&mut setup, "0.1.0");

    // On Linux the Windows-only default is left out, and asking for it is an error.
    assert_eq!(
        names(
            &setup
                .sprouts
                .enable(&field, "acme.code")
                .expect("enables")
                .parts
        ),
        ["editor", "terminal"]
    );
    let error = setup
        .sprouts
        .set_parts(&field, "acme.code", &["winonly".to_owned()])
        .expect_err("os");
    assert_eq!(error.code(), "croft-sprouts-parts-notForThisOs");

    // On Windows the same sprout gets it.
    let windows = Sprouts::new(setup.paths.clone()).for_os("windows");
    assert_eq!(
        names(&windows.enable(&field, "acme.code").expect("enables").parts),
        ["editor", "terminal", "winonly"]
    );
}

#[test]
fn fr23_a_part_turned_off_contributes_no_views_or_commands() {
    let mut setup = setup();
    let field = field(&setup, "Software");
    install(&mut setup, "0.1.0");
    setup.sprouts.enable(&field, "acme.code").expect("enables");

    let ids = |contributions: &serde_json::Value, point: &str| -> Vec<String> {
        contributions[point]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item["id"].as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    };
    let on = setup
        .sprouts
        .contributions(&field, "acme.code")
        .expect("contributions");
    assert_eq!(ids(&on, "views"), ["editor", "terminal"]);
    assert_eq!(
        ids(&on, "commands"),
        ["code.save"],
        "`run` is off, so is its command"
    );

    setup
        .sprouts
        .set_parts(&field, "acme.code", &["run".to_owned()])
        .expect("parts");
    let with_run = setup
        .sprouts
        .contributions(&field, "acme.code")
        .expect("contributions");
    assert_eq!(ids(&with_run, "commands"), ["code.save", "code.run"]);

    setup
        .sprouts
        .set_parts(&field, "acme.code", &[])
        .expect("parts");
    let editor_only = setup
        .sprouts
        .contributions(&field, "acme.code")
        .expect("contributions");
    assert_eq!(
        ids(&editor_only, "views"),
        ["editor"],
        "the terminal's view goes with its part"
    );
}

#[test]
fn fr23_uninstall_removes_files_settings_data_and_secrets_and_leaves_project_data() {
    let mut setup = setup();
    let (software, media) = (field(&setup, "Software"), field(&setup, "Media"));
    install(&mut setup, "0.1.0");
    for field in [&software, &media] {
        setup.sprouts.enable(field, "acme.code").expect("enables");
        let settings = setup
            .paths
            .field_dir(field)
            .expect("dir")
            .join("sprouts/acme.code");
        fs::create_dir_all(&settings).expect("mkdir");
        fs::write(settings.join("settings.toml"), "a = 1\n").expect("settings");
        let data = setup
            .paths
            .storage_dir(field, "acme.code")
            .expect("storage");
        fs::create_dir_all(&data).expect("mkdir");
        fs::write(data.join("cache.db"), "x").expect("data");
        let cache = setup
            .paths
            .sprout_cache_dir(field, "acme.code")
            .expect("cache");
        fs::create_dir_all(&cache).expect("mkdir");
        fs::write(cache.join("thumb"), "x").expect("cached");
    }
    // What a sprout saved with `saveState`, per project and per field, and another sprout's
    // state beside it, which must survive.
    let states = StateStore::new(setup.paths.clone());
    for field in [&software, &media] {
        for (sprout, scope) in [
            ("acme.code", StateScope::Project),
            ("acme.code", StateScope::Field),
            ("acme.other", StateScope::Project),
            ("acme.other", StateScope::Field),
        ] {
            states
                .save_sprout(field, "proj", sprout, scope, json!({ "open": [1] }))
                .expect("saves");
        }
    }
    // What a sprout wrote into a project belongs to the project (the user's own files, and one
    // the sprout wrote there).
    let project = tempfile::tempdir().expect("project");
    fs::write(project.path().join("run.toml"), "keep me").expect("project file");
    fs::create_dir_all(project.path().join(".acme-code")).expect("mkdir");
    fs::write(project.path().join(".acme-code/index.json"), "{}").expect("written by the sprout");

    let keychain = FakeKeychain::default();
    let mut cleaned = setup
        .sprouts
        .uninstall("acme.code", &keychain)
        .expect("uninstalls");
    cleaned.sort();
    let mut both = vec![software.clone(), media.clone()];
    both.sort();
    assert_eq!(cleaned, both);

    assert!(!setup.paths.sprouts_dir().join("acme.code").exists());
    for field in [&software, &media] {
        assert!(
            !setup
                .paths
                .field_dir(field)
                .expect("dir")
                .join("sprouts/acme.code")
                .exists(),
            "settings"
        );
        assert!(
            !setup
                .paths
                .storage_dir(field, "acme.code")
                .expect("storage")
                .exists(),
            "private data"
        );
        assert!(
            !setup
                .paths
                .sprout_cache_dir(field, "acme.code")
                .expect("cache")
                .exists(),
            "cache"
        );
        assert!(setup.sprouts.enabled_in(field).expect("enabled").is_empty());
    }
    let mut forgotten = keychain.0.lock().expect("lock").clone();
    forgotten.sort();
    let mut expected = vec![
        (software.clone(), "acme.code".to_owned()),
        (media.clone(), "acme.code".to_owned()),
    ];
    expected.sort();
    assert_eq!(forgotten, expected, "secrets are forgotten in every field");
    assert_eq!(
        fs::read_to_string(project.path().join("run.toml")).expect("kept"),
        "keep me"
    );
    assert_eq!(
        fs::read_to_string(project.path().join(".acme-code/index.json")).expect("kept"),
        "{}",
        "a file the sprout wrote into a project stays"
    );
    for field in [&software, &media] {
        for scope in [StateScope::Project, StateScope::Field] {
            assert_eq!(
                states
                    .sprout(field, "proj", "acme.code", scope)
                    .expect("reads"),
                None,
                "saved state"
            );
            assert!(
                states
                    .sprout(field, "proj", "acme.other", scope)
                    .expect("reads")
                    .is_some(),
                "another sprout's state stays"
            );
        }
    }

    assert_eq!(
        setup
            .sprouts
            .uninstall("acme.code", &keychain)
            .expect_err("gone")
            .code(),
        "croft-sprouts-lookup-notInstalled"
    );
}

#[test]
fn fr23_a_newer_version_is_an_update_and_an_older_one_asks() {
    let mut setup = setup();
    assert_eq!(install(&mut setup, "0.2.0").kind, InstallKind::New);

    let newer = install(&mut setup, "0.3.0");
    assert_eq!(
        newer.kind,
        InstallKind::Update {
            from: "0.2.0".to_owned()
        }
    );
    let listed = setup.sprouts.get("acme.code").expect("installed");
    assert_eq!(
        (listed.version.as_str(), listed.previous.as_deref()),
        ("0.3.0", Some("0.2.0"))
    );

    // An older one is refused until the user says yes; nothing is written meanwhile.
    let older = package("0.1.0");
    let error = setup
        .sprouts
        .install(&older, TARGET, UNSIGNED, false, &mut setup.store)
        .expect_err("asks");
    assert_eq!(error.code(), "croft-sprouts-install-downgradeNotConfirmed");
    assert!(!setup.paths.sprouts_dir().join("acme.code/0.1.0").exists());
    let confirmed = setup
        .sprouts
        .install(&older, TARGET, UNSIGNED, true, &mut setup.store)
        .expect("confirmed");
    assert_eq!(
        confirmed.kind,
        InstallKind::Downgrade {
            from: "0.3.0".to_owned()
        }
    );
    assert_eq!(
        setup.sprouts.get("acme.code").expect("installed").version,
        "0.1.0"
    );

    // The same version again is refused by the package layer.
    let error = setup
        .sprouts
        .install(&older, TARGET, UNSIGNED, true, &mut setup.store)
        .expect_err("twice");
    assert_eq!(error.code(), "croft-package-install-alreadyInstalled");
}

#[test]
fn fr23_version_pruning_keeps_the_current_and_the_previous_one() {
    let mut setup = setup();
    install(&mut setup, "0.1.0");
    install(&mut setup, "0.2.0");
    let third = install(&mut setup, "0.3.0");
    assert_eq!(third.pruned, ["0.1.0"]);
    let mut folders: Vec<String> = fs::read_dir(setup.paths.sprouts_dir().join("acme.code"))
        .expect("dir")
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().to_str().map(str::to_owned))
        .collect();
    folders.sort();
    assert_eq!(folders, ["0.2.0", "0.3.0"]);
}

fn dev_folder(parent: &Path, version: &str) -> std::path::PathBuf {
    let dir = parent.join("my-sprout");
    fs::create_dir_all(dir.join("views")).expect("mkdir");
    fs::write(dir.join("sprout.toml"), manifest(version)).expect("manifest");
    fs::write(dir.join("views/editor.html"), "<!doctype html>").expect("view");
    dir
}

#[test]
fn fr22_dev_mode_loads_a_folder_marks_it_dev_reloads_on_change_and_is_never_exported() {
    let setup = setup();
    let field = field(&setup, "Software");
    let folder_parent = tempfile::tempdir().expect("folder");
    let folder = dev_folder(folder_parent.path(), "0.1.0");

    let added = setup.sprouts.add_dev(&folder).expect("loads");
    assert!(added.dev);
    let listed = setup.sprouts.get("acme.code").expect("listed");
    assert!(listed.dev, "marked Dev");
    assert_eq!(listed.dir, fs::canonicalize(&folder).expect("canonical"));
    setup.sprouts.enable(&field, "acme.code").expect("enables");

    // Reload on change: the fingerprint moves when a file does, not before.
    let before = setup
        .sprouts
        .dev_fingerprint("acme.code")
        .expect("fingerprint");
    assert_eq!(
        before,
        setup
            .sprouts
            .dev_fingerprint("acme.code")
            .expect("fingerprint")
    );
    std::thread::sleep(std::time::Duration::from_millis(20));
    fs::write(
        folder.join("views/editor.html"),
        "<!doctype html><p>changed</p>",
    )
    .expect("edit");
    assert_ne!(
        before,
        setup
            .sprouts
            .dev_fingerprint("acme.code")
            .expect("fingerprint")
    );
    fs::write(folder.join("sprout.toml"), manifest("0.1.1")).expect("manifest");
    assert_eq!(
        setup.sprouts.get("acme.code").expect("listed").version,
        "0.1.1",
        "the manifest is read again"
    );

    // Never exported with the field.
    assert_eq!(setup.sprouts.enabled_in(&field).expect("enabled").len(), 1);
    assert!(
        setup
            .sprouts
            .exportable(&field)
            .expect("exportable")
            .is_empty()
    );

    // Uninstalling a dev sprout only unregisters it: the folder is the author's.
    setup
        .sprouts
        .uninstall("acme.code", &FakeKeychain::default())
        .expect("unregisters");
    assert!(folder.join("sprout.toml").is_file() && folder.join("views/editor.html").is_file());
    assert!(setup.sprouts.list().expect("list").is_empty());
}

#[test]
fn fr22_a_dev_folder_must_be_a_valid_sprout_and_replaces_the_installed_one_while_loaded() {
    let mut setup = setup();
    let folder_parent = tempfile::tempdir().expect("folder");
    let bad = folder_parent.path().join("bad");
    fs::create_dir_all(&bad).expect("mkdir");
    fs::write(
        bad.join("sprout.toml"),
        "id = \"acme.code\"\nname = \"X\"\n",
    )
    .expect("manifest");
    let error = setup.sprouts.add_dev(&bad).expect_err("invalid");
    assert_eq!(error.code(), "croft-sprouts-dev-badFolder");
    assert!(
        error.to_string().contains("missing required key"),
        "{error}"
    );

    install(&mut setup, "0.1.0");
    let folder = dev_folder(folder_parent.path(), "9.9.9");
    setup.sprouts.add_dev(&folder).expect("loads");
    assert_eq!(
        setup.sprouts.get("acme.code").expect("listed").version,
        "9.9.9"
    );
    setup.sprouts.remove_dev("acme.code").expect("unloads");
    let back = setup
        .sprouts
        .get("acme.code")
        .expect("the installed one again");
    assert_eq!((back.version.as_str(), back.dev), ("0.1.0", false));
}

#[test]
fn fr21_duplicating_a_field_keeps_its_sprouts_and_parts() {
    let mut setup = setup();
    let source = field(&setup, "Software");
    install(&mut setup, "0.1.0");
    setup.sprouts.enable(&source, "acme.code").expect("enables");
    setup
        .sprouts
        .set_parts(&source, "acme.code", &["run".to_owned()])
        .expect("parts");

    let copy = Fields::new(setup.paths.clone())
        .duplicate(&source, "Software copy")
        .expect("duplicate");
    let enabled = setup.sprouts.enabled_in(&copy.id).expect("enabled");
    assert_eq!(enabled.len(), 1);
    assert_eq!(names(&enabled[0].parts), ["editor", "terminal", "run"]);
}

#[test]
fn fr21_enabling_something_that_isnt_installed_says_so() {
    let setup = setup();
    let field = field(&setup, "Software");
    assert_eq!(
        setup
            .sprouts
            .enable(&field, "acme.nothing")
            .expect_err("not installed")
            .code(),
        "croft-sprouts-lookup-notInstalled"
    );
}
