// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The agent host API of headless Croft (H2, srctool/croft#221): tools on the agent socket that
//! list sprouts, call and stop a sidecar, read its log and read the events sprouts published.
//! They run under the sprouts' own permissions (an `act` tool still needs the user's yes) and
//! nothing here is a new right. Temp directories and the test sidecar; no network.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use croft_core::api::{Endpoint, Origin};
use croft_core::fields::{FieldSpec, Fields};
use croft_core::headless::{AgentHost, Headless};
use croft_core::mcp::{AgentState, Agents, Server, Session};
use croft_core::paths::Paths;
use croft_core::sprouts::Sprouts;
use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_croft-test-sidecar");

struct World {
    _root: tempfile::TempDir,
    paths: Paths,
    field: String,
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
        }
    }

    fn headless(&self) -> std::sync::Arc<Headless> {
        Headless::new(self.paths.clone(), &self.field, Duration::from_millis(100))
    }

    /// An agent the user allowed, with its `act` tools allowed or not.
    fn agent(&self, headless: &Arc<Headless>, act: bool) -> (Arc<Server<AgentHost>>, Session) {
        let agents = Agents::new(self.paths.clone());
        agents
            .set_state(&self.field, "tester", AgentState::Allowed)
            .unwrap();
        agents.set_act(&self.field, "tester", act).unwrap();
        let server = Server::new(self.paths.clone(), headless.agents());
        let session = server.open(Some("tester"), Some(&self.field)).unwrap();
        (server, session)
    }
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

/// Calls an MCP method on a blocking thread, as the socket's router does.
async fn rpc(
    server: &Arc<Server<AgentHost>>,
    mut session: Session,
    method: &str,
    params: Value,
) -> (Session, Value) {
    let server = Arc::clone(server);
    let message = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
    tokio::task::spawn_blocking(move || {
        let reply = server.handle(&mut session, &message).unwrap().unwrap();
        (session, reply)
    })
    .await
    .unwrap()
}

/// The text of a tool's answer and whether it was an error.
fn answer(reply: &Value) -> (Value, bool) {
    let text = reply["result"]["content"][0]["text"].as_str().unwrap_or("");
    (
        serde_json::from_str(text).unwrap_or_else(|_| json!(text)),
        reply["result"]["isError"].as_bool().unwrap_or(true),
    )
}

async fn tool(
    server: &Arc<Server<AgentHost>>,
    session: Session,
    name: &str,
    arguments: Value,
) -> (Session, Value, bool) {
    let (session, reply) = rpc(
        server,
        session,
        "tools/call",
        json!({ "name": name, "arguments": arguments }),
    )
    .await;
    let (value, is_error) = answer(&reply);
    (session, value, is_error)
}

#[tokio::test(flavor = "multi_thread")]
async fn fr_45_an_agent_sees_the_headless_tools_beside_the_sprouts_own() {
    let world = World::new();
    let headless = world.headless();
    let (server, session) = world.agent(&headless, false);
    let (_, reply) = rpc(&server, session, "tools/list", json!({})).await;
    let names: Vec<&str> = reply["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    for wanted in [
        "croft_sprouts_list",
        "croft_sidecar_call",
        "croft_sidecar_stop",
        "croft_sidecar_log",
        "croft_events_read",
    ] {
        assert!(names.contains(&wanted), "{wanted} is offered: {names:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn fr_26_an_agent_lists_calls_reads_the_log_of_and_stops_a_sidecar() {
    let world = World::new();
    let headless = world.headless();
    let (server, session) = world.agent(&headless, true);

    let (session, listed, bad) = tool(&server, session, "croft_sprouts_list", json!({})).await;
    assert!(!bad);
    assert_eq!(listed["field"], world.field);
    assert_eq!(listed["sprouts"][0]["id"], "test.sample");
    assert_eq!(listed["sprouts"][0]["sidecar"], "sleeping");

    let (session, echoed, bad) = tool(
        &server,
        session,
        "croft_sidecar_call",
        json!({ "sprout": "test.sample", "method": "echo", "params": { "a": 1 } }),
    )
    .await;
    assert!(!bad);
    assert_eq!(echoed, json!({ "a": 1 }));

    let (session, listed, _) = tool(&server, session, "croft_sprouts_list", json!({})).await;
    assert_eq!(listed["sprouts"][0]["sidecar"], "running");

    let (session, failed, bad) = tool(
        &server,
        session,
        "croft_sidecar_call",
        json!({ "sprout": "test.sample", "method": "nope" }),
    )
    .await;
    assert!(bad, "a method the sidecar lacks is an error: {failed}");

    let (session, log, bad) = tool(
        &server,
        session,
        "croft_sidecar_log",
        json!({ "sprout": "test.sample", "lines": 5 }),
    )
    .await;
    assert!(!bad);
    assert!(log.as_str().unwrap().contains("started"), "{log}");

    let (session, _, bad) = tool(
        &server,
        session,
        "croft_sidecar_stop",
        json!({ "sprout": "test.sample" }),
    )
    .await;
    assert!(!bad);
    let (_, listed, _) = tool(&server, session, "croft_sprouts_list", json!({})).await;
    assert_eq!(listed["sprouts"][0]["sidecar"], "sleeping");
    headless.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn fr_45_an_act_tool_is_refused_unless_the_user_allowed_the_agents_acts() {
    let world = World::new();
    let headless = world.headless();
    let (server, session) = world.agent(&headless, false);
    let (session, _, bad) = tool(&server, session, "croft_sprouts_list", json!({})).await;
    assert!(!bad, "a read tool needs no act right");
    let (_, reply) = rpc(
        &server,
        session,
        "tools/call",
        json!({ "name": "croft_sidecar_stop", "arguments": { "sprout": "test.sample" } }),
    )
    .await;
    assert_eq!(reply["error"]["code"], -32001, "{reply}");
}

#[tokio::test(flavor = "multi_thread")]
async fn fr_40_an_agent_reads_the_events_sprouts_published_in_order() {
    let world = World::new();
    let headless = world.headless();
    let (server, session) = world.agent(&headless, false);
    // The sprout's own sidecar listens to its topic and publishes one, as the API says.
    let api = headless.api();
    let origin = Origin {
        field: &world.field,
        sprout: "test.sample",
        endpoint: Endpoint::Sidecar,
        project: None,
        open: &[],
    };
    api.call(
        &origin,
        "events.subscribe",
        &json!({ "topic": "test.sample.ping" }),
    )
    .unwrap();
    // Listening starts on the runtime; give it a moment, as a sidecar would take to start.
    tokio::time::sleep(Duration::from_millis(100)).await;
    for n in [1, 2] {
        api.call(
            &origin,
            "events.publish",
            &json!({ "topic": "test.sample.ping", "payload": { "n": n } }),
        )
        .unwrap();
    }
    tokio::time::sleep(Duration::from_millis(200)).await;
    let (session, first, bad) = tool(&server, session, "croft_events_read", json!({})).await;
    assert!(!bad);
    let events = first["events"].as_array().unwrap();
    assert_eq!(events.len(), 2, "{first}");
    assert_eq!(events[0]["topic"], "test.sample.ping");
    assert_eq!(events[0]["payload"], json!({ "n": 1 }));
    assert_eq!(events[1]["payload"], json!({ "n": 2 }));
    let next = first["next"].clone();
    let (_, again, _) = tool(
        &server,
        session,
        "croft_events_read",
        json!({ "since": next }),
    )
    .await;
    assert_eq!(again["events"], json!([]), "nothing newer than `next`");
}
