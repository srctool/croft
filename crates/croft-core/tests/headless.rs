// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Headless Croft (H1, srctool/croft#221): the core without a window loads the dev folders the
//! user registered, answers a sidecar call, and makes a saved sprout's code run again. Temp
//! directories only, and a real sidecar process; no network.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;
use std::time::Duration;

use croft_core::fields::{FieldSpec, Fields};
use croft_core::headless::{Headless, Reload};
use croft_core::paths::Paths;
use croft_core::sprouts::Sprouts;
use serde_json::json;

const BIN: &str = env!("CARGO_BIN_EXE_croft-test-sidecar");

struct World {
    _root: tempfile::TempDir,
    paths: Paths,
    field: String,
    folder: std::path::PathBuf,
}

impl World {
    /// A field with one dev sprout whose sidecar is the test sidecar.
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths::under(&root.path().join("croft"));
        let field = Fields::new(paths.clone())
            .create(FieldSpec::blank())
            .unwrap()
            .id;
        let folder = root.path().join("sprout");
        fs::create_dir_all(folder.join("sidecar")).unwrap();
        write_manifest(&folder, "sidecar/bin");
        fs::copy(BIN, folder.join("sidecar/bin")).unwrap();
        let sprouts = Sprouts::new(paths.clone());
        sprouts.add_dev(&folder).unwrap();
        sprouts.enable(&field, "test.sample").unwrap();
        Self {
            _root: root,
            paths,
            field,
            folder,
        }
    }

    fn headless(&self) -> std::sync::Arc<Headless> {
        Headless::new(self.paths.clone(), &self.field, Duration::from_millis(100))
    }
}

fn touch(path: &Path) {
    fs::write(path, format!("{:?}", std::time::Instant::now())).unwrap();
}

/// The sprout's manifest, naming `command` as its sidecar.
fn write_manifest(folder: &Path, command: &str) {
    fs::write(
        folder.join("sprout.toml"),
        format!(
            "id = \"test.sample\"\nname = \"Sample\"\nversion = \"1.0.0\"\napi = \"^0.6\"\n\
             license = \"Apache-2.0\"\n\n[[parts]]\nid = \"main\"\nrequired = true\n\n\
             [sidecar]\ncommand = \"{command}\"\n"
        ),
    )
    .unwrap();
}

#[tokio::test]
async fn fr_21_the_registered_dev_folders_are_loaded_without_a_window() {
    let world = World::new();
    let headless = world.headless();
    assert_eq!(headless.dev_sprouts().unwrap(), ["test.sample"]);
}

#[tokio::test]
async fn fr_26_a_headless_core_calls_a_dev_sprouts_sidecar() {
    let world = World::new();
    let headless = world.headless();
    let init = headless
        .call("test.sample", "init", Some(json!({})))
        .await
        .unwrap();
    assert_eq!(init["sprout"]["id"], "test.sample");
    assert_eq!(init["field"], json!({ "id": world.field }));
    headless.stop().await;
}

#[tokio::test]
async fn fr_22_a_saved_view_reloads_and_a_saved_sidecar_restarts_it() {
    let world = World::new();
    let headless = world.headless();
    let mut reloads = headless.reloads();
    let first = headless.call("test.sample", "pid", None).await.unwrap();

    let view = world.folder.join("index.html");
    touch(&view);
    let change = tokio::time::timeout(Duration::from_secs(10), reloads.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        change,
        Reload {
            sprout: "test.sample".into(),
            sidecar: false
        }
    );
    let same = headless.call("test.sample", "pid", None).await.unwrap();
    assert_eq!(first, same, "a view save leaves the sidecar running");

    // The sidecar's program is saved again. The running binary can't be written over (Linux
    // answers "text file busy", Windows locks it), so the new program goes to a new path and the
    // manifest names it, as an editor's save does; the manifest's command changed, so the
    // sidecar counts as changed.
    fs::copy(BIN, world.folder.join("sidecar/bin2")).unwrap();
    write_manifest(&world.folder, "sidecar/bin2");
    let change = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            let change = reloads.recv().await.unwrap();
            if change.sidecar {
                return change;
            }
        }
    })
    .await
    .unwrap();
    assert!(change.sidecar);
    let next = headless.call("test.sample", "pid", None).await.unwrap();
    assert_ne!(first, next, "a sidecar save starts the new code");
    headless.stop().await;
}
