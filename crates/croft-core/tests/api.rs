// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The plugin API router and its in-host namespaces (L2-4b, FR-40, FR-41).

#![allow(clippy::unwrap_used)]

use std::fs;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use croft_core::api::CallError;
use croft_core::api::{Api, Endpoint, Notice, Origin, Runner};
use croft_core::broker::Broker;
use croft_core::fields::{FieldSpec, Fields};
use croft_core::paths::Paths;
use croft_core::projects::Project;
use croft_core::settings::{Scope, SettingValue, Settings};
use croft_core::sprouts::Sprouts;
use serde_json::{Value, json};
use tokio::sync::broadcast::Receiver;

struct World {
    root: tempfile::TempDir,
    paths: Paths,
    api: Api,
    notices: Mutex<Receiver<Notice>>,
    field: String,
    project: Project,
}

impl World {
    fn new() -> Self {
        Self::with_cap(croft_core::api::CACHE_CAP)
    }

    fn with_cap(cap: u64) -> Self {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths::under(&root.path().join("croft"));
        let field = Fields::new(paths.clone())
            .create(FieldSpec::blank())
            .unwrap()
            .id;
        let folder = root.path().join("project");
        fs::create_dir_all(&folder).unwrap();
        let api = Api::new(paths.clone(), Arc::new(Broker::new(paths.clone()))).with_cache_cap(cap);
        Self {
            notices: Mutex::new(api.subscribe()),
            project: Project {
                id: "p1".into(),
                root: folder,
                name: "demo".into(),
                kinds: vec!["git".into()],
                nested: Vec::new(),
            },
            api,
            paths,
            field,
            root,
        }
    }

    /// A dev sprout on in the field. `extra` is more manifest, such as `[[contributes.commands]]`.
    fn sprout(&self, name: &str, extra: &str) -> String {
        let folder = self.root.path().join(name);
        fs::create_dir_all(&folder).unwrap();
        let id = format!("test.{name}");
        fs::write(
            folder.join("sprout.toml"),
            format!(
                "id = \"{id}\"\nname = \"{name}\"\nversion = \"1.0.0\"\napi = \"^0.7\"\n\
                 license = \"Apache-2.0\"\n\n[[parts]]\nid = \"main\"\nrequired = true\n{extra}\n"
            ),
        )
        .unwrap();
        let sprouts = Sprouts::new(self.paths.clone());
        sprouts.add_dev(&folder).unwrap();
        sprouts.enable(&self.field, &id).unwrap();
        id
    }

    fn origin<'a>(&'a self, sprout: &'a str, endpoint: Endpoint) -> Origin<'a> {
        Origin {
            field: &self.field,
            sprout,
            endpoint,
            project: Some(&self.project),
            open: std::slice::from_ref(&self.project),
        }
    }

    fn call(&self, sprout: &str, method: &str, params: Value) -> Result<Value, i32> {
        self.call_as(sprout, Endpoint::View, method, params)
    }

    fn call_as(
        &self,
        sprout: &str,
        endpoint: Endpoint,
        method: &str,
        params: Value,
    ) -> Result<Value, i32> {
        self.api
            .call(&self.origin(sprout, endpoint), method, &params)
            .map_err(|e| e.code)
    }

    fn drain(&self) -> Vec<Notice> {
        let mut notices = self.notices.lock().unwrap();
        std::iter::from_fn(|| notices.try_recv().ok()).collect()
    }
}

fn delivered(notices: &[Notice], method: &str) -> Vec<(String, Value)> {
    notices
        .iter()
        .filter_map(|n| match n {
            Notice::Deliver {
                sprout,
                method: m,
                params,
                ..
            } if *m == method => Some((sprout.clone(), params.clone())),
            _ => None,
        })
        .collect()
}

#[test]
fn fr40_a_method_that_goes_to_the_sprout_is_not_served_to_it() {
    let w = World::new();
    let id = w.sprout("a", "");
    for method in [
        "lifecycle.saveState",
        "lifecycle.hidden",
        "jobs.cancel",
        "events.event",
        "settings.changed",
        "nope",
        "nope.nope",
    ] {
        assert_eq!(w.call(&id, method, json!({})), Err(-32601), "{method}");
    }
}

#[test]
fn fr41_a_sprout_that_isnt_on_in_the_field_is_denied_every_call() {
    let w = World::new();
    for method in [
        "projects.active",
        "events.subscribe",
        "jobs.start",
        "settings.get",
    ] {
        assert_eq!(
            w.call("test.ghost", method, json!({})),
            Err(-32000),
            "{method}"
        );
    }
}

struct Echo(Mutex<Vec<(String, String, Value)>>);
impl Runner for Echo {
    fn execute(&self, _: &str, owner: &str, id: &str, args: &Value) -> Result<Value, CallError> {
        self.0
            .lock()
            .unwrap()
            .push((owner.into(), id.into(), args.clone()));
        Ok(json!("ran"))
    }
}

#[test]
fn fr40_commands_are_registered_under_the_sprouts_own_id() {
    let w = World::new();
    let id = w.sprout("a", "");
    let ok = |c: &str| json!({ "id": format!("{id}.{c}"), "title": "T" });
    assert_eq!(
        w.call(&id, "commands.register", ok("open")),
        Ok(Value::Null)
    );
    assert_eq!(w.call(&id, "commands.register", ok("open")), Err(-32003));
    assert_eq!(
        w.call(
            &id,
            "commands.register",
            json!({ "id": "other.x.y", "title": "T" })
        ),
        Err(-32000)
    );
    assert_eq!(
        w.call(
            &id,
            "commands.register",
            json!({ "id": "croft.x.y", "title": "T" })
        ),
        Err(-32000)
    );
    assert_eq!(
        w.call(
            &id,
            "commands.register",
            json!({ "id": "nodots", "title": "T" })
        ),
        Err(-32602)
    );
    assert_eq!(
        w.api.registered_commands(&w.field),
        vec![(format!("{id}.open"), "T".into(), id.clone())]
    );
    assert!(w.drain().contains(&Notice::CommandsChanged));
    // Croft's own commands can't be registered over.
    assert_eq!(
        w.call(
            &id,
            "commands.register",
            json!({ "id": "croft.project.open", "title": "T" })
        ),
        Err(-32000)
    );
}

#[test]
fn fr_70_a_sprout_reads_which_of_its_parts_are_on() {
    let w = World::new();
    let id = w.sprout(
        "p",
        "\n[[parts]]\nid = \"extra\"\ntitle = \"Extra\"\ndefault = false\n",
    );
    let list = |w: &World| w.call(&id, "parts.list", json!({})).unwrap();
    let mut got = list(&w)["parts"].clone();
    assert_eq!(
        got[0],
        json!({ "id": "main", "required": true, "on": true })
    );
    assert_eq!(
        got[1],
        json!({ "id": "extra", "title": "Extra", "required": false, "on": false })
    );
    Sprouts::new(w.paths.clone())
        .set_parts(&w.field, &id, &["main".to_owned(), "extra".to_owned()])
        .unwrap();
    got = list(&w)["parts"].clone();
    assert_eq!(got[1]["on"], json!(true));
    assert_eq!(got.as_array().unwrap().len(), 2);
}

#[test]
fn fr_69_a_sprout_checks_the_menu_item_of_its_own_command_only() {
    let w = World::new();
    let a = w.sprout("a", "");
    let b = w.sprout("b", "");
    for (sprout, id) in [
        (&a, format!("{a}.view.grid")),
        (&b, format!("{b}.view.list")),
    ] {
        w.call(
            sprout,
            "commands.register",
            json!({ "id": id, "title": "T" }),
        )
        .unwrap();
    }
    let grid = format!("{a}.view.grid");
    w.drain();
    let on = json!({ "id": grid, "checked": true });
    assert_eq!(
        w.call(&a, "commands.setChecked", on.clone()),
        Ok(Value::Null)
    );
    assert_eq!(w.api.checked_commands(&w.field, &a), vec![grid.clone()]);
    assert!(w.drain().contains(&Notice::SwitchersChanged {
        field: w.field.clone()
    }));
    // Said again: nothing changed, so the menu isn't built again.
    assert_eq!(w.call(&a, "commands.setChecked", on), Ok(Value::Null));
    assert!(w.drain().is_empty());
    // Not a command it owns, not a command at all, or no `checked`.
    assert_eq!(
        w.call(
            &b,
            "commands.setChecked",
            json!({ "id": grid, "checked": true })
        ),
        Err(-32000)
    );
    assert_eq!(
        w.call(
            &a,
            "commands.setChecked",
            json!({ "id": "a.no.such", "checked": true })
        ),
        Err(-32000)
    );
    assert_eq!(
        w.call(&a, "commands.setChecked", json!({ "id": grid })),
        Err(-32602)
    );
    assert_eq!(
        w.call(
            &a,
            "commands.setChecked",
            json!({ "id": grid, "checked": false })
        ),
        Ok(Value::Null)
    );
    assert!(w.api.checked_commands(&w.field, &a).is_empty());
    // A sprout that stops takes its check marks with it.
    w.call(
        &a,
        "commands.setChecked",
        json!({ "id": grid, "checked": true }),
    )
    .unwrap();
    w.api.forget(&w.field, &a);
    assert!(w.api.checked_commands(&w.field, &a).is_empty());
}

#[test]
fn fr40_a_command_runs_through_its_owner() {
    let w = World::new();
    let a = w.sprout(
        "a",
        "\n[[contributes.commands]]\nid = \"test.a.declared\"\npart = \"main\"\ntitle = \"Declared\"\n",
    );
    let b = w.sprout("b", "");
    w.call(
        &b,
        "commands.register",
        json!({ "id": "test.b.dyn", "title": "D" }),
    )
    .unwrap();
    let id = |s: &str| json!({ "id": s, "args": [1] });
    assert_eq!(
        w.call(&a, "commands.execute", id("test.b.dyn")),
        Err(-32004)
    );
    let echo = Arc::new(Echo(Mutex::new(Vec::new())));
    w.api.set_runner(echo.clone());
    for command in ["test.b.dyn", "test.a.declared", "croft.settings.open"] {
        assert_eq!(
            w.call(&a, "commands.execute", id(command)),
            Ok(json!("ran"))
        );
    }
    assert_eq!(
        w.call(&a, "commands.execute", id("test.b.missing")),
        Err(-32002)
    );
    let owners: Vec<_> = echo
        .0
        .lock()
        .unwrap()
        .iter()
        .map(|(o, ..)| o.clone())
        .collect();
    assert_eq!(owners, [b, a, "croft".to_string()]);
}

#[test]
fn fr40_projects_are_named_by_id_and_address() {
    let w = World::new();
    let id = w.sprout("a", "");
    let other = Project {
        id: "p2".into(),
        name: "other".into(),
        ..w.project.clone()
    };
    let open = [w.project.clone(), other];
    let origin = Origin {
        open: &open,
        ..w.origin(&id, Endpoint::View)
    };
    let call = |m: &str, p: Value| w.api.call(&origin, m, &p).map_err(|e| e.code);
    let listed = call("projects.list", json!({})).unwrap();
    assert_eq!(listed["projects"].as_array().unwrap().len(), 2);
    assert_eq!(listed["projects"][0]["kinds"], json!(["git"]));
    assert_eq!(
        call("projects.active", json!({})).unwrap()["project"]["id"],
        "p1"
    );
    assert_eq!(
        call("projects.roots", json!({ "projectId": "p2" })),
        Ok(json!({ "roots": ["croft://local/p2/"] }))
    );
    assert_eq!(
        call("projects.roots", json!({ "projectId": "p3" })),
        Err(-32002)
    );
    // A kind a sprout adds is seen in the list and in the active project.
    assert_eq!(
        call(
            "projects.addKind",
            json!({ "projectId": "p1", "kind": "rust" })
        ),
        Ok(Value::Null)
    );
    assert_eq!(
        call("projects.active", json!({})).unwrap()["project"]["kinds"],
        json!(["git", "rust"])
    );
    assert_eq!(
        call(
            "projects.addKind",
            json!({ "projectId": "p3", "kind": "rust" })
        ),
        Err(-32002)
    );
    // The project's path appears nowhere (ADR-58).
    assert!(!listed.to_string().contains(w.root.path().to_str().unwrap()));
}

#[test]
fn fr40_the_selection_stays_in_its_project_and_is_announced() {
    let w = World::new();
    let id = w.sprout("a", "");
    let b = w.sprout("b", "");
    w.call(
        &b,
        "events.subscribe",
        json!({ "topic": "selection.changed" }),
    )
    .unwrap();
    let empty = w.call(&id, "projects.selection", json!({})).unwrap();
    assert_eq!(empty["selection"]["uris"], json!([]));
    let selection = json!({ "selection": { "uris": ["croft://local/p1/a.md"] } });
    assert_eq!(
        w.call(&id, "projects.setSelection", selection),
        Ok(Value::Null)
    );
    let now = w.call(&id, "projects.selection", json!({})).unwrap();
    assert_eq!(now["selection"]["projectId"], "p1");
    assert_eq!(now["selection"]["uris"], json!(["croft://local/p1/a.md"]));
    let events = delivered(&w.drain(), "events.event");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].0, b);
    assert_eq!(events[0].1["topic"], "selection.changed");
    for bad in [
        json!({ "selection": { "uris": ["croft://local/p2/a.md"] } }),
        json!({ "selection": { "uris": ["/etc/passwd"] } }),
        json!({ "selection": { "uris": ["croft://other/p1/a.md"] } }),
        json!({ "selection": { "projectId": "p1", "uris": [3] } }),
    ] {
        assert_eq!(w.call(&id, "projects.setSelection", bad), Err(-32602));
    }
    assert_eq!(
        w.call(
            &id,
            "projects.setSelection",
            json!({ "selection": { "projectId": "p9", "uris": [] } })
        ),
        Err(-32002)
    );
}

#[test]
fn fr40_events_are_namespaced_by_the_sprout_that_publishes_them() {
    let w = World::new();
    let a = w.sprout("a", "");
    let b = w.sprout("b", "");
    let sub = |s: &str, t: &str| w.call(s, "events.subscribe", json!({ "topic": t }));
    sub(&b, "test.a.ping").unwrap();
    sub(&a, "test.a.ping").unwrap();
    let publish = |t: &str| {
        w.call(
            &a,
            "events.publish",
            json!({ "topic": t, "payload": { "n": 1 } }),
        )
    };
    assert_eq!(publish("test.b.ping"), Err(-32000));
    assert_eq!(publish("theme.changed"), Err(-32000));
    assert_eq!(publish("test.a.ping"), Ok(Value::Null));
    let got = delivered(&w.drain(), "events.event");
    let mut to: Vec<_> = got.iter().map(|(s, _)| s.clone()).collect();
    to.sort();
    assert_eq!(to, [a.clone(), b.clone()]);
    assert_eq!(
        got[0].1,
        json!({ "topic": "test.a.ping", "payload": { "n": 1 } })
    );
    // After unsubscribing, nothing arrives.
    w.call(&b, "events.unsubscribe", json!({ "topic": "test.a.ping" }))
        .unwrap();
    publish("test.a.ping").unwrap();
    assert_eq!(delivered(&w.drain(), "events.event").len(), 1);
    // Bad topics and big payloads.
    assert_eq!(sub(&a, "has space"), Err(-32602));
    let big = "x".repeat(2 * 1024 * 1024);
    assert_eq!(
        w.call(
            &a,
            "events.publish",
            json!({ "topic": "test.a.big", "payload": big })
        ),
        Err(-32602)
    );
    // Forgetting a sprout drops its topics.
    w.api.forget(&w.field, &a);
    publish("test.a.ping").unwrap();
    assert!(delivered(&w.drain(), "events.event").is_empty());
}

#[test]
fn fr40_the_hosts_topics_have_typed_payloads() {
    let w = World::new();
    let a = w.sprout("a", "");
    w.call(&a, "events.subscribe", json!({ "topic": "fs.changed" }))
        .unwrap();
    let good =
        json!({ "root": "croft://local/p1/", "paths": ["croft://local/p1/a"], "kind": "created" });
    w.api.publish_host(&w.field, "fs.changed", &good).unwrap();
    assert_eq!(delivered(&w.drain(), "events.event").len(), 1);
    let bad = json!({ "root": "croft://local/p1/", "paths": [], "kind": "exploded" });
    assert_eq!(
        w.api
            .publish_host(&w.field, "fs.changed", &bad)
            .unwrap_err()
            .code,
        -32602
    );
    assert_eq!(
        w.api
            .publish_host(&w.field, "made.up", &json!({}))
            .unwrap_err()
            .code,
        -32602
    );
    assert!(delivered(&w.drain(), "events.event").is_empty());
}

#[test]
fn fr40_a_sprout_reads_its_own_settings() {
    let w = World::new();
    let a = w.sprout("a", "");
    let b = w.sprout("b", "");
    let get = |s: &str, k: &str| w.call(s, "settings.get", json!({ "key": k }));
    assert_eq!(get(&a, "ui.size"), Ok(json!({ "value": null })));
    let scope = Scope::SproutInField {
        field: w.field.clone(),
        sprout: a.clone(),
    };
    let settings = Settings::new(w.paths.clone());
    settings
        .set(&scope, "ui.size", SettingValue::Integer(14))
        .unwrap();
    assert_eq!(get(&a, "ui.size"), Ok(json!({ "value": 14 })));
    // Not another sprout's.
    assert_eq!(get(&b, "ui.size"), Ok(json!({ "value": null })));
    assert_eq!(get(&a, "../x"), Err(-32602));
    w.api.setting_changed(&croft_core::settings::Change {
        scope,
        key: "ui.size".into(),
    });
    let sent = delivered(&w.drain(), "settings.changed");
    assert_eq!(sent, [(a, json!({ "key": "ui.size", "value": 14 }))]);
    // A change to Croft's own settings concerns no sprout.
    w.api.setting_changed(&croft_core::settings::Change {
        scope: Scope::Croft,
        key: "x".into(),
    });
    assert!(w.drain().is_empty());
}

#[test]
fn fr80_only_a_sidecar_gets_a_storage_path() {
    let w = World::new();
    let a = w.sprout("a", "");
    for method in ["storage.path", "storage.cachePath"] {
        assert_eq!(w.call(&a, method, json!({})), Err(-32000), "{method}");
    }
    let path = |m: &str| {
        let r = w.call_as(&a, Endpoint::Sidecar, m, json!({})).unwrap();
        std::path::PathBuf::from(r["path"].as_str().unwrap())
    };
    let (data, cache) = (path("storage.path"), path("storage.cachePath"));
    assert!(data.is_dir() && cache.is_dir() && data != cache);
    assert_eq!(data, w.paths.storage_dir(&w.field, &a).unwrap());
    // Another sprout has its own.
    let b = w.sprout("b", "");
    let theirs = w
        .call_as(&b, Endpoint::Sidecar, "storage.path", json!({}))
        .unwrap();
    assert_ne!(theirs["path"].as_str().unwrap(), data.to_str().unwrap());
    // Both halves see the sizes.
    fs::write(data.join("f"), vec![0; 10]).unwrap();
    fs::write(cache.join("c"), vec![0; 7]).unwrap();
    assert_eq!(
        w.call(&a, "storage.usage", json!({})),
        Ok(json!({ "dataBytes": 10, "cacheBytes": 7 }))
    );
}

#[test]
fn fr40_the_cache_stays_under_its_cap_oldest_first() {
    let w = World::with_cap(100);
    let a = w.sprout("a", "");
    let cache = w.paths.sprout_cache_dir(&w.field, &a).unwrap();
    fs::create_dir_all(cache.join("sub")).unwrap();
    let now = SystemTime::now();
    for (name, age) in [("old", 300), ("sub/mid", 200), ("new", 100)] {
        let file = fs::File::create(cache.join(name)).unwrap();
        file.set_len(60).unwrap();
        file.set_modified(now - Duration::from_secs(age)).unwrap();
    }
    let usage = w.call(&a, "storage.usage", json!({})).unwrap();
    assert_eq!(usage["cacheBytes"], 60);
    assert!(cache.join("new").exists());
    assert!(!cache.join("old").exists() && !cache.join("sub/mid").exists());
    // Asking for the path trims it too.
    fs::write(cache.join("big"), vec![0; 150]).unwrap();
    w.call_as(&a, Endpoint::Sidecar, "storage.cachePath", json!({}))
        .unwrap();
    assert!(!cache.join("big").exists() || !cache.join("new").exists());
}

#[test]
fn fr40_a_tool_in_the_cache_is_found_by_its_sidecar() {
    let w = World::new();
    let a = w.sprout("a", "");
    let ask = |t: &str, v: &str| json!({ "toolId": t, "version": v });
    let sidecar = |p: Value| w.call_as(&a, Endpoint::Sidecar, "tools.ensure", p);
    assert_eq!(w.call(&a, "tools.ensure", ask("ffmpeg", "7")), Err(-32004));
    assert_eq!(sidecar(ask("ffmpeg", "7")), Err(-32004));
    assert_eq!(sidecar(ask("../ffmpeg", "7")), Err(-32602));
    assert_eq!(sidecar(ask("ffmpeg", "a/b")), Err(-32602));
    fs::create_dir_all(w.paths.tool_cache().join("ffmpeg/7")).unwrap();
    let found = sidecar(ask("ffmpeg", "7")).unwrap();
    assert!(found["path"].as_str().unwrap().ends_with("7"));
}

#[test]
fn fr40_a_job_belongs_to_the_sprout_that_started_it() {
    let w = World::new();
    let a = w.sprout("a", "");
    let b = w.sprout("b", "");
    let token = w
        .call(
            &a,
            "jobs.start",
            json!({ "title": "Index", "cancellable": true }),
        )
        .unwrap()["token"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(w.api.jobs_running().len(), 1);
    let update = |s: &str, p: Value| {
        let mut params = p;
        params["token"] = json!(token);
        w.call(s, "jobs.update", params)
    };
    assert_eq!(update(&b, json!({ "fraction": 0.5 })), Err(-32002));
    assert_eq!(update(&a, json!({ "fraction": 2 })), Err(-32602));
    assert_eq!(
        update(&a, json!({ "fraction": 0.5, "message": "half" })),
        Ok(Value::Null)
    );
    let job = &w.api.jobs_running()[0];
    assert_eq!(
        (job.fraction, job.message.as_deref()),
        (Some(0.5), Some("half"))
    );
    assert_eq!(
        w.call(&b, "jobs.finish", json!({ "token": token })),
        Err(-32002)
    );
    // The user cancels; the sprout hears of it and finishes.
    w.drain();
    w.api.cancel_job(&token).unwrap();
    assert_eq!(
        delivered(&w.drain(), "jobs.cancel"),
        [(a.clone(), json!({ "token": token }))]
    );
    assert_eq!(
        w.call(&a, "jobs.finish", json!({ "token": token, "error": "x" })),
        Ok(Value::Null)
    );
    assert!(w.api.jobs_running().is_empty());
    assert_eq!(w.api.cancel_job(&token).unwrap_err().code, -32002);
}

#[test]
fn fr40_a_job_that_cant_be_cancelled_says_so_and_a_forgotten_sprout_leaves_none() {
    let w = World::new();
    let a = w.sprout("a", "");
    let token = w
        .call(&a, "jobs.start", json!({ "title": "Fixed" }))
        .unwrap()["token"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(w.api.cancel_job(&token).unwrap_err().code, -32003);
    w.api.forget(&w.field, &a);
    assert!(w.api.jobs_running().is_empty());
    for _ in 0..50 {
        w.call(&a, "jobs.start", json!({ "title": "x" })).unwrap();
    }
    assert_eq!(
        w.call(&a, "jobs.start", json!({ "title": "x" })),
        Err(-32602)
    );
}

#[test]
fn fr41_a_refused_call_is_logged_without_its_content() {
    let w = World::new();
    let a = w.sprout("a", "");
    let secret = "croft-secret-topic-text";
    let _ = w.call(
        &a,
        "events.publish",
        json!({ "topic": "theme.changed", "payload": secret }),
    );
    let log = fs::read_to_string(w.paths.logs().join("audit.log")).unwrap_or_default();
    assert!(log.contains("events.publish"), "{log}");
    assert!(!log.contains(secret));
}
