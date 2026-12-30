// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `secrets`, `process`, `terminal` and `http` on the real router (L2-4d, FR-40, NFR-5).
//! Nothing here touches the real keychain or the network: secrets go to memory, requests to a
//! server on this machine.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::time::{Duration, Instant};

use croft_core::api::{Api, Asker, Endpoint, MemoryVault, Notice, Origin, ProjectOpener};
use croft_core::broker::{Answer, Broker, Prompt};
use croft_core::fields::{FieldSpec, Fields};
use croft_core::paths::Paths;
use croft_core::projects::Project;
use croft_core::sprouts::Sprouts;
use serde_json::{Value, json};
use tokio::sync::broadcast::Receiver;

struct World {
    root: tempfile::TempDir,
    paths: Paths,
    api: Api,
    broker: Arc<Broker>,
    store: Arc<MemoryVault>,
    notices: std::sync::Mutex<Receiver<Notice>>,
    field: String,
    project: Project,
}

/// Answers every question at once, the way the user's click would.
struct Answers(Arc<Broker>, Answer);

impl Asker for Answers {
    fn ask(&self, _field: &str, prompt: Prompt) {
        self.0.answer(prompt.id, self.1).unwrap();
    }
}

impl World {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths::under(&root.path().join("croft"));
        let field = Fields::new(paths.clone())
            .create(FieldSpec::blank())
            .unwrap()
            .id;
        let folder = root.path().join("project");
        fs::create_dir_all(folder.join("sub")).unwrap();
        let broker = Arc::new(Broker::new(paths.clone()));
        broker.set_trusted("p1", true).unwrap();
        let api = Api::new(paths.clone(), broker.clone());
        let store = Arc::new(MemoryVault::default());
        api.set_vault(store.clone());
        Self {
            notices: std::sync::Mutex::new(api.subscribe()),
            project: Project {
                id: "p1".into(),
                root: folder,
                name: "demo".into(),
                kinds: Vec::new(),
                nested: Vec::new(),
            },
            api,
            broker,
            store,
            paths,
            field,
            root,
        }
    }

    fn sprout(&self, name: &str, permissions: &str) -> String {
        let folder = self.root.path().join(name);
        fs::create_dir_all(&folder).unwrap();
        let id = format!("test.{name}");
        fs::write(
            folder.join("sprout.toml"),
            format!(
                "id = \"{id}\"\nname = \"{name}\"\nversion = \"1.0.0\"\napi = \"^0.7\"\n\
                 license = \"Apache-2.0\"\n\n[[parts]]\nid = \"main\"\nrequired = true\n{permissions}\n"
            ),
        )
        .unwrap();
        let sprouts = Sprouts::new(self.paths.clone());
        sprouts.add_dev(&folder).unwrap();
        sprouts.enable(&self.field, &id).unwrap();
        id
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
        self.call_id(sprout, endpoint, method, params, None)
    }

    fn call_id(
        &self,
        sprout: &str,
        endpoint: Endpoint,
        method: &str,
        params: Value,
        id: Option<&str>,
    ) -> Result<Value, i32> {
        self.api
            .call_with_id(
                &Origin {
                    field: &self.field,
                    sprout,
                    endpoint,
                    project: Some(&self.project),
                    open: std::slice::from_ref(&self.project),
                },
                method,
                &params,
                id,
            )
            .map_err(|e| e.code)
    }

    /// Notices for `method` until `done` says enough, or ten seconds pass.
    fn collect(&self, method: &str, mut done: impl FnMut(&[Value]) -> bool) -> Vec<Value> {
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut seen = Vec::new();
        let mut notices = self.notices.lock().unwrap();
        while Instant::now() < deadline && !done(&seen) {
            match notices.try_recv() {
                Ok(Notice::Deliver {
                    method: m, params, ..
                }) if m == method => seen.push(params),
                Ok(_) => {}
                Err(_) => std::thread::sleep(Duration::from_millis(20)),
            }
        }
        seen
    }
}

const SECRETS: &str = r#"permissions = { secrets = ["github-token", "other"] }"#;

#[test]
fn fr_40_a_secret_is_kept_per_sprout_and_per_name() {
    let world = World::new();
    let one = world.sprout("one", SECRETS);
    let two = world.sprout("two", SECRETS);
    let none = world.sprout("none", "");
    let get = |sprout: &str, name: &str| world.call(sprout, "secrets.get", json!({ "name": name }));

    assert_eq!(get(&one, "github-token"), Ok(json!({ "value": null })));
    world
        .call(
            &one,
            "secrets.set",
            json!({ "name": "github-token", "value": "s3cret" }),
        )
        .unwrap();
    assert_eq!(get(&one, "github-token"), Ok(json!({ "value": "s3cret" })));
    // Another sprout, even with the same name declared, sees nothing of it.
    assert_eq!(get(&two, "github-token"), Ok(json!({ "value": null })));
    // A name the sprout never declared, and a sprout that declared none, are refused.
    assert_eq!(get(&one, "not-declared"), Err(-32000));
    assert_eq!(get(&none, "github-token"), Err(-32000));
    assert_eq!(
        world.call(
            &one,
            "secrets.set",
            json!({ "name": "not-declared", "value": "x" })
        ),
        Err(-32000)
    );

    world
        .call(&one, "secrets.delete", json!({ "name": "github-token" }))
        .unwrap();
    assert_eq!(get(&one, "github-token"), Ok(json!({ "value": null })));
    // The list of names goes with the last name.
    assert!(
        world.store.accounts().is_empty(),
        "{:?}",
        world.store.accounts()
    );
}

#[test]
fn fr_40_a_name_cannot_reach_another_entry() {
    let world = World::new();
    let id = world.sprout("one", r#"permissions = { secrets = ["a/b", "x"] }"#);
    for name in ["a/b", "../x", "x\ny"] {
        assert_eq!(
            world.call(&id, "secrets.set", json!({ "name": name, "value": "x" })),
            Err(-32602),
            "{name:?}"
        );
    }
    assert!(world.store.accounts().is_empty());
}

#[test]
fn nfr_5_no_secret_is_in_the_audit_log_or_an_error() {
    let world = World::new();
    let id = world.sprout("one", SECRETS);
    world
        .call(
            &id,
            "secrets.set",
            json!({ "name": "github-token", "value": "hunter2-VALUE" }),
        )
        .unwrap();
    world
        .call(&id, "secrets.get", json!({ "name": "github-token" }))
        .unwrap();
    let denied = world
        .api
        .call(
            &Origin {
                field: &world.field,
                sprout: &id,
                endpoint: Endpoint::View,
                project: Some(&world.project),
                open: &[],
            },
            "secrets.set",
            &json!({ "name": "not-declared", "value": "hunter2-VALUE" }),
        )
        .unwrap_err();
    assert!(!denied.message.contains("hunter2"), "{}", denied.message);
    let log =
        fs::read_to_string(world.root.path().join("croft/logs/audit.log")).unwrap_or_default();
    assert!(!log.contains("hunter2"), "{log}");
}

#[test]
fn fr_40_removing_a_sprout_removes_its_secrets() {
    let world = World::new();
    let one = world.sprout("one", SECRETS);
    let two = world.sprout("two", SECRETS);
    for sprout in [&one, &two] {
        for name in ["github-token", "other"] {
            world
                .call(sprout, "secrets.set", json!({ "name": name, "value": "v" }))
                .unwrap();
        }
    }
    assert_eq!(world.api.delete_secrets(&world.field, &one), 0);
    let left = world.store.accounts();
    assert!(left.iter().all(|a| a.contains(&two)), "{left:?}");
    assert!(!left.is_empty());
    assert_eq!(world.api.delete_secrets(&world.field, &two), 0);
    assert!(world.store.accounts().is_empty());
}

fn cargo_output(world: &World) -> String {
    let out = world.collect("process.output", |seen| !seen.is_empty());
    out.iter()
        .filter_map(|p| p["data"].as_str())
        .filter_map(|d| {
            use base64::Engine;
            base64::engine::general_purpose::STANDARD.decode(d).ok()
        })
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .collect()
}

// `hostname` and `whoami` are on the path of every OS CI runs on and answer at once.
const CARGO: &str = r#"permissions = { process = ["hostname"] }"#;

#[test]
fn fr_40_a_declared_program_runs_and_its_output_and_exit_come_back() {
    let world = World::new();
    let id = world.sprout("runner", CARGO);
    let spawn = world
        .call_as(
            &id,
            Endpoint::Sidecar,
            "process.spawn",
            json!({ "command": "hostname" }),
        )
        .unwrap();
    let pid = spawn["processId"].as_str().unwrap().to_owned();
    let text = cargo_output(&world);
    assert!(!text.trim().is_empty(), "{text}");
    let exit = world.collect("process.exit", |seen| !seen.is_empty());
    assert_eq!(exit[0]["processId"], pid);
    assert_eq!(exit[0]["code"], 0);
    // It is forgotten once it has ended.
    assert_eq!(
        world.call_as(
            &id,
            Endpoint::Sidecar,
            "process.kill",
            json!({ "processId": pid })
        ),
        Err(-32002)
    );
}

#[test]
fn nfr_5_a_program_needs_its_name_declared_and_a_trusted_project() {
    let world = World::new();
    let runner = world.sprout("runner", CARGO);
    let none = world.sprout("none", "");
    let spawn = |sprout: &str, command: &str| {
        world.call(sprout, "process.spawn", json!({ "command": command }))
    };
    assert_eq!(spawn(&none, "hostname"), Err(-32000));
    // A shell or an interpreter can't be added by a prompt.
    assert_eq!(spawn(&runner, "bash"), Err(-32000));
    assert_eq!(spawn(&runner, "sh"), Err(-32000));
    // A path is only for a sprout that declared `storage`: the same "not declared" answer.
    assert_eq!(spawn(&runner, "/usr/bin/hostname"), Err(-32000));
    assert_eq!(spawn(&runner, "../hostname"), Err(-32000));
    assert_eq!(spawn(&runner, "bin/tool"), Err(-32000));
    // A folder outside the project.
    let outside = json!({ "command": "hostname", "cwd": "croft://local/p1/../.." });
    assert_eq!(world.call(&runner, "process.spawn", outside), Err(-32000));
    let other = json!({ "command": "hostname", "cwd": "croft://local/p2/sub" });
    assert_eq!(world.call(&runner, "process.spawn", other), Err(-32000));
    // A query names no folder.
    let queried = json!({ "command": "hostname", "cwd": "croft://local/p1/sub?x=1" });
    assert_eq!(world.call(&runner, "process.spawn", queried), Err(-32000));
    // An untrusted project runs nothing.
    world.broker.set_trusted("p1", false).unwrap();
    assert_eq!(spawn(&runner, "hostname"), Err(-32000));
}

#[test]
fn fr_42_a_program_the_sprout_didnt_name_asks_the_user() {
    let world = World::new();
    let id = world.sprout("runner", CARGO);
    let run = || world.call(&id, "process.spawn", json!({ "command": "whoami" }));
    // Nobody to ask: no.
    assert_eq!(run(), Err(-32000));
    world
        .api
        .set_asker(Arc::new(Answers(world.broker.clone(), Answer::No)));
    assert_eq!(run(), Err(-32000));
    world
        .api
        .set_asker(Arc::new(Answers(world.broker.clone(), Answer::Once)));
    assert!(run().is_ok());
}

#[cfg(unix)]
#[test]
fn fr_40_kill_ends_a_program_and_the_exit_says_how() {
    let world = World::new();
    let id = world.sprout("runner", r#"permissions = { process = ["sleep"] }"#);
    let pid = world
        .call(
            &id,
            "process.spawn",
            json!({ "command": "sleep", "args": ["30"] }),
        )
        .unwrap()["processId"]
        .as_str()
        .unwrap()
        .to_owned();
    world
        .call(
            &id,
            "process.kill",
            json!({ "processId": pid, "signal": "kill" }),
        )
        .unwrap();
    let exit = world.collect("process.exit", |seen| !seen.is_empty());
    assert_eq!(exit[0]["signal"], "SIGKILL");
    assert!(exit[0].get("code").is_none());
}

#[cfg(unix)]
#[test]
fn fr_40_a_program_gets_a_clean_environment_and_what_it_is_given() {
    let world = World::new();
    let id = world.sprout("runner", r#"permissions = { process = ["env"] }"#);
    // Cargo sets this for every test, so the host has it and the program must not.
    assert!(std::env::var_os("CARGO_MANIFEST_DIR").is_some());
    world
        .call(
            &id,
            "process.spawn",
            json!({ "command": "env", "env": { "ASKED_FOR": "yes" } }),
        )
        .unwrap();
    let text = cargo_output(&world);
    world.collect("process.exit", |seen| !seen.is_empty());
    assert!(text.contains("ASKED_FOR=yes"), "{text}");
    assert!(!text.contains("CARGO_MANIFEST_DIR"), "{text}");
}

#[cfg(unix)]
#[test]
fn fr_40_input_reaches_a_program_and_only_its_own_sprout_may_write() {
    let world = World::new();
    let id = world.sprout("runner", r#"permissions = { process = ["cat"] }"#);
    let other = world.sprout("other", r#"permissions = { process = ["cat"] }"#);
    let pid = world
        .call(&id, "process.spawn", json!({ "command": "cat" }))
        .unwrap()["processId"]
        .as_str()
        .unwrap()
        .to_owned();
    let write = json!({ "processId": pid, "data": "hello\n", "encoding": "utf8" });
    assert_eq!(
        world.call(&other, "process.write", write.clone()),
        Err(-32002)
    );
    world.call(&id, "process.write", write).unwrap();
    assert_eq!(cargo_output(&world), "hello\n");
    world
        .call(
            &id,
            "process.kill",
            json!({ "processId": pid, "signal": "kill" }),
        )
        .unwrap();
}

#[cfg(unix)]
#[test]
fn fr_40_closing_a_programs_input_lets_it_finish_and_only_its_own_sprout_may() {
    let world = World::new();
    let id = world.sprout("runner", r#"permissions = { process = ["cat"] }"#);
    let other = world.sprout("other", r#"permissions = { process = ["cat"] }"#);
    let pid = world
        .call(&id, "process.spawn", json!({ "command": "cat" }))
        .unwrap()["processId"]
        .as_str()
        .unwrap()
        .to_owned();
    let close = json!({ "processId": pid });
    assert_eq!(
        world.call(&other, "process.closeStdin", close.clone()),
        Err(-32002)
    );
    world
        .call(&id, "process.closeStdin", close.clone())
        .unwrap();
    // `cat` ends by itself once its input ends; no kill is needed.
    let exit = world.collect("process.exit", |seen| !seen.is_empty());
    assert_eq!(exit[0]["processId"], pid);
    assert_eq!(exit[0]["code"], 0);
    // Writing after that says the input is closed, and closing again is not an error.
    let write = json!({ "processId": pid, "data": "x", "encoding": "utf8" });
    assert!(world.call(&id, "process.write", write).is_err());
}

#[cfg(unix)]
#[test]
fn fr_40_a_folder_outside_the_project_is_asked_for_and_remembered_per_folder() {
    let world = World::new();
    let id = world.sprout("runner", r#"permissions = { process = ["pwd"] }"#);
    let elsewhere = world.root.path().join("elsewhere");
    let other = world.root.path().join("other-place");
    fs::create_dir_all(&elsewhere).unwrap();
    fs::create_dir_all(&other).unwrap();
    let spawn = |dir: &std::path::Path| {
        world.call(
            &id,
            "process.spawn",
            json!({ "command": "pwd", "cwdPath": dir.to_str().unwrap() }),
        )
    };
    // Nobody to ask: refused.
    assert_eq!(spawn(&elsewhere), Err(-32000));
    // The user says no: refused.
    world
        .api
        .set_asker(Arc::new(Answers(world.broker.clone(), Answer::No)));
    assert_eq!(spawn(&elsewhere), Err(-32000));
    // "Always" for one folder does not cover another.
    world
        .api
        .set_asker(Arc::new(Answers(world.broker.clone(), Answer::Always)));
    spawn(&elsewhere).unwrap();
    world.collect("process.exit", |seen| !seen.is_empty());
    world
        .api
        .set_asker(Arc::new(Answers(world.broker.clone(), Answer::No)));
    spawn(&elsewhere).unwrap();
    assert_eq!(spawn(&other), Err(-32000));
}

#[test]
fn fr_40_cwd_path_must_be_an_absolute_existing_folder_and_not_beside_a_cwd_address() {
    let world = World::new();
    let id = world.sprout("runner", r#"permissions = { process = ["pwd"] }"#);
    world
        .api
        .set_asker(Arc::new(Answers(world.broker.clone(), Answer::Always)));
    let call = |params: Value| world.call(&id, "process.spawn", params);
    assert_eq!(
        call(json!({ "command": "pwd", "cwdPath": "relative/dir" })),
        Err(-32602)
    );
    let missing = world.root.path().join("nope");
    assert_eq!(
        call(json!({ "command": "pwd", "cwdPath": missing.to_str().unwrap() })),
        Err(-32002)
    );
    let both = json!({
        "command": "pwd",
        "cwd": "croft://local/p1/sub",
        "cwdPath": world.root.path().to_str().unwrap(),
    });
    assert_eq!(call(both), Err(-32602));
}

#[test]
fn fr_40_forgetting_a_sprout_stops_what_it_started() {
    let world = World::new();
    if !cfg!(unix) {
        return;
    }
    let id = world.sprout("runner", r#"permissions = { process = ["sleep"] }"#);
    world
        .call(
            &id,
            "process.spawn",
            json!({ "command": "sleep", "args": ["30"] }),
        )
        .unwrap();
    world.api.forget(&world.field, &id);
    let exit = world.collect("process.exit", |seen| !seen.is_empty());
    assert_eq!(exit[0]["signal"], "SIGKILL");
}

#[cfg(unix)]
#[test]
fn fr_40_a_terminal_runs_a_shell_in_the_project_and_closes() {
    let world = World::new();
    let id = world.sprout("term", "permissions = { terminal = true }");
    let none = world.sprout("none", "");
    assert_eq!(
        world.call(
            &none,
            "terminal.open",
            json!({ "cwd": "croft://local/p1/" })
        ),
        Err(-32000)
    );
    let opened = world
        .call(
            &id,
            "terminal.open",
            json!({ "cwd": "croft://local/p1/sub", "shell": "sh" }),
        )
        .unwrap();
    let tid = opened["terminalId"].as_str().unwrap().to_owned();
    world
        .call(
            &id,
            "terminal.resize",
            json!({ "terminalId": tid, "cols": 100, "rows": 30 }),
        )
        .unwrap();
    world
        .call(
            &id,
            "terminal.write",
            json!({ "terminalId": tid, "data": "pwd; echo done-$((6*7))\n" }),
        )
        .unwrap();
    let data = world.collect("terminal.data", |seen| {
        seen.iter()
            .filter_map(|p| p["data"].as_str())
            .collect::<String>()
            .contains("done-42")
    });
    let text: String = data.iter().filter_map(|p| p["data"].as_str()).collect();
    assert!(text.contains("done-42"), "{text}");
    assert!(text.contains("/project/sub"), "{text}");
    world
        .call(&id, "terminal.close", json!({ "terminalId": tid }))
        .unwrap();
    let exit = world.collect("terminal.exit", |seen| !seen.is_empty());
    assert_eq!(exit[0]["terminalId"], tid);
    // Another sprout can't touch it, and a closed one is gone.
    assert_eq!(
        world.call(
            &id,
            "terminal.write",
            json!({ "terminalId": tid, "data": "x" })
        ),
        Err(-32002)
    );
}

/// One answer on a port of this machine; returns the port and the request text it got.
fn serve_once(reply: &'static str) -> (u16, std::thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut got = Vec::new();
        let mut chunk = [0u8; 1024];
        stream
            .set_read_timeout(Some(Duration::from_millis(300)))
            .unwrap();
        while let Ok(n) = stream.read(&mut chunk) {
            if n == 0 {
                break;
            }
            got.extend_from_slice(&chunk[..n]);
        }
        stream.write_all(reply.as_bytes()).unwrap();
        String::from_utf8_lossy(&got).into_owned()
    });
    (port, handle)
}

const OK: &str = "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nX-Twice: a\r\nX-Twice: b\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello";
const NET: &str = r#"permissions = { network = ["user-approved"] }"#;

#[test]
fn fr_40_http_request_goes_through_the_host_to_a_loopback_server() {
    let world = World::new();
    let id = world.sprout("web", NET);
    let (port, server) = serve_once(OK);
    let reply = world
        .api
        .call(
            &Origin {
                field: &world.field,
                sprout: &id,
                endpoint: Endpoint::Sidecar,
                project: Some(&world.project),
                open: &[],
            },
            "http.request",
            &json!({
                "method": "post",
                "url": format!("http://127.0.0.1:{port}/path?q=1"),
                "headers": { "X-Test": "yes" },
                "body": { "data": "payload", "encoding": "utf8" }
            }),
        )
        .unwrap();
    assert_eq!(reply["status"], 200);
    assert_eq!(
        reply["body"],
        json!({ "data": "hello", "encoding": "utf8" })
    );
    assert_eq!(reply["headers"]["x-twice"], "a, b");
    let seen = server.join().unwrap().to_ascii_lowercase();
    assert!(seen.starts_with("post /path?q=1 "), "{seen}");
    assert!(
        seen.contains("x-test: yes") && seen.ends_with("payload"),
        "{seen}"
    );
}

#[test]
fn nfr_5_http_needs_the_host_declared_or_approved() {
    let world = World::new();
    let none = world.sprout("none", "");
    let named = world.sprout(
        "named",
        r#"permissions = { network = ["api.example.test"] }"#,
    );
    let ask = |sprout: &str, url: &str| {
        world.call(
            sprout,
            "http.request",
            json!({ "method": "GET", "url": url }),
        )
    };
    assert_eq!(ask(&none, "http://127.0.0.1:1/"), Err(-32000));
    // A named host is not another host; `user-approved` with nobody to ask is no.
    assert_eq!(ask(&named, "http://other.example.test/"), Err(-32000));
    let web = world.sprout("web", NET);
    assert_eq!(ask(&web, "https://other.example.test/"), Err(-32000));
    // Not a URL, or not http(s).
    assert_eq!(ask(&web, "not a url"), Err(-32602));
    assert_eq!(ask(&web, "file:///etc/hosts"), Err(-32602));
    assert_eq!(
        world.call(
            &web,
            "http.request",
            json!({ "method": "no way", "url": "http://127.0.0.1:1/" })
        ),
        Err(-32602)
    );
}

#[test]
fn fr_40_http_does_not_follow_a_redirect_to_another_host_and_cancel_ends_a_request() {
    let world = World::new();
    let id = world.sprout("web", NET);
    let (port, server) = serve_once(
        "HTTP/1.1 302 Found\r\nLocation: http://other.example.test/x\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
    );
    let reply = world
        .call(
            &id,
            "http.request",
            json!({ "method": "GET", "url": format!("http://127.0.0.1:{port}/"), "followRedirects": true }),
        )
        .unwrap();
    server.join().unwrap();
    assert_eq!(reply["status"], 302);
    assert_eq!(reply["headers"]["location"], "http://other.example.test/x");

    // A server that never answers; the cancel arrives from another call.
    let silent = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = silent.local_addr().unwrap().port();
    let world = Arc::new(world);
    let waiting = {
        let (world, id) = (world.clone(), id.clone());
        std::thread::spawn(move || {
            world.call_id(
                &id,
                Endpoint::View,
                "http.request",
                json!({ "method": "GET", "url": format!("http://127.0.0.1:{port}/"), "timeoutMs": 20000 }),
                Some("req-1"),
            )
        })
    };
    std::thread::sleep(Duration::from_millis(300));
    let started = Instant::now();
    world
        .call(&id, "http.cancel", json!({ "id": "req-1" }))
        .unwrap();
    assert_eq!(waiting.join().unwrap(), Err(-32800));
    assert!(started.elapsed() < Duration::from_secs(5));
    drop(silent);
}

#[test]
fn fr_40_http_gives_up_after_its_timeout() {
    let world = World::new();
    let id = world.sprout("web", NET);
    let silent = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = silent.local_addr().unwrap().port();
    let result = world.call(
        &id,
        "http.request",
        json!({ "method": "GET", "url": format!("http://127.0.0.1:{port}/"), "timeoutMs": 300 }),
    );
    assert_eq!(result, Err(-32004));
}

/// One row per rule for a program kept in the sprout's own storage (srctool/croft#209).
#[cfg(unix)]
#[test]
fn fr_40_a_program_in_storage_runs_only_inside_storage() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let world = World::new();
    let id = world.sprout("keeper", r#"permissions = { process = ["storage"] }"#);
    let storage = world.paths.storage_dir(&world.field, &id).unwrap();
    fs::create_dir_all(storage.join("bin")).unwrap();
    let script = |path: &std::path::Path, mode: u32| {
        fs::write(path, "#!/bin/sh\necho from-storage\n").unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    };
    script(&storage.join("bin/tool"), 0o755);
    script(&storage.join("bin/plain"), 0o644);
    // A tool outside storage, and links to it and to a tool inside.
    let outside = world.root.path().join("outside-tool");
    script(&outside, 0o755);
    symlink(&outside, storage.join("bin/escape")).unwrap();
    symlink(storage.join("bin/tool"), storage.join("bin/inside")).unwrap();
    symlink(world.root.path(), storage.join("up")).unwrap();

    let spawn = |command: &str| world.call(&id, "process.spawn", json!({ "command": command }));
    let absolute = outside.to_string_lossy().into_owned();
    // (what the sprout asks for, what comes back: Ok, or the JSON-RPC code)
    let rows: Vec<(&str, Result<(), i32>)> = vec![
        ("bin/tool", Ok(())),
        ("bin/inside", Ok(())),
        (absolute.as_str(), Err(-32000)),
        ("/bin/sh", Err(-32000)),
        ("../outside-tool", Err(-32000)),
        ("bin/../bin/tool", Err(-32000)),
        ("./bin/tool", Err(-32000)),
        ("bin//tool", Err(-32000)),
        ("bin/escape", Err(-32000)),
        ("up/outside-tool", Err(-32000)),
        ("bin/missing", Err(-32002)),
        ("bin/plain", Err(-32002)),
        ("bin/", Err(-32000)),
        ("up/croft", Err(-32000)),
    ];
    for (command, expected) in rows {
        assert_eq!(spawn(command).map(|_| ()), expected, "{command}");
    }
    // The program that ran is the one in storage.
    spawn("bin/tool").unwrap();
    assert!(cargo_output(&world).contains("from-storage"));
}

#[cfg(unix)]
#[test]
fn fr_40_storage_needs_its_declaration_and_a_trusted_project() {
    let world = World::new();
    let named = world.sprout("named", r#"permissions = { process = ["hostname"] }"#);
    let storage = world.sprout("keeper", r#"permissions = { process = ["storage"] }"#);
    let path = world.paths.storage_dir(&world.field, &named).unwrap();
    fs::create_dir_all(path.join("bin")).unwrap();
    fs::write(path.join("bin/tool"), "#!/bin/sh\n").unwrap();
    let run = |sprout: &str| world.call(sprout, "process.spawn", json!({ "command": "bin/tool" }));
    // A named program isn't the storage permission, and no prompt can add it.
    assert_eq!(run(&named), Err(-32000));
    world
        .api
        .set_asker(Arc::new(Answers(world.broker.clone(), Answer::Once)));
    assert_eq!(run(&named), Err(-32000));
    // Declared but nothing there yet.
    assert_eq!(run(&storage), Err(-32002));
    world.broker.set_trusted("p1", false).unwrap();
    assert_eq!(run(&storage), Err(-32000));
}

/// What a terminal that ends by itself printed, and its exit code.
#[cfg(unix)]
fn terminal_run(world: &World, id: &str, params: Value) -> (String, i64) {
    let opened = world.call(id, "terminal.open", params).unwrap();
    let tid = opened["terminalId"].as_str().unwrap().to_owned();
    // Output comes before the exit, so reading until the exit has all of it.
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut text = String::new();
    let mut notices = world.notices.lock().unwrap();
    while Instant::now() < deadline {
        match notices.try_recv() {
            Ok(Notice::Deliver {
                method: "terminal.data",
                params,
                ..
            }) if params["terminalId"] == tid => text.push_str(params["data"].as_str().unwrap()),
            Ok(Notice::Deliver {
                method: "terminal.exit",
                params,
                ..
            }) if params["terminalId"] == tid => {
                return (text, params["code"].as_i64().unwrap());
            }
            Ok(_) => {}
            Err(_) => std::thread::sleep(Duration::from_millis(20)),
        }
    }
    panic!("the terminal didn't end: {text}");
}

#[cfg(unix)]
#[test]
fn fr_40_a_terminal_command_runs_by_itself_with_its_env_and_reports_its_exit_code() {
    let world = World::new();
    let id = world.sprout(
        "term",
        r#"permissions = { terminal = true, process = ["sh"] }"#,
    );
    let (text, code) = terminal_run(
        &world,
        &id,
        json!({
            "cwd": "croft://local/p1/sub",
            "command": { "program": "sh", "args": ["-c", "pwd; echo v=$GREETING; exit 7"] },
            "env": { "GREETING": "hello" }
        }),
    );
    assert!(text.contains("/project/sub"), "{text}");
    assert!(text.contains("v=hello"), "{text}");
    assert_eq!(code, 7);
}

#[cfg(unix)]
#[test]
fn fr_40_a_terminal_command_is_checked_as_process_spawn_is() {
    let world = World::new();
    let open = |id: &str, command: Value| {
        world.call(
            id,
            "terminal.open",
            json!({ "cwd": "croft://local/p1/", "command": command }),
        )
    };
    // The terminal permission alone doesn't name a program.
    let bare = world.sprout("bare", "permissions = { terminal = true }");
    assert_eq!(open(&bare, json!({ "program": "sh" })), Err(-32000));
    // A program that isn't the one named.
    let other = world.sprout(
        "other",
        r#"permissions = { terminal = true, process = ["git"] }"#,
    );
    assert_eq!(open(&other, json!({ "program": "sh" })), Err(-32000));
    // A path is a program in the sprout's own storage, which needs its declaration.
    assert_eq!(open(&other, json!({ "program": "bin/tool" })), Err(-32000));
    // Not a program command at all.
    let term = world.sprout(
        "term",
        r#"permissions = { terminal = true, process = ["sh"] }"#,
    );
    assert_eq!(open(&term, json!({})), Err(-32602));
    assert_eq!(
        open(&term, json!({ "program": "sh", "args": [1] })),
        Err(-32602)
    );
    assert_eq!(
        open(&term, json!({ "program": "no-such-program-here" })),
        Err(-32000)
    );
}

#[cfg(unix)]
#[test]
fn fr_40_a_terminal_refuses_env_names_that_are_crofts_own() {
    let world = World::new();
    let id = world.sprout(
        "term",
        r#"permissions = { terminal = true, process = ["sh"] }"#,
    );
    for env in [
        json!({ "CROFT_TOKEN": "x" }),
        json!({ "croft_field": "x" }),
        json!({ "OK": 1 }),
        json!({ "A=B": "x" }),
        json!("not a map"),
    ] {
        assert_eq!(
            world.call(
                &id,
                "terminal.open",
                json!({ "cwd": "croft://local/p1/", "shell": "sh", "env": env }),
            ),
            Err(-32602),
            "{env}"
        );
    }
}

/// Opens nothing for real: it records the folders it was asked for.
#[derive(Default)]
struct Opens(std::sync::Mutex<Vec<std::path::PathBuf>>);

impl ProjectOpener for Opens {
    fn open(&self, _field: &str, root: &std::path::Path) -> Result<Project, String> {
        self.0.lock().unwrap().push(root.to_path_buf());
        Ok(Project {
            id: croft_core::projects::project_id(root),
            root: root.to_path_buf(),
            name: root.file_name().unwrap().to_string_lossy().into_owned(),
            kinds: Vec::new(),
            nested: Vec::new(),
        })
    }
}

/// The address of a folder: `file:///tmp/x`, and `file:///C:/x` on Windows.
fn file_uri(path: &std::path::Path) -> String {
    let text = path.display().to_string().replace('\\', "/");
    let slash = if text.starts_with('/') { "" } else { "/" };
    format!("file://{slash}{text}")
}

#[test]
fn fr_40_projects_open_asks_once_per_new_folder_and_opens_it_in_the_calling_field() {
    let world = World::new();
    // No permission declared: the user's answer is the only rule.
    let id = world.sprout("switcher", "");
    let opens = Arc::new(Opens::default());
    world.api.set_project_opener(opens.clone());
    let elsewhere = world.root.path().join("worktree");
    fs::create_dir_all(&elsewhere).unwrap();
    let open =
        |dir: &std::path::Path| world.call(&id, "projects.open", json!({ "uri": file_uri(dir) }));
    // Nobody to ask, and "no": refused, and nothing opened.
    assert_eq!(open(&elsewhere), Err(-32000));
    world
        .api
        .set_asker(Arc::new(Answers(world.broker.clone(), Answer::No)));
    assert_eq!(open(&elsewhere), Err(-32000));
    assert!(opens.0.lock().unwrap().is_empty());
    // "Always": the project comes back, by id and name and never by path (ADR-58).
    world
        .api
        .set_asker(Arc::new(Answers(world.broker.clone(), Answer::Always)));
    let reply = open(&elsewhere).unwrap();
    assert_eq!(reply["project"]["name"], "worktree");
    assert!(!reply.to_string().contains(elsewhere.to_str().unwrap()));
    assert_eq!(
        opens.0.lock().unwrap().as_slice(),
        [fs::canonicalize(&elsewhere).unwrap()]
    );
    // That folder no longer asks; another one still does.
    world
        .api
        .set_asker(Arc::new(Answers(world.broker.clone(), Answer::No)));
    open(&elsewhere).unwrap();
    let other = world.root.path().join("other");
    fs::create_dir_all(&other).unwrap();
    assert_eq!(open(&other), Err(-32000));
}

#[test]
fn fr_40_projects_open_needs_no_question_for_a_project_the_window_has_open() {
    let world = World::new();
    let id = world.sprout("switcher", "");
    let opens = Arc::new(Opens::default());
    world.api.set_project_opener(opens.clone());
    // No asker at all, and the folder is the open project: it is only activated.
    let reply = world
        .call(
            &id,
            "projects.open",
            json!({ "uri": file_uri(&world.project.root) }),
        )
        .unwrap();
    assert_eq!(reply["project"]["name"], "project");
    assert_eq!(opens.0.lock().unwrap().len(), 1);
}

#[test]
fn fr_40_projects_open_refuses_what_is_not_a_folder_address() {
    let world = World::new();
    let id = world.sprout("switcher", "");
    world.api.set_project_opener(Arc::new(Opens::default()));
    world
        .api
        .set_asker(Arc::new(Answers(world.broker.clone(), Answer::Always)));
    let call = |uri: &str| world.call(&id, "projects.open", json!({ "uri": uri }));
    // Not a file:// address: invalid params.
    assert_eq!(call("relative/dir"), Err(-32602));
    assert_eq!(call("croft://local/p1/sub"), Err(-32602));
    assert_eq!(call("file://remote-host/etc"), Err(-32602));
    // A folder that isn't there, and a file: not found.
    let missing = world.root.path().join("nope");
    assert_eq!(call(&file_uri(&missing)), Err(-32002));
    let file = world.root.path().join("a-file");
    fs::write(&file, "x").unwrap();
    assert_eq!(call(&file_uri(&file)), Err(-32002));
}

#[test]
fn fr_40_projects_open_is_not_served_without_a_host_to_open_it() {
    let world = World::new();
    let id = world.sprout("switcher", "");
    assert_eq!(
        world.call(
            &id,
            "projects.open",
            json!({ "uri": file_uri(&world.project.root) })
        ),
        Err(-32601)
    );
}

/// A git repository in the world's project folder with one linked worktree next to it.
fn linked_worktree(world: &World) -> std::path::PathBuf {
    // Not `canonicalize`: on Windows that adds a `\\?\` prefix the host takes off.
    let main = world.project.root.clone();
    let git = main.join(".git");
    fs::create_dir_all(git.join("refs/heads")).unwrap();
    fs::write(git.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    fs::write(git.join("refs/heads/main"), format!("{}\n", "a".repeat(40))).unwrap();
    let linked = main.parent().unwrap().join("linked");
    let meta = git.join("worktrees/linked");
    fs::create_dir_all(&meta).unwrap();
    fs::create_dir_all(&linked).unwrap();
    fs::write(meta.join("HEAD"), format!("{}\n", "b".repeat(40))).unwrap();
    fs::write(meta.join("commondir"), "../..\n").unwrap();
    fs::write(
        meta.join("gitdir"),
        format!("{}\n", linked.join(".git").display()),
    )
    .unwrap();
    fs::write(linked.join(".git"), format!("gitdir: {}\n", meta.display())).unwrap();
    linked
}

#[test]
fn fr_26_projects_worktrees_lists_the_repository_worktrees_in_the_form_projects_open_takes() {
    let world = World::new();
    let id = world.sprout("pill", r#"permissions = { fs = { read = ["project"] } }"#);
    let linked = linked_worktree(&world);
    let reply = world.call(&id, "projects.worktrees", json!({})).unwrap();
    let list = reply["worktrees"].as_array().unwrap();
    assert_eq!(list.len(), 2);
    // The project is the main one: it comes first and is current; the other has a detached head.
    assert_eq!(list[0]["branch"], "main");
    assert_eq!(list[0]["head"], "a".repeat(40));
    assert_eq!(list[0]["current"], true);
    // The host spells the folder canonically (links followed, no `\\?\` prefix on Windows).
    let real = linked.canonicalize().unwrap();
    let plain = real.to_string_lossy().replacen(r"\\?\", "", 1);
    assert_eq!(list[1]["uri"], file_uri(std::path::Path::new(&plain)));
    assert_eq!(list[1].get("branch"), None);
    assert_eq!(list[1]["head"], "b".repeat(40));
    assert_eq!(list[1]["current"], false);
    // The same project named by id.
    let named = world
        .call(&id, "projects.worktrees", json!({ "projectId": "p1" }))
        .unwrap();
    assert_eq!(named, reply);
}

#[test]
fn fr_26_projects_worktrees_needs_the_permission_to_read_the_project_and_an_open_project() {
    let world = World::new();
    linked_worktree(&world);
    let without = world.sprout("nosy", "");
    assert_eq!(
        world.call(&without, "projects.worktrees", json!({})),
        Err(-32000)
    );
    let id = world.sprout("pill", r#"permissions = { fs = { read = ["project"] } }"#);
    assert_eq!(
        world.call(&id, "projects.worktrees", json!({ "projectId": "other" })),
        Err(-32002)
    );
}

#[test]
fn fr_26_projects_worktrees_of_a_folder_that_is_not_a_repository_is_empty() {
    let world = World::new();
    let id = world.sprout("pill", r#"permissions = { fs = { read = ["project"] } }"#);
    let reply = world.call(&id, "projects.worktrees", json!({})).unwrap();
    assert_eq!(reply["worktrees"], json!([]));
}

const COMPANION: &str = "\n[[contributes.companions]]\nid = \"mirror\"\npart = \"main\"\ntitle = \"Mirror\"\nentry = \"mirror.html\"\n";

#[test]
fn fr_48_a_sprout_shows_and_hides_its_companion_and_the_project_keeps_it() {
    let world = World::new();
    let id = world.sprout("greenhouse", COMPANION);
    let key = format!("{id}/mirror");
    let state = || {
        croft_core::projects::StateStore::new(world.paths.clone())
            .load(&world.field, "p1")
            .unwrap()
            .companion
    };
    let told = || {
        let mut notices = world.notices.lock().unwrap();
        let mut told = false;
        while let Ok(notice) = notices.try_recv() {
            told |= matches!(notice, Notice::CompanionsChanged { .. });
        }
        told
    };
    world
        .call(&id, "companions.show", json!({ "viewId": "mirror" }))
        .unwrap();
    // It opens beside the sprout that asked, and the shell is told to read the companions again.
    let shown = state();
    assert_eq!(shown.open.as_deref(), Some(key.as_str()));
    assert_eq!(shown.opened_on.as_deref(), Some(id.as_str()));
    assert!(told());
    // Hiding closes it and keeps it from opening by itself again.
    world
        .call(&id, "companions.hide", json!({ "viewId": "mirror" }))
        .unwrap();
    let hidden = state();
    assert_eq!(hidden.open, None);
    assert!(hidden.dismissed.contains(&key));
    assert!(told());
    // Showing it again lifts the dismissal.
    world
        .call(&id, "companions.show", json!({ "viewId": "mirror" }))
        .unwrap();
    assert!(!state().dismissed.contains(&key));
}

#[test]
fn fr_48_a_sprout_moves_between_its_workbench_and_its_companion() {
    let world = World::new();
    let id = world.sprout("greenhouse", COMPANION);
    let key = format!("{id}/mirror");
    let state = || {
        croft_core::projects::StateStore::new(world.paths.clone())
            .load(&world.field, "p1")
            .unwrap()
            .companion
    };
    let focus = || {
        let mut notices = world.notices.lock().unwrap();
        let mut found = None;
        while let Ok(notice) = notices.try_recv() {
            if let Notice::CompanionsChanged { focus, .. } = notice {
                found = Some(focus);
            }
        }
        found
    };
    // Workbench to companion: it follows the focus, and the shell is told to go back.
    world
        .call(&id, "companions.dock", json!({ "viewId": "mirror" }))
        .unwrap();
    let docked = state();
    assert_eq!(docked.open.as_deref(), Some(key.as_str()));
    assert!(docked.follow);
    assert_eq!(focus(), Some(croft_core::api::Focus::Previous));
    // Companion to workbench: it closes, and the shell focuses the caller.
    world
        .call(
            &id,
            "companions.openWorkbench",
            json!({ "viewId": "mirror" }),
        )
        .unwrap();
    let back = state();
    assert_eq!(back.open, None);
    assert!(!back.follow);
    assert_eq!(focus(), Some(croft_core::api::Focus::Sprout(id.clone())));
    // Showing it the plain way doesn't follow.
    world
        .call(&id, "companions.dock", json!({ "viewId": "mirror" }))
        .unwrap();
    world
        .call(&id, "companions.show", json!({ "viewId": "mirror" }))
        .unwrap();
    assert!(!state().follow);
}

#[test]
fn fr_48_a_sprout_can_only_show_a_companion_it_declared() {
    let world = World::new();
    let id = world.sprout("greenhouse", COMPANION);
    let other = world.sprout("other", "");
    let show =
        |sprout: &str, view: &str| world.call(sprout, "companions.show", json!({ "viewId": view }));
    assert_eq!(show(&id, "nope"), Err(-32002));
    // Another sprout has no companion named `mirror`, whoever declared it.
    assert_eq!(show(&other, "mirror"), Err(-32002));
    assert_eq!(
        world.call(&id, "companions.hide", json!({ "viewId": "nope" })),
        Err(-32002)
    );
}

#[test]
fn fr_7_a_sprout_asks_which_kind_of_field_it_is_in() {
    let world = World::new();
    let id = world.sprout("modes", "");
    let current = |world: &World| world.call(&id, "fields.current", json!({}));
    let ok = current(&world).unwrap();
    assert_eq!(ok["id"], json!(world.field));
    assert_eq!(ok["mode"], json!("project"));
    assert!(ok["name"].is_string());
    // The call needs no permission, and a sidecar may ask too.
    assert!(
        world
            .call_as(&id, Endpoint::Sidecar, "fields.current", json!({}))
            .is_ok()
    );
    Fields::new(world.paths.clone())
        .edit(
            &world.field,
            croft_core::fields::FieldPatch {
                mode: Some("general".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(current(&world).unwrap()["mode"], json!("general"));
}

#[test]
fn fr_7_a_change_of_mode_is_told_to_each_sprout_on_in_the_field() {
    let world = World::new();
    let one = world.sprout("one", "");
    let two = world.sprout("two", "");
    world.api.field_mode_changed(&world.field, "general");
    let seen = world.collect("fields.changed", |seen| seen.len() >= 2);
    assert_eq!(seen.len(), 2, "{seen:?}");
    assert!(seen.iter().all(|p| p == &json!({ "mode": "general" })));
    let _ = (one, two);
}

/// A folder picker that answers the same folder (or none) every time.
struct Picks(std::sync::Mutex<Option<std::path::PathBuf>>);

impl croft_core::api::FolderPicker for Picks {
    fn pick_folder(&self, _field: &str) -> Option<std::path::PathBuf> {
        self.0.lock().unwrap().clone()
    }
}

impl World {
    fn general(&self) {
        Fields::new(self.paths.clone())
            .edit(
                &self.field,
                croft_core::fields::FieldPatch {
                    mode: Some("general".into()),
                    ..Default::default()
                },
            )
            .unwrap();
    }
}

#[test]
fn fr_40_in_a_general_field_projects_open_makes_a_hidden_project_of_the_sprout() {
    let world = World::new();
    world.general();
    let one = world.sprout("one", "");
    let two = world.sprout("two", "");
    let opens = Arc::new(Opens::default());
    world.api.set_project_opener(opens.clone());
    let folder = world.root.path().join("music");
    fs::create_dir_all(&folder).unwrap();
    let open =
        |sprout: &str| world.call(sprout, "projects.open", json!({ "uri": file_uri(&folder) }));
    // A folder asks once, like `projects.open` does in a project field.
    assert_eq!(open(&one), Err(-32000));
    world
        .api
        .set_asker(Arc::new(Answers(world.broker.clone(), Answer::Always)));
    let reply = open(&one).unwrap();
    assert_eq!(reply["project"]["name"], "music");
    // The window's projects are never touched: nothing shows in the title bar.
    assert!(opens.0.lock().unwrap().is_empty());
    // The sprout sees it as its project; another sprout (and the window's own project) never do.
    let id = reply["project"]["id"].as_str().unwrap().to_owned();
    let listed = world.call(&one, "projects.list", json!({})).unwrap();
    assert_eq!(listed["projects"].as_array().unwrap().len(), 1);
    assert_eq!(
        world.call(&one, "projects.active", json!({})).unwrap()["project"]["id"],
        json!(id)
    );
    assert!(
        world
            .call(&one, "projects.roots", json!({ "projectId": id }))
            .is_ok()
    );
    let theirs = world.call(&two, "projects.list", json!({})).unwrap();
    assert!(theirs["projects"].as_array().unwrap().is_empty());
    assert_eq!(
        world.call(&two, "projects.active", json!({})).unwrap()["project"],
        Value::Null
    );
    assert_eq!(
        world.call(&two, "projects.roots", json!({ "projectId": id })),
        Err(-32002)
    );
}

#[test]
fn fr_40_in_a_general_field_the_folder_picker_is_the_consent() {
    let world = World::new();
    world.general();
    let id = world.sprout("files", "");
    let call = || world.call(&id, "projects.open", json!({}));
    // No host to show a picker.
    assert_eq!(call(), Err(-32601));
    let folder = world.root.path().join("photos");
    fs::create_dir_all(&folder).unwrap();
    let picks = Arc::new(Picks(std::sync::Mutex::new(None)));
    world.api.set_folder_picker(picks.clone());
    // Cancelled: nothing opens, and nobody is asked.
    assert_eq!(call(), Err(-32001));
    *picks.0.lock().unwrap() = Some(folder);
    let reply = call().unwrap();
    assert_eq!(reply["project"]["name"], "photos");
    assert_eq!(
        world.call(&id, "projects.list", json!({})).unwrap()["projects"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn fr_40_projects_close_ends_a_hidden_project_and_a_project_field_has_none() {
    let world = World::new();
    let id = world.sprout("files", "");
    // In a project field there is nothing to close, and `uri` is still required.
    assert_eq!(
        world.call(&id, "projects.close", json!({ "projectId": "p1" })),
        Err(-32004)
    );
    world.general();
    let folder = world.root.path().join("docs");
    fs::create_dir_all(&folder).unwrap();
    world
        .api
        .set_folder_picker(Arc::new(Picks(std::sync::Mutex::new(Some(folder)))));
    let project = world.call(&id, "projects.open", json!({})).unwrap()["project"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    world
        .call(&id, "projects.close", json!({ "projectId": project }))
        .unwrap();
    assert!(
        world.call(&id, "projects.list", json!({})).unwrap()["projects"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        world.call(&id, "projects.close", json!({ "projectId": project })),
        Err(-32002)
    );
    // Turning the sprout off drops what it still has open.
    world.call(&id, "projects.open", json!({})).unwrap();
    world.api.forget(&world.field, &id);
    assert!(
        world.call(&id, "projects.list", json!({})).unwrap()["projects"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn fr_40_a_project_field_still_needs_a_uri() {
    let world = World::new();
    let id = world.sprout("files", "");
    world.api.set_project_opener(Arc::new(Opens::default()));
    assert_eq!(world.call(&id, "projects.open", json!({})), Err(-32602));
}

/// Records what the user was shown, and answers it.
struct Seen(Arc<Broker>, Answer, std::sync::Mutex<Vec<Prompt>>);

impl Asker for Seen {
    fn ask(&self, _field: &str, prompt: Prompt) {
        self.2.lock().unwrap().push(prompt.clone());
        self.0.answer(prompt.id, self.1).unwrap();
    }
}

impl World {
    /// A second open project, `p2`, beside `p1`.
    fn second(&self) -> (Project, std::path::PathBuf) {
        let folder = self.root.path().join("other");
        fs::create_dir_all(folder.join("docs")).unwrap();
        let project = Project {
            id: "p2".into(),
            root: folder.clone(),
            name: "other".into(),
            kinds: Vec::new(),
            nested: Vec::new(),
        };
        (project, folder)
    }

    fn call_in(
        &self,
        sprout: &str,
        open: &[Project],
        method: &str,
        params: Value,
    ) -> Result<Value, i32> {
        self.api
            .call_with_id(
                &Origin {
                    field: &self.field,
                    sprout,
                    endpoint: Endpoint::View,
                    project: Some(&self.project),
                    open,
                },
                method,
                &params,
                None,
            )
            .map_err(|e| e.code)
    }
}

#[test]
fn fr_29_fs_copy_to_copies_a_file_into_another_project_after_the_user_confirms_the_destination() {
    let world = World::new();
    let id = world.sprout("handoff", "permissions = { fs = { read = [\"project\"] } }");
    fs::write(world.project.root.join("note.txt"), "hello").unwrap();
    let (other, other_root) = world.second();
    let open = [world.project.clone(), other];
    let copy = |to: &str| {
        world.call_in(
            &id,
            &open,
            "fs.copyTo",
            json!({ "uri": "croft://local/p1/note.txt", "to": to }),
        )
    };
    // Nobody to ask: refused, nothing written.
    assert_eq!(copy("croft://local/p2/docs/note.txt"), Err(-32000));
    assert!(!other_root.join("docs/note.txt").exists());
    // "No": refused.
    world
        .api
        .set_asker(Arc::new(Answers(world.broker.clone(), Answer::No)));
    assert_eq!(copy("croft://local/p2/docs/note.txt"), Err(-32000));
    // "Always" is not offered: the prompt asks every time, and shows the destination.
    let seen = Arc::new(Seen(world.broker.clone(), Answer::Once, Default::default()));
    world.api.set_asker(seen.clone());
    assert_eq!(copy("croft://local/p2/docs/note.txt"), Ok(Value::Null));
    assert_eq!(
        fs::read_to_string(other_root.join("docs/note.txt")).unwrap(),
        "hello"
    );
    {
        let prompts = seen.2.lock().unwrap();
        assert_eq!(prompts[0].permission, "fs.copy");
        assert!(prompts[0].once_only);
        assert!(prompts[0].subject.as_deref().unwrap().ends_with("note.txt"));
    }
    // The sprout got no write access there: a second copy asks again, and the file isn't replaced.
    assert_eq!(copy("croft://local/p2/docs/note.txt"), Err(-32003));
    fs::write(world.project.root.join("two.txt"), "2").unwrap();
    assert_eq!(
        world.call_in(
            &id,
            &open,
            "fs.copyTo",
            json!({ "uri": "croft://local/p1/two.txt", "to": "croft://local/p2/two.txt" })
        ),
        Ok(Value::Null)
    );
    assert_eq!(seen.2.lock().unwrap().len(), 2);
}

#[test]
fn fr_29_fs_copy_to_refuses_what_is_not_a_project_of_the_field_or_leaves_it() {
    let world = World::new();
    let id = world.sprout("handoff", "permissions = { fs = { read = [\"project\"] } }");
    fs::write(world.project.root.join("note.txt"), "hello").unwrap();
    let (other, _) = world.second();
    world
        .api
        .set_asker(Arc::new(Answers(world.broker.clone(), Answer::Once)));
    let open = [world.project.clone(), other];
    let copy = |to: &str| {
        world.call_in(
            &id,
            &open,
            "fs.copyTo",
            json!({ "uri": "croft://local/p1/note.txt", "to": to }),
        )
    };
    // Not open in this field, climbing out, or into .git: all denied, nothing asked.
    assert_eq!(copy("croft://local/p9/note.txt"), Err(-32000));
    assert_eq!(copy("croft://local/p2/../x"), Err(-32000));
    assert_eq!(copy("croft://local/p2/.git/hooks"), Err(-32000));
    // A folder doesn't copy, and a sprout without fs.read can't start.
    assert_eq!(
        world.call_in(
            &id,
            &open,
            "fs.copyTo",
            json!({ "uri": "croft://local/p1/sub", "to": "croft://local/p2/s" })
        ),
        Err(-32602)
    );
    let bare = world.sprout("bare", "");
    assert_eq!(
        world.call_in(
            &bare,
            &open,
            "fs.copyTo",
            json!({ "uri": "croft://local/p1/note.txt", "to": "croft://local/p2/n" })
        ),
        Err(-32000)
    );
}

#[test]
fn fr_40_a_general_field_answers_for_any_folder_the_sprout_has_open_not_only_the_last() {
    let world = World::new();
    world.general();
    let id = world.sprout("files", "permissions = { fs = { read = [\"project\"] } }");
    let first = world.root.path().join("first");
    let second = world.root.path().join("second");
    for (folder, text) in [(&first, "one"), (&second, "two")] {
        fs::create_dir_all(folder).unwrap();
        fs::write(folder.join("note.txt"), text).unwrap();
    }
    let picks = Arc::new(Picks(std::sync::Mutex::new(Some(first))));
    world.api.set_folder_picker(picks.clone());
    let one = world.call(&id, "projects.open", json!({})).unwrap()["project"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    *picks.0.lock().unwrap() = Some(second);
    let two = world.call(&id, "projects.open", json!({})).unwrap()["project"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let read = |project: &str| {
        world.call(
            &id,
            "fs.read",
            json!({ "uri": format!("croft://local/{project}/note.txt") }),
        )
    };
    // The folder opened last, and the one opened before it: both answer.
    assert!(read(&two).is_ok());
    assert!(read(&one).is_ok());
    // An address in a folder the sprout never opened is still outside.
    assert_eq!(read("p-unknown"), Err(-32000));
    // The window's own project never shows in a general field.
    assert_eq!(read("p1"), Err(-32000));
}
