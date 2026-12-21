// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! What a sprout asks of its sidecar at Croft's start and in the status bar (srctool/croft#217,
//! FR-32): only sprouts and parts that are on count.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::sync::Arc;
use std::time::Duration;

use croft_protocol::{ErrorCode, RpcError};
use serde_json::Value;

use croft_core::fields::{FieldSpec, Fields};
use croft_core::paths::Paths;
use croft_core::settings::{Scope, SettingValue, Settings};
use croft_core::sidecar_items::{start_actions, start_at_launch, status_items};
use croft_core::sidecars::{Host, Key, Sidecars, Status};
use croft_core::sprouts::Sprouts;

const BIN: &str = env!("CARGO_BIN_EXE_croft-test-sidecar");

const MANIFEST: &str = r#"id = "test.helper"
name = "Helper"
version = "1.0.0"
api = "^0.7"
license = "Apache-2.0"

[sidecar]
command = "bin/helper"
keepAlive = true

[[parts]]
id = "main"
required = true

[[parts]]
id = "extra"

[[contributes.commands]]
id = "test.helper.open"
part = "main"
title = "Open"

[[contributes.startActions]]
kind = "sidecar"
part = "main"

[[contributes.startActions]]
kind = "sidecar"
part = "extra"

[[contributes.statusItems]]
kind = "sidecar"
id = "helper"
part = "main"
label = "Helper"
status = "helperStatus"
command = "test.helper.open"

[[contributes.statusItems]]
kind = "sidecar"
id = "extra"
part = "extra"
label = "Extra"
"#;

struct World {
    paths: Paths,
    sprouts: Sprouts,
    field: String,
    _root: tempfile::TempDir,
}

fn world() -> World {
    let root = tempfile::tempdir().unwrap();
    let paths = Paths::under(&root.path().join("croft"));
    let field = Fields::new(paths.clone())
        .create(FieldSpec::blank())
        .unwrap()
        .id;
    let folder = root.path().join("helper");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("sprout.toml"), MANIFEST).unwrap();
    // The real test sidecar, as the sprout's own program.
    fs::create_dir_all(folder.join("bin")).unwrap();
    fs::copy(BIN, folder.join("bin/helper")).unwrap();
    let sprouts = Sprouts::new(paths.clone());
    sprouts.add_dev(&folder).unwrap();
    World {
        paths,
        sprouts,
        field,
        _root: root,
    }
}

#[test]
fn fr_32_a_sprout_that_is_off_has_no_start_actions_and_no_status_items() {
    let w = world();
    assert!(start_actions(&w.paths, &w.field).is_empty());
    assert!(status_items(&w.paths, &w.field).is_empty());
}

#[test]
fn fr_32_only_parts_that_are_on_start_the_sidecar_and_show_an_item() {
    let w = world();
    w.sprouts.enable(&w.field, "test.helper").unwrap();

    // `main` is required and on; `extra` is not on yet.
    assert_eq!(start_actions(&w.paths, &w.field), ["test.helper"]);
    let items = status_items(&w.paths, &w.field);
    let seen: Vec<_> = items
        .iter()
        .map(|i| (i.id.as_str(), i.part.as_str()))
        .collect();
    assert_eq!(seen, [("helper", "main")]);
    assert_eq!(items[0].sprout, "test.helper");
    assert_eq!(items[0].sprout_name, "Helper");
    assert_eq!(items[0].label, "Helper");
    assert_eq!(items[0].command.as_deref(), Some("test.helper.open"));
    assert_eq!(items[0].text, None, "no value yet, so no text");

    // With `extra` on as well its item shows, and the sprout is still listed once.
    w.sprouts
        .set_parts(&w.field, "test.helper", &["main".into(), "extra".into()])
        .unwrap();
    assert_eq!(start_actions(&w.paths, &w.field), ["test.helper"]);
    assert_eq!(status_items(&w.paths, &w.field).len(), 2);
}

#[test]
fn fr_32_the_text_of_an_item_is_the_value_of_the_setting_it_names() {
    let w = world();
    w.sprouts.enable(&w.field, "test.helper").unwrap();
    let scope = Scope::SproutInField {
        field: w.field.clone(),
        sprout: "test.helper".into(),
    };
    Settings::new(w.paths.clone())
        .set(
            &scope,
            "helperStatus",
            SettingValue::String("Syncing".into()),
        )
        .unwrap();
    let items = status_items(&w.paths, &w.field);
    assert_eq!(items[0].text.as_deref(), Some("Syncing"));
}

#[test]
fn fr_32_turning_the_sprout_off_in_the_field_clears_both() {
    let w = world();
    w.sprouts.enable(&w.field, "test.helper").unwrap();
    w.sprouts.disable(&w.field, "test.helper").unwrap();
    assert!(start_actions(&w.paths, &w.field).is_empty());
    assert!(status_items(&w.paths, &w.field).is_empty());
}

struct NoHost;

impl Host for NoHost {
    fn call<'a>(
        &'a self,
        _: &'a Key,
        _: &'a str,
        _: Value,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Value, RpcError>> + Send + 'a>>
    {
        Box::pin(async { Err(RpcError::new(ErrorCode::MethodNotFound)) })
    }
}

async fn running(sidecars: &Sidecars, key: &Key) -> bool {
    tokio::time::timeout(Duration::from_secs(20), async {
        while sidecars.status(key) != Some(Status::Running) {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .is_ok()
}

#[tokio::test]
async fn fr_32_croft_starts_the_sidecars_named_by_start_actions_without_a_call() {
    let w = world();
    let sidecars = Sidecars::new(Arc::new(NoHost));
    let key = Key::new(&w.field, "test.helper");

    // Off in the field: nothing starts.
    let started = start_at_launch(&sidecars, &w.paths, std::slice::from_ref(&w.field), "en");
    assert!(started.is_empty());
    assert_eq!(sidecars.status(&key), None);

    // On: it runs, though nothing called it.
    w.sprouts.enable(&w.field, "test.helper").unwrap();
    let started = start_at_launch(&sidecars, &w.paths, std::slice::from_ref(&w.field), "en");
    assert_eq!(started, std::slice::from_ref(&key));
    assert!(running(&sidecars, &key).await, "it never started");

    // Stop keeps it stopped: no start action runs again until Croft's next start.
    sidecars.turn_off(&key);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(sidecars.status(&key), Some(Status::Off));
    sidecars.stop_all().await;
}

#[tokio::test]
async fn fr_32_a_start_action_of_a_part_that_is_off_starts_nothing() {
    let w = world();
    w.sprouts.enable(&w.field, "test.helper").unwrap();
    // Only `extra` has the action in this manifest copy: turn it into the one that is off.
    let folder = w.sprouts.get("test.helper").unwrap().dir;
    let text = fs::read_to_string(folder.join("sprout.toml")).unwrap();
    fs::write(
        folder.join("sprout.toml"),
        text.replacen(
            "kind = \"sidecar\"\npart = \"main\"",
            "kind = \"sidecar\"\npart = \"extra\"",
            1,
        ),
    )
    .unwrap();
    let sidecars = Sidecars::new(Arc::new(NoHost));
    let started = start_at_launch(&sidecars, &w.paths, std::slice::from_ref(&w.field), "en");
    assert!(started.is_empty(), "{started:?}");
    sidecars.stop_all().await;
}
