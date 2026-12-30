// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The install review and the install (FR-1, FR-21), with packages signed by throwaway keys.

// The helpers are test code too; clippy only exempts the `#[test]` functions themselves.
#![allow(clippy::unwrap_used)]

mod support;

use std::fs;
use std::path::PathBuf;

use croft_core::installer::{
    Change, Choice, Dropped, InstallerError, classify, inspect, install, plain_permissions,
};
use croft_core::package::{Confirmed, Trust};
use croft_core::paths::Paths;
use croft_core::sprouts::Sprouts;
use serde_json::json;
use support::{Builder, key, manifest};
use tempfile::TempDir;

struct Fixture {
    dir: TempDir,
    paths: Paths,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::under(&dir.path().join("data"));
    fs::create_dir_all(paths.field_dir("software").unwrap()).unwrap();
    fs::write(paths.field_dir("software").unwrap().join("field.toml"), "").unwrap();
    Fixture { dir, paths }
}

impl Fixture {
    fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.dir.path().join(name);
        fs::write(&path, bytes).unwrap();
        path
    }
}

fn choice(confirmed: Confirmed) -> Choice {
    Choice {
        parts: vec!["main".into()],
        confirmed,
        allow_downgrade: false,
        computer: false,
    }
}

#[test]
fn fr1_a_review_says_what_would_be_installed_without_writing_anything() {
    let f = fixture();
    let signer = key();
    let path = f.file(
        "a.sprout",
        &Builder::new("acme.a", "1.0.0").signed(&signer).build(),
    );
    let review = inspect(&f.paths, &path).unwrap();
    assert_eq!(
        (review.id.as_str(), &review.change),
        ("acme.a", &Change::New)
    );
    assert!(matches!(review.trust, Some(Trust::NewKey { .. })));
    assert!(review.size > 0);
    assert_eq!(review.parts[0].permissions, ["Read files in your project"]);
    assert_eq!(review.parts[0].memory_mb, Some(40));
    assert!(review.parts[0].required && review.parts[0].supported);
    assert!(Sprouts::new(f.paths.clone()).list().unwrap().is_empty());
}

#[test]
fn fr1_installing_turns_the_chosen_parts_on_in_the_field() {
    let f = fixture();
    let path = f.file("a.sprout", &Builder::new("acme.a", "1.0.0").build());
    let review = inspect(&f.paths, &path).unwrap();
    // An unsigned sprout needs the user's yes.
    assert!(
        install(
            &f.paths,
            &path,
            &review.digest,
            "software",
            &choice(Confirmed::default())
        )
        .is_err()
    );
    let yes = Confirmed {
        unsigned: true,
        ..Confirmed::default()
    };
    let id = install(&f.paths, &path, &review.digest, "software", &choice(yes)).unwrap();
    let sprouts = Sprouts::new(f.paths.clone());
    let on = sprouts.enabled_in("software").unwrap();
    assert_eq!(
        (on[0].id.as_str(), on[0].parts.as_slice()),
        (id.as_str(), &["main".to_string()][..])
    );
    // The same version again is only turned on.
    assert_eq!(inspect(&f.paths, &path).unwrap().change, Change::Same);
    install(&f.paths, &path, &review.digest, "software", &choice(yes)).unwrap();
}

#[test]
fn fr1_a_file_that_changed_after_review_is_refused() {
    let f = fixture();
    let path = f.file("a.sprout", &Builder::new("acme.a", "1.0.0").build());
    let review = inspect(&f.paths, &path).unwrap();
    f.file("a.sprout", &Builder::new("acme.a", "2.0.0").build());
    let yes = Confirmed {
        unsigned: true,
        ..Confirmed::default()
    };
    assert!(matches!(
        install(&f.paths, &path, &review.digest, "software", &choice(yes)),
        Err(InstallerError::Changed)
    ));
}

#[test]
fn fr1_a_folder_with_a_manifest_installs_in_dev_mode() {
    let f = fixture();
    let folder = f.dir.path().join("mine");
    fs::create_dir_all(folder.join("views")).unwrap();
    fs::write(
        folder.join("sprout.toml"),
        manifest("acme.mine", "0.1.0", "^0.7", false),
    )
    .unwrap();
    fs::write(folder.join("views/index.html"), "<!doctype html>").unwrap();
    let review = inspect(&f.paths, &folder).unwrap();
    assert!(review.dev && review.trust.is_none());
    install(
        &f.paths,
        &folder,
        &review.digest,
        "software",
        &choice(Confirmed::default()),
    )
    .unwrap();
    assert!(Sprouts::new(f.paths.clone()).get("acme.mine").unwrap().dev);
}

#[test]
fn fr1_anything_else_isnt_a_croft_sprout() {
    let f = fixture();
    let note = f.file("notes.txt", b"hello");
    let field = f.file("a.croft-field", b"");
    assert_eq!(classify(&note), Dropped::Other);
    assert_eq!(classify(&field), Dropped::Field);
    assert_eq!(classify(f.dir.path()), Dropped::Folder);
    assert_eq!(
        classify(&f.dir.path().join("missing.sprout")),
        Dropped::Other
    );
    let error = inspect(&f.paths, &note).unwrap_err();
    assert_eq!(error.to_string(), "This isn't a Croft sprout or field.");
    // A file named like a sprout that isn't one is refused by the package checks.
    let fake = f.file("fake.sprout", b"not a zip");
    assert!(matches!(
        inspect(&f.paths, &fake),
        Err(InstallerError::Package(_))
    ));
}

#[test]
fn fr21_permissions_are_written_in_plain_words() {
    let words = plain_permissions(&json!({
        "fs": { "read": ["project"], "write": ["storage", "~/notes"] },
        "process": ["git", "storage"],
        "network": ["*"],
        "secrets": ["token"],
        "clipboard": ["read"],
        "terminal": true,
        "ui": { "pictureInPicture": true },
    }));
    assert_eq!(
        words,
        [
            "Read files in your project",
            "Change its own private files",
            "Change files in ~/notes",
            "Shows a video in a picture-in-picture window over other apps",
            "Run programs it keeps in its own private files",
            "Run these programs: git",
            "Connect to any server on the internet",
            "Keep secrets in your keychain: token",
            "Read the clipboard",
            "Open a terminal, which can run anything you can",
        ]
    );
}

#[test]
fn fr21_whole_computer_access_is_said_once_and_plainly() {
    let both = plain_permissions(&json!({ "fs": { "read": ["computer"], "write": ["computer"] } }));
    assert_eq!(both, ["Read and change every file on this computer"]);
    let read_only = plain_permissions(&json!({ "fs": { "read": ["computer", "storage"] } }));
    assert_eq!(
        read_only,
        [
            "Read every file on this computer",
            "Read its own private files"
        ]
    );
}

fn computer_manifest(version: &str, scope: &str) -> String {
    manifest("acme.c", version, "^0.7", false).replace(
        "permissions = { fs = { read = [\"project\"] } }",
        &format!("permissions = {{ fs = {{ read = [\"{scope}\"] }} }}"),
    )
}

#[test]
fn fr21_a_new_install_that_asks_for_the_computer_is_the_yes_and_an_update_that_adds_it_asks_again()
{
    let f = fixture();
    let yes = Confirmed {
        unsigned: true,
        ..Confirmed::default()
    };
    let put = |version: &str, scope: &str, computer: bool| {
        let path = f.file(
            &format!("{version}.sprout"),
            &Builder::new("acme.c", version)
                .manifest(&computer_manifest(version, scope))
                .build(),
        );
        let review = inspect(&f.paths, &path).unwrap();
        let mut chosen = choice(yes);
        chosen.computer = computer;
        let result = install(&f.paths, &path, &review.digest, "software", &chosen);
        (review, result)
    };
    let allowed = || {
        croft_core::broker::Broker::new(f.paths.clone())
            .grants()
            .unwrap()
            .iter()
            .any(|g| g.sprout == "acme.c" && g.what == croft_core::broker::COMPUTER)
    };
    // Version 1 asks only for the project: no grant.
    let (review, result) = put("1.0.0", "project", false);
    assert!(!review.adds_computer);
    result.unwrap();
    assert!(!allowed());
    // Version 2 adds the whole computer: the review says so, and installing without the yes is
    // refused and writes nothing.
    let (review, result) = put("2.0.0", "computer", false);
    assert!(review.adds_computer);
    assert_eq!(
        review.parts[0].permissions,
        ["Read every file on this computer"]
    );
    assert!(matches!(result, Err(InstallerError::ComputerNotConfirmed)));
    assert!(!allowed());
    let installed = Sprouts::new(f.paths.clone()).list().unwrap();
    assert_eq!(installed[0].version, "1.0.0");
    // With the yes it installs and the grant is kept.
    let (_, result) = put("2.0.0", "computer", true);
    result.unwrap();
    assert!(allowed());
    // A sprout that asked for it from its first install needs no second yes.
    let again = f.file(
        "3.sprout",
        &Builder::new("acme.c", "3.0.0")
            .manifest(&computer_manifest("3.0.0", "computer"))
            .build(),
    );
    let review = inspect(&f.paths, &again).unwrap();
    assert!(!review.adds_computer);
    install(&f.paths, &again, &review.digest, "software", &choice(yes)).unwrap();
}

/// An extension of `extends`. The keys go before the first table. `spec_for` checks the
/// extension before it looks for a sidecar, so none is needed here.
fn extension_manifest(id: &str, extends: &str) -> String {
    manifest(id, "1.0.0", "^0.7", false).replacen(
        "license = \"MIT\"\n",
        &format!("license = \"MIT\"\nkind = \"extension\"\nextends = \"{extends}\"\n"),
        1,
    )
}

#[test]
fn fr_28_an_extension_is_refused_when_no_sprout_provides_its_interface() {
    let f = fixture();
    let path = f.file(
        "flutter.sprout",
        &Builder::new("acme.flutter", "1.0.0")
            .manifest(&extension_manifest("acme.flutter", "acme.tend/language@1"))
            .build(),
    );
    let review = inspect(&f.paths, &path).unwrap();
    assert!(
        review
            .warnings
            .iter()
            .any(|w| w.contains("`acme.tend/language@1`") && w.contains("Install one first")),
        "{:?}",
        review.warnings
    );
    let yes = Confirmed {
        unsigned: true,
        ..Confirmed::default()
    };
    let refused = install(&f.paths, &path, &review.digest, "software", &choice(yes)).unwrap_err();
    assert!(matches!(refused, InstallerError::NoProvider(_)));
    assert_eq!(refused.code(), "croft-installer-install-noProvider");
    assert!(Sprouts::new(f.paths.clone()).list().unwrap().is_empty());
}

fn install_unsigned(f: &Fixture, name: &str, manifest: &str) -> Result<String, InstallerError> {
    let path = f.file(
        name,
        &Builder::new("acme.x", "1.0.0").manifest(manifest).build(),
    );
    let review = inspect(&f.paths, &path).unwrap();
    let yes = Confirmed {
        unsigned: true,
        ..Confirmed::default()
    };
    install(&f.paths, &path, &review.digest, "software", &choice(yes))
}

fn provider_manifest(id: &str, provides: &str) -> String {
    format!(
        "{}[interfaces]\nprovides = [\"{provides}\"]\n",
        manifest(id, "1.0.0", "^0.7", false)
    )
}

#[test]
fn fr_28_a_version_mismatch_names_the_version_needed_and_the_extension_does_not_start() {
    let f = fixture();
    let provider = install_unsigned(
        &f,
        "tend.sprout",
        &provider_manifest("acme.tend", "acme.tend/language@1"),
    )
    .unwrap();
    assert_eq!(provider, "acme.tend");
    let flutter = extension_manifest("acme.flutter", "acme.tend/language@2");
    let path = f.file(
        "flutter.sprout",
        &Builder::new("acme.flutter", "1.0.0")
            .manifest(&flutter)
            .build(),
    );
    let review = inspect(&f.paths, &path).unwrap();
    let warning = review
        .warnings
        .iter()
        .find(|w| w.contains("Needs"))
        .unwrap();
    assert!(warning.contains("acme.tend/language@2"), "{warning}");
    assert!(
        warning.contains("provides acme.tend/language@1"),
        "{warning}"
    );
    // It installs (ADR-48), and then refuses to start.
    let yes = Confirmed {
        unsigned: true,
        ..Confirmed::default()
    };
    let id = install(&f.paths, &path, &review.digest, "software", &choice(yes)).unwrap();
    assert_eq!(id, "acme.flutter");
    let sprouts = Sprouts::new(f.paths.clone());
    let started =
        croft_core::sidecars::spec_for(&sprouts, &f.paths, "software", "acme.flutter", "en");
    let error = started.unwrap_err();
    assert!(
        error.message.contains("acme.tend/language@2"),
        "{}",
        error.message
    );
}

#[test]
fn fr_28_an_extension_of_a_version_a_sprout_provides_installs_without_a_warning() {
    let f = fixture();
    install_unsigned(
        &f,
        "tend.sprout",
        &provider_manifest("acme.tend", "acme.tend/language@1"),
    )
    .unwrap();
    let path = f.file(
        "flutter.sprout",
        &Builder::new("acme.flutter", "1.0.0")
            .manifest(&extension_manifest("acme.flutter", "acme.tend/language@1"))
            .build(),
    );
    let review = inspect(&f.paths, &path).unwrap();
    assert!(
        review
            .warnings
            .iter()
            .all(|w| !w.contains("Needs") && !w.contains("Install one")),
        "{:?}",
        review.warnings
    );
    let yes = Confirmed {
        unsigned: true,
        ..Confirmed::default()
    };
    assert!(install(&f.paths, &path, &review.digest, "software", &choice(yes)).is_ok());
}
