// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Reload on save for dev-mode folders (L2-21, FR-21 to FR-23): a save in a dev folder tells the
//! shell to reload the sprout's views, and to restart its sidecar when the sidecar's own code
//! changed. Real folders and the real file watcher, with a short debounce.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use croft_core::devwatch::{DevChange, DevWatcher};

const MANIFEST: &str = "id = \"dev.demo\"\nname = \"Demo\"\nversion = \"0.0.0\"\napi = \"^0.7\"\n\
    license = \"Apache-2.0\"\n\n[sidecar]\ncommand = \"node sidecar.mjs\"\n\n\
    [[parts]]\nid = \"main\"\nrequired = true\n";

fn folder(root: &Path) -> std::path::PathBuf {
    let dir = root.join("demo");
    fs::create_dir_all(dir.join("views")).unwrap();
    fs::create_dir_all(dir.join("node_modules/x")).unwrap();
    fs::write(dir.join("sprout.toml"), MANIFEST).unwrap();
    fs::write(dir.join("views/index.html"), "<p>a</p>").unwrap();
    fs::write(dir.join("sidecar.mjs"), "// a").unwrap();
    dir
}

fn started(dir: &Path) -> (DevWatcher, mpsc::Receiver<DevChange>) {
    started_with(dir, Duration::from_millis(100))
}

fn started_with(dir: &Path, debounce: Duration) -> (DevWatcher, mpsc::Receiver<DevChange>) {
    let (tx, rx) = mpsc::channel();
    let watcher = DevWatcher::new(debounce, move |change| {
        let _ = tx.send(change);
    });
    watcher.sync(&[("dev.demo".to_owned(), dir.to_path_buf())]);
    // The OS watcher needs a moment before it sees the first write, and FSEvents on macOS also
    // reports the files made just before it started, late. None of that is a save: wait until
    // nothing more arrives, so each test sees only its own writes.
    std::thread::sleep(Duration::from_millis(300));
    while rx
        .recv_timeout(debounce + Duration::from_millis(700))
        .is_ok()
    {}
    (watcher, rx)
}

fn next(rx: &mpsc::Receiver<DevChange>) -> Option<DevChange> {
    rx.recv_timeout(Duration::from_secs(5)).ok()
}

#[test]
fn fr_21_saving_a_view_reloads_the_views_and_leaves_the_sidecar() {
    let root = tempfile::tempdir().unwrap();
    let dir = folder(root.path());
    let (_watcher, rx) = started(&dir);
    fs::write(dir.join("views/index.html"), "<p>b</p>").unwrap();
    assert_eq!(
        next(&rx),
        Some(DevChange {
            sprout: "dev.demo".into(),
            sidecar: false
        })
    );
}

#[test]
fn fr_22_saving_the_sidecars_code_restarts_the_sidecar_too() {
    let root = tempfile::tempdir().unwrap();
    let dir = folder(root.path());
    let (_watcher, rx) = started(&dir);
    fs::write(dir.join("sidecar.mjs"), "// b").unwrap();
    assert_eq!(
        next(&rx),
        Some(DevChange {
            sprout: "dev.demo".into(),
            sidecar: true
        })
    );
}

#[test]
fn fr_22_a_burst_of_saves_is_one_change_and_the_manifest_counts_as_sidecar() {
    let root = tempfile::tempdir().unwrap();
    let dir = folder(root.path());
    // A debounce longer than a loaded CI runner can stall the test thread between the saves: with
    // the short one a stall splits the burst and the first change arrives without the manifest.
    let (_watcher, rx) = started_with(&dir, Duration::from_secs(1));
    for i in 0..5 {
        fs::write(dir.join("views/index.html"), format!("<p>{i}</p>")).unwrap();
    }
    fs::write(dir.join("sprout.toml"), format!("{MANIFEST}\n# edited\n")).unwrap();
    let change = next(&rx).unwrap();
    assert!(
        change.sidecar,
        "the manifest can change the sidecar command"
    );
    assert_eq!(next_quiet(&rx), None, "one change, not six");
}

fn next_quiet(rx: &mpsc::Receiver<DevChange>) -> Option<DevChange> {
    rx.recv_timeout(Duration::from_millis(600)).ok()
}

#[test]
fn fr_23_what_isnt_the_sprouts_code_is_ignored_and_a_dropped_folder_stops_being_watched() {
    let root = tempfile::tempdir().unwrap();
    let dir = folder(root.path());
    let (watcher, rx) = started(&dir);
    fs::write(dir.join("node_modules/x/index.js"), "x").unwrap();
    fs::write(dir.join(".DS_Store"), "x").unwrap();
    assert_eq!(next_quiet(&rx), None);
    watcher.sync(&[]);
    std::thread::sleep(Duration::from_millis(200));
    fs::write(dir.join("views/index.html"), "<p>c</p>").unwrap();
    assert_eq!(next_quiet(&rx), None);
}

#[test]
fn fr_23_saves_gathered_before_a_folder_is_dropped_are_not_reported_after_it() {
    let root = tempfile::tempdir().unwrap();
    let dir = folder(root.path());
    // A debounce far longer than anything the test thread can be stalled by (a loaded CI runner
    // oversleeps), so the save is certainly still being gathered when the folder is dropped.
    let debounce = Duration::from_secs(2);
    let (watcher, rx) = started_with(&dir, debounce);
    fs::write(dir.join("views/index.html"), "<p>d</p>").unwrap();
    std::thread::sleep(Duration::from_millis(100));
    watcher.sync(&[]);
    // Wait past the moment the gathered save would have gone out.
    assert_eq!(
        rx.recv_timeout(debounce + Duration::from_secs(1)).ok(),
        None
    );
}
