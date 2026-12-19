// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The Clock's sidecar the way Croft runs it (FR-26): started from the sample's own manifest, in
//! a dev folder, and restarted when it is killed.

#![allow(clippy::unwrap_used)]

use std::env::consts::EXE_SUFFIX;
use std::fs;
use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use croft_core::fields::{FieldSpec, Fields};
use croft_core::installer::current_target;
use croft_core::paths::Paths;
use croft_core::sidecars::{Event, Host, Key, Sidecars, Status, Timing, spec_for};
use croft_core::sprouts::Sprouts;
use croft_protocol::{ErrorCode, RpcError};
use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_sample-clock-sidecar");
const ID: &str = "srctool.sample-clock";

struct NoHost;

impl Host for NoHost {
    fn call<'a>(
        &'a self,
        _: &'a Key,
        _: &'a str,
        _: Value,
    ) -> Pin<Box<dyn Future<Output = Result<Value, RpcError>> + Send + 'a>> {
        Box::pin(async { Err(RpcError::new(ErrorCode::MethodNotFound)) })
    }
}

/// The sample's manifest and the built sidecar, laid out as `build-helper.mjs` leaves them.
fn dev_folder(dir: &Path) {
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for file in ["sprout.toml", "icon.svg"] {
        fs::copy(sample.join(file), dir.join(file)).unwrap();
    }
    fs::create_dir_all(dir.join("views")).unwrap();
    fs::copy(
        sample.join("views/index.html"),
        dir.join("views/index.html"),
    )
    .unwrap();
    let bin = dir.join("sidecar").join(current_target());
    fs::create_dir_all(&bin).unwrap();
    fs::copy(BIN, bin.join(format!("sample-clock-sidecar{EXE_SUFFIX}"))).unwrap();
}

fn kill(pid: &str) {
    let status = if cfg!(windows) {
        Command::new("taskkill").args(["/F", "/PID", pid]).status()
    } else {
        Command::new("kill").args(["-9", pid]).status()
    };
    assert!(status.unwrap().success());
}

#[tokio::test]
async fn fr_26_the_clock_answers_from_its_manifest_and_recovers_when_killed() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("clock");
    fs::create_dir_all(&folder).unwrap();
    dev_folder(&folder);
    let paths = Paths::under(&root.path().join("croft"));
    let field = Fields::new(paths.clone())
        .create(FieldSpec::blank())
        .unwrap()
        .id;
    let sprouts = Sprouts::new(paths.clone());
    sprouts.add_dev(&folder).unwrap();
    sprouts.enable(&field, ID).unwrap();
    let spec = spec_for(&sprouts, &paths, &field, ID, "en").unwrap();

    let sidecars = Sidecars::with_timing(
        Arc::new(NoHost),
        Timing {
            backoff_first: Duration::from_millis(10),
            ..Timing::default()
        },
    );
    let mut events = sidecars.subscribe();
    let now = sidecars.call(&spec, "clock.now", None).await.unwrap();
    assert!(now["epochMs"].as_u64().unwrap() > 1_700_000_000_000);

    let log = fs::read_to_string(&spec.log).unwrap();
    let pid = log
        .split_once("(pid ")
        .and_then(|(_, rest)| rest.split_once(')'))
        .unwrap()
        .0
        .to_owned();
    kill(&pid);
    tokio::time::timeout(Duration::from_secs(20), async {
        while !matches!(
            events.recv().await,
            Ok(Event::Status {
                status: Status::Restarting { .. },
                ..
            })
        ) {}
    })
    .await
    .unwrap();

    let again = sidecars.call(&spec, "clock.now", None).await.unwrap();
    assert!(again["epochMs"].is_u64());
    sidecars
        .call(&spec, "clock.ticker", Some(json!({ "running": false })))
        .await
        .unwrap();
    sidecars.stop_all().await;
}
