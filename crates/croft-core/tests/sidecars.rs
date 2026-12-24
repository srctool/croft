// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Sidecars (FR-26, FR-12; ADR-66): a real process, the real framing, a sidecar that does what its
//! method's name says (`tests/support/test_sidecar.rs`).

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use croft_core::api::Api;
use croft_core::broker::Broker;
use croft_core::fields::{FieldSpec, Fields};
use croft_core::paths::Paths;
use croft_core::projects::Project;
use croft_core::sidecars::{
    After, BrokeredHost, Event, Host, Key, Sidecars, Spec, Status, Timing, spec_for_target,
};
use croft_core::sprouts::Sprouts;
use croft_protocol::{ErrorCode, RpcError};
use serde_json::{Value, json};
use tokio::sync::broadcast::Receiver;

const BIN: &str = env!("CARGO_BIN_EXE_croft-test-sidecar");

/// A host that serves nothing: for tests that don't call it.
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

fn fast() -> Timing {
    Timing {
        backoff_first: Duration::from_millis(10),
        backoff_max: Duration::from_millis(200),
        handshake: Duration::from_secs(10),
        grace: Duration::from_secs(2),
        ..Timing::default()
    }
}

struct World {
    root: tempfile::TempDir,
}

impl World {
    fn new() -> Self {
        Self {
            root: tempfile::tempdir().unwrap(),
        }
    }

    fn spec(&self, args: &[&str]) -> Spec {
        Spec {
            key: Key::new("field", "test.sample"),
            version: "1.2.3".into(),
            program: PathBuf::from(BIN),
            args: args.iter().map(|a| (*a).to_owned()).collect(),
            cwd: self.root.path().to_path_buf(),
            keep_alive: false,
            locale: "id-ID".into(),
            log: self.root.path().join("logs/sidecar-test.sample.log"),
        }
    }
}

async fn call(sidecars: &Sidecars, spec: &Spec, method: &str, params: Value) -> Result<Value, i64> {
    sidecars
        .call(spec, method, Some(params))
        .await
        .map_err(|e| e.code.code())
}

/// Waits for a status, however many others come first.
async fn until(events: &mut Receiver<Event>, wanted: impl Fn(&Status) -> bool) -> Status {
    tokio::time::timeout(Duration::from_secs(20), async {
        loop {
            if let Ok(Event::Status { status, .. }) = events.recv().await
                && wanted(&status)
            {
                return status;
            }
        }
    })
    .await
    .expect("the status never came")
}

#[tokio::test]
async fn fr_26_a_sidecar_starts_on_its_first_call_and_not_before() {
    let world = World::new();
    let spec = world.spec(&[]);
    let sidecars = Sidecars::new(Arc::new(NoHost));
    assert_eq!(
        sidecars.status(&spec.key),
        None,
        "nothing runs before a call"
    );

    let first = call(&sidecars, &spec, "pid", json!({})).await.unwrap();
    assert_eq!(sidecars.status(&spec.key), Some(Status::Running));
    let second = call(&sidecars, &spec, "pid", json!({})).await.unwrap();
    assert_eq!(first, second, "later calls reach the same process");
    sidecars.stop_all().await;
}

#[tokio::test]
async fn fr_26_params_and_results_cross_unchanged_and_the_sidecars_own_errors_come_back() {
    let world = World::new();
    let spec = world.spec(&[]);
    let sidecars = Sidecars::new(Arc::new(NoHost));
    let params = json!({ "a": [1, 2, { "b": null }], "text": "héllo" });
    assert_eq!(
        call(&sidecars, &spec, "echo", params.clone())
            .await
            .unwrap(),
        params
    );
    let error = sidecars.call(&spec, "fail", None).await.unwrap_err();
    assert_eq!(
        (error.code.code(), error.message.as_str()),
        (-32010, "it failed")
    );
    assert_eq!(call(&sidecars, &spec, "nope", json!({})).await, Err(-32601));
    sidecars.stop_all().await;
}

#[tokio::test]
async fn fr_26_the_sidecar_is_told_who_it_serves() {
    let world = World::new();
    let spec = world.spec(&[]);
    let sidecars = Sidecars::new(Arc::new(NoHost));
    let init = call(&sidecars, &spec, "init", json!({})).await.unwrap();
    assert_eq!(
        init["sprout"],
        json!({ "id": "test.sample", "version": "1.2.3" })
    );
    assert_eq!(init["field"], json!({ "id": "field" }));
    assert_eq!(init["device"], json!({ "id": "local" }));
    assert_eq!(init["locale"], "id-ID");
    assert_eq!(init["apiVersion"], croft_core::API_VERSION);
    sidecars.stop_all().await;
}

#[tokio::test]
async fn fr_26_no_inherited_secret_reaches_a_sidecar() {
    let world = World::new();
    let spec = world.spec(&[]);
    let sidecars = Sidecars::new(Arc::new(NoHost));
    let names: Vec<String> =
        serde_json::from_value(call(&sidecars, &spec, "env", json!({})).await.unwrap()).unwrap();
    // `cargo test` itself sets CARGO_*, RUST* and more; none of it may arrive.
    let allowed = |name: &str| {
        let upper = name.to_ascii_uppercase();
        upper.starts_with("LC_")
            || upper.starts_with("CROFT_")
            || [
                "PATH",
                "HOME",
                "USER",
                "LOGNAME",
                "LANG",
                "LANGUAGE",
                "TZ",
                "TMPDIR",
                "TEMP",
                "TMP",
                "SYSTEMROOT",
                "WINDIR",
                "COMSPEC",
                "PATHEXT",
                "USERPROFILE",
                "APPDATA",
                "LOCALAPPDATA",
                "PROGRAMDATA",
            ]
            .contains(&upper.as_str())
    };
    let leaked: Vec<&String> = names.iter().filter(|n| !allowed(n)).collect();
    assert!(leaked.is_empty(), "leaked into the sidecar: {leaked:?}");
    assert!(names.iter().any(|n| n == "CROFT_SPROUT_ID"));
    sidecars.stop_all().await;
}

#[tokio::test]
async fn fr_26_an_idle_sidecar_stops_after_five_minutes_and_the_next_call_starts_it_again() {
    let world = World::new();
    let spec = world.spec(&[]);
    let sidecars = Sidecars::new(Arc::new(NoHost));
    let mut events = sidecars.subscribe();
    let first = call(&sidecars, &spec, "pid", json!({})).await.unwrap();

    // The clock is paused only now: with a process to wait for, a clock paused from the start
    // would jump past the handshake's own timeout.
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(4 * 60 + 59)).await;
    tokio::task::yield_now().await;
    assert_eq!(sidecars.status(&spec.key), Some(Status::Running), "not yet");
    tokio::time::advance(Duration::from_secs(2)).await;
    tokio::time::resume();
    until(&mut events, |s| *s == Status::Sleeping).await;

    let second = call(&sidecars, &spec, "pid", json!({})).await.unwrap();
    assert_ne!(first, second, "a new process");
    sidecars.stop_all().await;
}

#[tokio::test]
async fn fr_26_a_sidecar_is_not_stopped_for_being_idle_while_a_view_of_its_sprout_is_live() {
    let world = World::new();
    let spec = world.spec(&[]);
    let sidecars = Sidecars::new(Arc::new(NoHost));
    let mut events = sidecars.subscribe();
    let first = call(&sidecars, &spec, "pid", json!({})).await.unwrap();
    sidecars.set_views_live(&spec.key.sprout, true);

    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(30 * 60)).await;
    tokio::task::yield_now().await;
    assert_eq!(sidecars.status(&spec.key), Some(Status::Running));

    // The last view froze: the idle time counts from now, not from the last call.
    sidecars.set_views_live(&spec.key.sprout, false);
    tokio::task::yield_now().await;
    tokio::time::advance(Duration::from_secs(4 * 60 + 59)).await;
    tokio::task::yield_now().await;
    assert_eq!(sidecars.status(&spec.key), Some(Status::Running), "not yet");
    tokio::time::advance(Duration::from_secs(2)).await;
    tokio::time::resume();
    until(&mut events, |s| *s == Status::Sleeping).await;

    let second = call(&sidecars, &spec, "pid", json!({})).await.unwrap();
    assert_ne!(first, second, "a fresh process after the idle stop");
    sidecars.stop_all().await;
}

#[tokio::test]
async fn fr_26_a_sidecar_that_starts_again_says_why_the_last_process_ended() {
    let world = World::new();
    let spec = world.spec(&[]);
    let sidecars = Sidecars::new(Arc::new(NoHost));
    let mut events = sidecars.subscribe();
    call(&sidecars, &spec, "pid", json!({})).await.unwrap();
    let restarted = |events: &mut Receiver<Event>| {
        while let Ok(event) = events.try_recv() {
            if let Event::Restarted { after, .. } = event {
                return Some(after);
            }
        }
        None
    };
    assert_eq!(
        restarted(&mut events),
        None,
        "the first start is no restart"
    );

    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(5 * 60 + 1)).await;
    tokio::time::resume();
    until(&mut events, |s| *s == Status::Sleeping).await;
    call(&sidecars, &spec, "pid", json!({})).await.unwrap();
    let mut seen = None;
    for _ in 0..50 {
        // Events that were skipped while waiting for the status are gone: look at what's left.
        seen = seen.or(restarted(&mut events));
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(seen, Some(After::Idle));
    sidecars.stop_all().await;
}

#[tokio::test]
async fn fr_26_keep_alive_is_never_stopped_for_being_idle() {
    let world = World::new();
    let mut spec = world.spec(&[]);
    spec.keep_alive = true;
    let sidecars = Sidecars::new(Arc::new(NoHost));
    let first = call(&sidecars, &spec, "pid", json!({})).await.unwrap();
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(60 * 60)).await;
    tokio::time::resume();
    tokio::task::yield_now().await;
    assert_eq!(sidecars.status(&spec.key), Some(Status::Running));
    assert_eq!(
        call(&sidecars, &spec, "pid", json!({})).await.unwrap(),
        first
    );
    sidecars.stop_all().await;
}

#[tokio::test]
async fn fr_26_a_call_in_flight_keeps_a_sidecar_from_going_idle() {
    let world = World::new();
    let spec = world.spec(&[]);
    let sidecars = Sidecars::new(Arc::new(NoHost));
    let mut events = sidecars.subscribe();
    call(&sidecars, &spec, "pid", json!({})).await.unwrap();
    let busy = {
        let (sidecars, spec) = (sidecars.clone(), spec.clone());
        tokio::spawn(async move { sidecars.call(&spec, "hang", None).await })
    };
    until(&mut events, |s| *s == Status::Running).await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(20 * 60)).await;
    tokio::time::resume();
    tokio::task::yield_now().await;
    assert_eq!(sidecars.status(&spec.key), Some(Status::Running));
    busy.abort();
    sidecars.stop_all().await;
}

#[tokio::test]
async fn fr_26_a_crashed_sidecar_is_restarted_with_a_growing_delay() {
    let world = World::new();
    let spec = world.spec(&["--exit-at-start"]);
    let sidecars = Sidecars::with_timing(Arc::new(NoHost), fast());
    let mut events = sidecars.subscribe();
    // It dies every time it starts: the delays double up to the cap, and then Croft stops trying.
    let waiting = {
        let (sidecars, spec) = (sidecars.clone(), spec.clone());
        tokio::spawn(async move { sidecars.call(&spec, "pid", None).await })
    };
    let mut delays = Vec::new();
    while let Status::Restarting { attempt, delay } = until(&mut events, |s| {
        matches!(s, Status::Restarting { .. } | Status::Crashed)
    })
    .await
    {
        delays.push((attempt, delay.as_millis()));
    }
    assert_eq!(
        delays,
        [(1, 10), (2, 20), (3, 40), (4, 80), (5, 160)],
        "the delay doubles, five restarts"
    );
    // The call that started it all learns it failed rather than waiting for ever.
    let error = waiting.await.unwrap().unwrap_err();
    assert_eq!(error.code.code(), -32004);
    assert_eq!(
        error.error_data().and_then(|d| d.code).as_deref(),
        Some("croft-sidecars-call-crashed")
    );
    sidecars.stop_all().await;
}

#[tokio::test]
async fn fr_26_a_sidecar_that_dies_while_working_is_restarted_without_being_asked() {
    let world = World::new();
    let spec = world.spec(&[]);
    let sidecars = Sidecars::with_timing(Arc::new(NoHost), fast());
    let mut events = sidecars.subscribe();
    let first = call(&sidecars, &spec, "pid", json!({})).await.unwrap();

    // The call that was in flight when it died is answered, and answered with a failure.
    assert_eq!(
        call(&sidecars, &spec, "crash", json!({})).await,
        Err(-32004)
    );
    until(&mut events, |s| {
        matches!(s, Status::Restarting { attempt: 1, .. })
    })
    .await;
    until(&mut events, |s| *s == Status::Running).await;
    let second = call(&sidecars, &spec, "pid", json!({})).await.unwrap();
    assert_ne!(first, second, "a new process, back with nobody asking");
    sidecars.stop_all().await;
}

#[tokio::test]
async fn fr_12_a_crashed_part_shows_restart_show_log_and_turn_off() {
    let world = World::new();
    let fixed = world.root.path().join("fixed");
    let spec = world.spec(&["--exit-unless", fixed.to_str().unwrap()]);
    let sidecars = Sidecars::with_timing(Arc::new(NoHost), fast());
    let mut events = sidecars.subscribe();
    let _ = sidecars.call(&spec, "pid", None).await;
    until(&mut events, |s| *s == Status::Crashed).await;

    // The panel's three buttons. Show log: what Croft knows is in the file.
    let log = sidecars.log_path(&spec.key).unwrap();
    let text = fs::read_to_string(&log).unwrap();
    assert!(text.contains("-- stopped: "), "{text}");

    // Calls say why instead of waiting.
    assert_eq!(call(&sidecars, &spec, "pid", json!({})).await, Err(-32004));

    // Restart: after the cause is fixed it runs.
    fs::write(&fixed, "").unwrap();
    sidecars.restart(&spec.key);
    until(&mut events, |s| *s == Status::Running).await;
    assert!(call(&sidecars, &spec, "pid", json!({})).await.is_ok());

    // Turn off: stopped, and calls are refused until it's restarted.
    sidecars.turn_off(&spec.key);
    until(&mut events, |s| *s == Status::Off).await;
    let error = sidecars.call(&spec, "pid", None).await.unwrap_err();
    assert_eq!(
        error.error_data().and_then(|d| d.code).as_deref(),
        Some("croft-sidecars-call-off")
    );
    sidecars.restart(&spec.key);
    until(&mut events, |s| *s == Status::Running).await;
    assert!(call(&sidecars, &spec, "pid", json!({})).await.is_ok());
    sidecars.stop_all().await;
}

#[tokio::test]
async fn fr_12_what_a_sidecar_writes_to_standard_error_is_in_its_log() {
    let world = World::new();
    let spec = world.spec(&[]);
    let sidecars = Sidecars::new(Arc::new(NoHost));
    call(
        &sidecars,
        &spec,
        "log",
        json!({ "text": "the cache is warm" }),
    )
    .await
    .unwrap();
    let log = sidecars.log_path(&spec.key).unwrap();
    let found = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            if fs::read_to_string(&log).is_ok_and(|t| t.contains("the cache is warm")) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await;
    assert!(found.is_ok(), "the line never reached the log");
    sidecars.stop_all().await;
}

#[tokio::test]
async fn fr_26_dropping_a_call_cancels_it_in_the_sidecar() {
    let world = World::new();
    let spec = world.spec(&[]);
    let sidecars = Sidecars::new(Arc::new(NoHost));
    let slow = tokio::time::timeout(
        Duration::from_millis(300),
        sidecars.call(&spec, "hang", None),
    );
    assert!(slow.await.is_err(), "it never answers");
    let cancelled = call(&sidecars, &spec, "cancelled", json!({}))
        .await
        .unwrap();
    assert_eq!(cancelled.as_array().map(Vec::len), Some(1), "{cancelled}");
    sidecars.stop_all().await;
}

#[tokio::test]
async fn fr_26_a_sidecar_publishes_events_only_under_its_own_id() {
    let world = World::new();
    let spec = world.spec(&[]);
    let sidecars = Sidecars::new(Arc::new(NoHost));
    let mut events = sidecars.subscribe();
    call(
        &sidecars,
        &spec,
        "publish",
        json!({ "topic": "test.sample.changed", "payload": { "n": 1 } }),
    )
    .await
    .unwrap();
    let published = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            if let Ok(Event::Published {
                topic,
                payload,
                key,
            }) = events.recv().await
            {
                return (key, topic, payload);
            }
        }
    })
    .await
    .unwrap();
    assert_eq!(
        published,
        (
            spec.key.clone(),
            "test.sample.changed".to_owned(),
            json!({ "n": 1 })
        )
    );
    assert_eq!(
        call(
            &sidecars,
            &spec,
            "publish",
            json!({ "topic": "other.thing", "payload": 1 })
        )
        .await,
        Err(-32602),
        "someone else's topic"
    );
    assert_eq!(
        call(
            &sidecars,
            &spec,
            "publish",
            json!({ "topic": "test.sampler", "payload": 1 })
        )
        .await,
        Err(-32602),
        "a longer id is not this id"
    );
    sidecars.stop_all().await;
}

#[tokio::test]
async fn fr_26_progress_passes_through() {
    let world = World::new();
    let spec = world.spec(&[]);
    let sidecars = Sidecars::new(Arc::new(NoHost));
    let mut events = sidecars.subscribe();
    call(
        &sidecars,
        &spec,
        "progress",
        json!({ "token": "t", "value": { "done": 2 } }),
    )
    .await
    .unwrap();
    let params = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            if let Ok(Event::Progress { params, .. }) = events.recv().await {
                return params;
            }
        }
    })
    .await
    .unwrap();
    assert_eq!(params, json!({ "token": "t", "value": { "done": 2 } }));
    sidecars.stop_all().await;
}

// --- host calls from a sidecar go through the broker -----------------------------------------

struct Brokered {
    world: World,
    sidecars: Sidecars,
    field: String,
    folder: PathBuf,
}

impl Brokered {
    fn new() -> Self {
        let world = World::new();
        let paths = Paths::under(&world.root.path().join("croft"));
        let field = Fields::new(paths.clone())
            .create(FieldSpec::blank())
            .unwrap()
            .id;
        let folder = world.root.path().join("project");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("a.md"), "# a").unwrap();
        let project = Project {
            id: "p1".into(),
            root: folder.clone(),
            name: "demo".into(),
            kinds: Vec::new(),
            nested: Vec::new(),
        };
        let api = Api::new(paths.clone(), Arc::new(Broker::new(paths)));
        let host = BrokeredHost::new(Arc::new(api), move |_| Some(project.clone()));
        Self {
            world,
            sidecars: Sidecars::new(Arc::new(host)),
            field,
            folder,
        }
    }

    /// A dev sprout on in the field with these permissions.
    fn sprout(&self, permissions: &str) -> Spec {
        let dir = self.world.root.path().join("sprout");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("sprout.toml"),
            format!(
                "id = \"test.sample\"\nname = \"Sample\"\nversion = \"1.0.0\"\napi = \"^0.7\"\n\
                 license = \"Apache-2.0\"\n\n[[parts]]\nid = \"main\"\nrequired = true\n{permissions}\n\
                 \n[sidecar]\ncommand = \"sidecar/bin\"\n"
            ),
        )
        .unwrap();
        let paths = Paths::under(&self.world.root.path().join("croft"));
        let sprouts = Sprouts::new(paths);
        sprouts.add_dev(&dir).unwrap();
        sprouts.enable(&self.field, "test.sample").unwrap();
        Spec {
            key: Key::new(&self.field, "test.sample"),
            ..self.world.spec(&[])
        }
    }

    async fn read_note(&self, spec: &Spec) -> Result<Value, i64> {
        call(
            &self.sidecars,
            spec,
            "host",
            json!({ "method": "fs.read", "params": { "uri": "croft://local/p1/a.md" } }),
        )
        .await
    }
}

#[tokio::test]
async fn fr_41_a_host_call_from_a_sidecar_is_denied_without_the_permission() {
    let case = Brokered::new();
    let spec = case.sprout("");
    assert_eq!(case.read_note(&spec).await, Err(-32000));
    case.sidecars.stop_all().await;
}

#[tokio::test]
async fn fr_41_a_host_call_from_a_sidecar_is_served_with_the_permission() {
    let case = Brokered::new();
    let spec = case.sprout(r#"permissions = { fs = { read = ["project"] } }"#);
    let read = case.read_note(&spec).await.unwrap();
    assert!(read.to_string().contains("# a"), "{read}");
    // Write was never declared.
    let write = call(
        &case.sidecars,
        &spec,
        "host",
        json!({ "method": "fs.write", "params": { "uri": "croft://local/p1/b.md", "text": "x" } }),
    )
    .await;
    assert_eq!(write, Err(-32000));
    assert!(!case.folder.join("b.md").exists());
    case.sidecars.stop_all().await;
}

// --- the manifest ---------------------------------------------------------------------------

struct Manifests {
    root: tempfile::TempDir,
    sprouts: Sprouts,
    paths: Paths,
    field: String,
}

impl Manifests {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths::under(&root.path().join("croft"));
        let field = Fields::new(paths.clone())
            .create(FieldSpec::blank())
            .unwrap()
            .id;
        Self {
            sprouts: Sprouts::new(paths.clone()),
            root,
            paths,
            field,
        }
    }

    fn install(&self, sidecar: &str, enable: bool) {
        let dir = self.root.path().join("sprout");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("sprout.toml"),
            format!(
                "id = \"test.sample\"\nname = \"Sample\"\nversion = \"1.0.0\"\napi = \"^0.7\"\n\
                 license = \"Apache-2.0\"\n\n[[parts]]\nid = \"main\"\nrequired = true\n{sidecar}\n"
            ),
        )
        .unwrap();
        self.sprouts.add_dev(&dir).unwrap();
        if enable {
            self.sprouts.enable(&self.field, "test.sample").unwrap();
        }
    }

    fn spec(&self, target: &str) -> Result<Spec, RpcError> {
        spec_for_target(
            &self.sprouts,
            &self.paths,
            &self.field,
            "test.sample",
            "en",
            target,
        )
    }
}

fn data_code(error: &RpcError) -> Option<String> {
    error.error_data().and_then(|d| d.code)
}

#[test]
fn fr_26_the_manifest_says_how_to_start_the_sidecar() {
    let case = Manifests::new();
    case.install(
        "\n[sidecar]\ncommand = \"sidecar/bin --fast\"\nkeepAlive = true\n",
        true,
    );
    let spec = case.spec("aarch64-apple-darwin").unwrap();
    let dir = case.sprouts.get("test.sample").unwrap().dir;
    assert_eq!(spec.program, dir.join("sidecar/bin"));
    assert_eq!(spec.args, ["--fast"]);
    assert_eq!(spec.cwd, dir);
    assert!(spec.keep_alive);
    assert_eq!(spec.key, Key::new(&case.field, "test.sample"));
    assert!(spec.log.starts_with(case.paths.logs()));
}

#[test]
fn fr_26_a_command_by_target_picks_this_computers_and_none_is_not_available() {
    let case = Manifests::new();
    case.install(
        "\n[sidecar.command]\naarch64-apple-darwin = \"mac/bin\"\nx86_64-pc-windows-msvc = \"win/bin.exe\"\n",
        true,
    );
    let mac = case.spec("aarch64-apple-darwin").unwrap();
    assert!(mac.program.ends_with("mac/bin"));
    let linux = case.spec("x86_64-unknown-linux-gnu").unwrap_err();
    assert_eq!(linux.code, ErrorCode::NotAvailable);
    assert_eq!(
        data_code(&linux).as_deref(),
        Some("croft-sidecars-spec-target")
    );
}

#[test]
fn fr_26_a_sprout_without_a_sidecar_or_that_is_off_is_not_available() {
    let case = Manifests::new();
    case.install("", true);
    let none = case.spec("aarch64-apple-darwin").unwrap_err();
    assert_eq!(
        (none.code, data_code(&none).as_deref()),
        (ErrorCode::NotAvailable, Some("croft-sidecars-spec-none"))
    );

    let case = Manifests::new();
    case.install("\n[sidecar]\ncommand = \"sidecar/bin\"\n", false);
    let off = case.spec("aarch64-apple-darwin").unwrap_err();
    assert_eq!(
        (off.code, data_code(&off).as_deref()),
        (ErrorCode::NotAvailable, Some("croft-sidecars-spec-off"))
    );
}

#[test]
fn fr_26_a_command_cannot_leave_the_sprout_folder() {
    for command in ["../elsewhere/bin", "/usr/bin/anything"] {
        let case = Manifests::new();
        case.install(&format!("\n[sidecar]\ncommand = \"{command}\"\n"), true);
        let error = case.spec("aarch64-apple-darwin").unwrap_err();
        assert_eq!(
            data_code(&error).as_deref(),
            Some("croft-sidecars-spec-program"),
            "{command}"
        );
    }
    // A bare program name is looked up on PATH, like `node sidecar.mjs`.
    let case = Manifests::new();
    case.install("\n[sidecar]\ncommand = \"node sidecar.mjs\"\n", true);
    let spec = case.spec("aarch64-apple-darwin").unwrap();
    assert_eq!(
        (spec.program.as_path(), spec.args.as_slice()),
        (Path::new("node"), &["sidecar.mjs".to_owned()][..])
    );
}

#[tokio::test]
async fn fr_12_stopping_a_sidecar_clears_its_recovery_panel() {
    let world = World::new();
    let spec = world.spec(&[]);
    let sidecars = Sidecars::with_timing(Arc::new(NoHost), fast());
    call(&sidecars, &spec, "pid", json!({})).await.unwrap();
    let mut events = sidecars.subscribe();
    sidecars.turn_off(&spec.key);
    until(&mut events, |s| *s == Status::Off).await;

    sidecars.stop(&spec.key).await;
    assert_eq!(
        until(&mut events, |_| true).await,
        Status::Sleeping,
        "a window showing the panel is told it is gone"
    );
}

#[tokio::test]
async fn fr_26_a_deleted_fields_sidecars_stop_and_the_others_stay() {
    let world = World::new();
    let gone = Spec {
        keep_alive: true,
        ..world.spec(&[])
    };
    let kept = Spec {
        key: Key::new("other", "test.sample"),
        ..gone.clone()
    };
    let sidecars = Sidecars::new(Arc::new(NoHost));
    call(&sidecars, &gone, "pid", json!({})).await.unwrap();
    call(&sidecars, &kept, "pid", json!({})).await.unwrap();

    sidecars.stop_field("field").await;
    assert_eq!(sidecars.status(&gone.key), None);
    assert_eq!(sidecars.status(&kept.key), Some(Status::Running));
    sidecars.stop_all().await;
}

// --- starting without a call (Farmhand M2-8, FR-26) -------------------------------------------

#[tokio::test]
async fn fr_26_start_runs_a_stopped_sidecar_and_leaves_a_running_one_alone() {
    let world = World::new();
    let spec = world.spec(&[]);
    let sidecars = Sidecars::with_timing(Arc::new(NoHost), fast());
    let mut events = sidecars.subscribe();

    // No call was made: start is what runs it.
    sidecars.start(&spec);
    until(&mut events, |s| *s == Status::Running).await;
    let first = call(&sidecars, &spec, "pid", json!({})).await.unwrap();

    // A second start of a running sidecar is not a restart.
    sidecars.start(&spec);
    let second = call(&sidecars, &spec, "pid", json!({})).await.unwrap();
    assert_eq!(first, second, "start left the running process alone");

    // Stop (the status bar's button) keeps it stopped; Start runs a new process.
    sidecars.turn_off(&spec.key);
    until(&mut events, |s| *s == Status::Off).await;
    assert_eq!(sidecars.status(&spec.key), Some(Status::Off));
    sidecars.start(&spec);
    until(&mut events, |s| *s == Status::Running).await;
    let third = call(&sidecars, &spec, "pid", json!({})).await.unwrap();
    assert_ne!(first, third, "a stopped sidecar starts as a new process");
    sidecars.stop_all().await;
}

#[tokio::test]
async fn fr_26_start_runs_a_sidecar_that_gave_up_once_the_cause_is_fixed() {
    let world = World::new();
    let fixed = world.root.path().join("fixed");
    let spec = world.spec(&["--exit-unless", fixed.to_str().unwrap()]);
    let sidecars = Sidecars::with_timing(Arc::new(NoHost), fast());
    let mut events = sidecars.subscribe();
    sidecars.start(&spec);
    until(&mut events, |s| *s == Status::Crashed).await;

    fs::write(&fixed, "").unwrap();
    sidecars.start(&spec);
    until(&mut events, |s| *s == Status::Running).await;
    assert!(call(&sidecars, &spec, "pid", json!({})).await.is_ok());
    sidecars.stop_all().await;
}
