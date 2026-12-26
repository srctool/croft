// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The MCP server (L2-7, FR-45, ADR-28): which tools an agent sees, who is allowed, how `act` tools
//! ask, and the whole thing over a socket in a temp directory. The sprout side is a test double.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::sync::{Arc, Mutex};

use croft_core::api::MemoryVault;
use croft_core::fields::{FieldSpec, Fields};
use croft_core::mcp::{
    Activity, AgentState, Agents, Caller, Chat, Failure, Host, Server, Tool, token,
};
use croft_core::paths::Paths;
use croft_core::sprouts::Sprouts;
use serde_json::{Value, json};

#[derive(Default)]
struct Seen {
    calls: Vec<(String, String, Value)>,
    callers: Vec<Caller>,
    asked: Vec<String>,
}

struct FakeHost {
    field: String,
    seen: Arc<Mutex<Seen>>,
    approve: bool,
}

impl Host for FakeHost {
    fn field(&self) -> Option<String> {
        Some(self.field.clone())
    }

    fn call(
        &self,
        _field: &str,
        tool: &Tool,
        input: &Value,
        caller: &Caller,
    ) -> Result<Value, Failure> {
        self.seen.lock().unwrap().callers.push(caller.clone());
        self.seen.lock().unwrap().calls.push((
            tool.sprout.clone(),
            tool.name.clone(),
            input.clone(),
        ));
        if tool.name == "broken" {
            return Err(Failure {
                code: -32000,
                message: "it broke".into(),
            });
        }
        Ok(json!({ "ok": true }))
    }

    fn approve(&self, _field: &str, _agent: &str, tool: &Tool) -> bool {
        self.seen.lock().unwrap().asked.push(tool.exposed.clone());
        self.approve
    }
}

struct World {
    root: tempfile::TempDir,
    paths: Paths,
    field: String,
    seen: Arc<Mutex<Seen>>,
}

impl World {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths::under(&root.path().join("croft"));
        let field = Fields::new(paths.clone())
            .create(FieldSpec::blank())
            .unwrap()
            .id;
        Self {
            root,
            paths,
            field,
            seen: Arc::default(),
        }
    }

    fn sprout(&self, name: &str, tools: &str) -> String {
        let folder = self.root.path().join(name);
        fs::create_dir_all(&folder).unwrap();
        let id = format!("test.{name}");
        fs::write(
            folder.join("sprout.toml"),
            format!(
                "id = \"{id}\"\nname = \"{name}\"\nversion = \"1.0.0\"\napi = \"^0.7\"\n\
                 license = \"Apache-2.0\"\n\n[[parts]]\nid = \"main\"\nrequired = true\n{tools}\n"
            ),
        )
        .unwrap();
        let sprouts = Sprouts::new(self.paths.clone());
        sprouts.add_dev(&folder).unwrap();
        sprouts.enable(&self.field, &id).unwrap();
        id
    }

    fn devices(&self) -> String {
        self.sprout(
            "devices",
            "\n[[contributes.mcpTools]]\nname = \"screenshot\"\npart = \"main\"\ntitle = \"Take a screenshot\"\nkind = \"read\"\n\
             \n[[contributes.mcpTools]]\nname = \"tap\"\npart = \"main\"\ntitle = \"Tap the screen\"\nkind = \"act\"\n\
             \n[[contributes.mcpTools]]\nname = \"broken\"\npart = \"main\"\ntitle = \"Fails\"\nkind = \"read\"\n",
        )
    }

    fn server(&self, approve: bool) -> Arc<Server<FakeHost>> {
        Server::new(
            self.paths.clone(),
            FakeHost {
                field: self.field.clone(),
                seen: self.seen.clone(),
                approve,
            },
        )
    }

    fn allow(&self, agent: &str) {
        Agents::new(self.paths.clone())
            .set_state(&self.field, agent, AgentState::Allowed)
            .unwrap();
    }
}

fn call(
    server: &Server<FakeHost>,
    session: &mut croft_core::mcp::Session,
    method: &str,
    params: Value,
) -> Value {
    let message = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
    server.handle(session, &message).unwrap().unwrap()
}

fn names(reply: &Value) -> Vec<String> {
    reply["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn fr_45_an_agent_sees_the_tools_of_the_sprouts_that_are_on_in_its_field_named_after_the_sprout() {
    let world = World::new();
    let devices = world.devices();
    world.allow("claude-code");
    let server = world.server(true);
    let mut session = server.open(Some("claude-code"), None).unwrap();
    let reply = call(&server, &mut session, "tools/list", Value::Null);
    assert_eq!(
        names(&reply),
        ["devices_screenshot", "devices_tap", "devices_broken"]
    );
    let tap = &reply["result"]["tools"][1];
    assert_eq!(tap["annotations"]["readOnlyHint"], false);
    assert_eq!(
        reply["result"]["tools"][0]["annotations"]["readOnlyHint"],
        true
    );
    // Turned off in the field, the sprout's tools are gone.
    Sprouts::new(world.paths.clone())
        .disable(&world.field, &devices)
        .unwrap();
    assert!(names(&call(&server, &mut session, "tools/list", Value::Null)).is_empty());
}

#[test]
fn fr_45_a_new_agent_is_pending_a_blocked_one_is_refused_and_an_allowed_one_works() {
    let world = World::new();
    world.devices();
    let server = world.server(true);
    let mut session = server.open(Some("cursor"), None).unwrap();
    let reply = call(&server, &mut session, "tools/list", Value::Null);
    assert_eq!(reply["error"]["code"], -32001);
    let agents = Agents::new(world.paths.clone());
    assert_eq!(
        agents.list(&world.field).unwrap()[0].state,
        AgentState::Pending
    );

    agents
        .set_state(&world.field, "cursor", AgentState::Blocked)
        .unwrap();
    assert_eq!(
        call(&server, &mut session, "tools/list", Value::Null)["error"]["code"],
        -32001
    );
    let refused = call(
        &server,
        &mut session,
        "tools/call",
        json!({ "name": "devices_screenshot" }),
    );
    assert_eq!(refused["error"]["code"], -32001);
    assert!(world.seen.lock().unwrap().calls.is_empty());

    agents
        .set_state(&world.field, "cursor", AgentState::Allowed)
        .unwrap();
    assert_eq!(
        names(&call(&server, &mut session, "tools/list", Value::Null)).len(),
        3
    );
}

#[test]
fn fr_45_a_tool_call_tells_its_sprout_which_agent_and_chat_called() {
    let world = World::new();
    world.devices();
    world.allow("claude-code");
    let server = world.server(true);
    let mut session = server.open(Some("claude-code"), None).unwrap();
    let ask = |meta: Value, session: &mut _| {
        call(
            &server,
            session,
            "tools/call",
            json!({ "name": "devices_screenshot", "arguments": {}, "_meta": meta }),
        )
    };
    // No chat named: the agent only, nothing guessed.
    ask(Value::Null, &mut session);
    // A chat with and without a title.
    ask(
        json!({ "croft/chat": { "id": "c1", "title": "Fix the build" } }),
        &mut session,
    );
    ask(json!({ "croft/chat": { "id": "c2" } }), &mut session);
    // A chat that isn't `{ id }` is not a chat.
    ask(json!({ "croft/chat": { "title": "no id" } }), &mut session);
    ask(json!({ "croft/chat": "c3" }), &mut session);
    let agent = |chat| Caller {
        agent: "claude-code".into(),
        chat,
    };
    let chat = |id: &str, title: Option<&str>| {
        Some(Chat {
            id: id.into(),
            title: title.map(str::to_owned),
        })
    };
    let seen = world.seen.lock().unwrap().callers.clone();
    assert_eq!(
        seen,
        [
            agent(None),
            agent(chat("c1", Some("Fix the build"))),
            agent(chat("c2", None)),
            agent(None),
            agent(None),
        ]
    );
    // What the sprout gets on the wire.
    assert_eq!(
        agent(chat("c1", Some("T"))).to_json(),
        json!({ "agent": "claude-code", "chat": { "id": "c1", "title": "T" } })
    );
    assert_eq!(agent(None).to_json(), json!({ "agent": "claude-code" }));
}

#[test]
fn fr_45_a_read_tool_runs_in_its_sprout_and_its_result_is_marked_untrusted() {
    let world = World::new();
    let devices = world.devices();
    world.allow("claude-code");
    let server = world.server(true);
    let mut session = server.open(Some("claude-code"), None).unwrap();
    let reply = call(
        &server,
        &mut session,
        "tools/call",
        json!({ "name": "devices_screenshot", "arguments": { "device": "pixel" } }),
    );
    assert_eq!(reply["result"]["isError"], false);
    assert_eq!(reply["result"]["_meta"]["croft/untrusted"], true);
    assert_eq!(
        world.seen.lock().unwrap().calls,
        [(
            devices.clone(),
            "screenshot".to_owned(),
            json!({ "device": "pixel" })
        )]
    );
    // A failure in the sprout is a tool error, not a broken session.
    let broken = call(
        &server,
        &mut session,
        "tools/call",
        json!({ "name": "devices_broken" }),
    );
    assert_eq!(broken["result"]["isError"], true);
}

#[test]
fn fr_45_a_tool_that_is_not_offered_cannot_be_called_even_by_name() {
    let world = World::new();
    world.devices();
    world.allow("claude-code");
    let server = world.server(true);
    let mut session = server.open(Some("claude-code"), None).unwrap();
    let missing = call(
        &server,
        &mut session,
        "tools/call",
        json!({ "name": "graft_commit" }),
    );
    assert_eq!(missing["error"]["code"], -32602);
    // The user turned one tool off for the field.
    Agents::new(world.paths.clone())
        .set_tool(&world.field, "devices_screenshot", false)
        .unwrap();
    let off = call(
        &server,
        &mut session,
        "tools/call",
        json!({ "name": "devices_screenshot" }),
    );
    assert_eq!(off["error"]["code"], -32602);
    assert!(world.seen.lock().unwrap().calls.is_empty());
}

#[test]
fn fr_45_an_act_tool_asks_the_first_time_per_session_and_is_remembered_for_that_session() {
    let world = World::new();
    world.devices();
    world.allow("claude-code");
    let server = world.server(true);
    let mut first = server.open(Some("claude-code"), None).unwrap();
    for _ in 0..2 {
        let reply = call(
            &server,
            &mut first,
            "tools/call",
            json!({ "name": "devices_tap" }),
        );
        assert_eq!(reply["result"]["isError"], false);
    }
    assert_eq!(world.seen.lock().unwrap().asked, ["devices_tap"]);
    // A new session asks again.
    let mut second = server.open(Some("claude-code"), None).unwrap();
    call(
        &server,
        &mut second,
        "tools/call",
        json!({ "name": "devices_tap" }),
    );
    assert_eq!(world.seen.lock().unwrap().asked.len(), 2);
    // A read tool never asks.
    call(
        &server,
        &mut second,
        "tools/call",
        json!({ "name": "devices_screenshot" }),
    );
    assert_eq!(world.seen.lock().unwrap().asked.len(), 2);
}

#[test]
fn fr_45_a_declined_act_tool_does_not_run_and_the_user_can_allow_an_agent_s_acts_for_the_field() {
    let world = World::new();
    world.devices();
    world.allow("claude-code");
    let server = world.server(false);
    let mut session = server.open(Some("claude-code"), None).unwrap();
    let declined = call(
        &server,
        &mut session,
        "tools/call",
        json!({ "name": "devices_tap" }),
    );
    assert_eq!(declined["error"]["code"], -32001);
    assert!(world.seen.lock().unwrap().calls.is_empty());

    Agents::new(world.paths.clone())
        .set_act(&world.field, "claude-code", true)
        .unwrap();
    let ran = call(
        &server,
        &mut session,
        "tools/call",
        json!({ "name": "devices_tap" }),
    );
    assert_eq!(ran["result"]["isError"], false);
    assert_eq!(world.seen.lock().unwrap().calls.len(), 1);
}

#[test]
fn fr_45_every_call_is_logged_with_agent_tool_and_result_and_nothing_of_its_content() {
    let world = World::new();
    world.devices();
    world.allow("claude-code");
    let server = world.server(false);
    let mut session = server.open(Some("claude-code"), None).unwrap();
    call(
        &server,
        &mut session,
        "tools/call",
        json!({ "name": "devices_screenshot", "arguments": { "secret": "hunter2" } }),
    );
    call(
        &server,
        &mut session,
        "tools/call",
        json!({ "name": "devices_tap" }),
    );
    call(
        &server,
        &mut session,
        "tools/call",
        json!({ "name": "devices_broken" }),
    );
    let log = Activity::new(world.paths.clone())
        .recent(&world.field, 10)
        .unwrap();
    let seen: Vec<_> = log
        .iter()
        .map(|e| (e.agent.as_str(), e.tool.as_str(), e.result.as_str()))
        .collect();
    assert_eq!(
        seen,
        [
            ("claude-code", "devices_broken", "error"),
            ("claude-code", "devices_tap", "declined"),
            ("claude-code", "devices_screenshot", "ok"),
        ]
    );
    let raw = fs::read_to_string(
        world
            .paths
            .field_dir(&world.field)
            .unwrap()
            .join("mcp-activity.jsonl"),
    )
    .unwrap();
    assert!(!raw.contains("hunter2"));
}

#[test]
fn fr_45_stop_disconnects_every_agent() {
    let world = World::new();
    world.devices();
    world.allow("claude-code");
    let server = world.server(true);
    let mut session = server.open(Some("claude-code"), None).unwrap();
    assert!(
        server
            .handle(
                &mut session,
                &json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" })
            )
            .is_ok()
    );
    server.stop_all();
    assert!(
        server
            .handle(
                &mut session,
                &json!({ "jsonrpc": "2.0", "id": 2, "method": "ping" })
            )
            .is_err()
    );
}

#[test]
fn fr_45_the_token_is_made_once_and_kept_in_the_keychain() {
    let vault = MemoryVault::default();
    let first = token(&vault).unwrap();
    assert_eq!(first.len(), 64);
    assert_eq!(token(&vault).unwrap(), first);
}

#[cfg(unix)]
mod over_a_socket {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::{UnixListener, UnixStream};

    use super::*;
    use croft_core::mcp::socket_path;

    async fn send(stream: &mut BufReader<UnixStream>, line: Value) -> Value {
        stream
            .get_mut()
            .write_all(format!("{line}\n").as_bytes())
            .await
            .unwrap();
        let mut reply = String::new();
        stream.read_line(&mut reply).await.unwrap();
        serde_json::from_str(&reply).unwrap_or(Value::Null)
    }

    #[tokio::test]
    async fn fr_45_an_agent_lists_and_calls_a_sprouts_tool_over_the_socket() {
        let world = World::new();
        let devices = world.devices();
        world.allow("claude-code");
        let path = socket_path(&world.paths);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let listener = UnixListener::bind(&path).unwrap();
        let server = world.server(true);
        tokio::spawn(server.serve(listener, "secret-token".into()));

        // A wrong token is refused before anything is answered.
        let mut bad = BufReader::new(UnixStream::connect(&path).await.unwrap());
        let refused = send(
            &mut bad,
            json!({ "hello": { "token": "nope", "agent": "claude-code" } }),
        )
        .await;
        assert_eq!(refused["hello"], "refused");

        let mut agent = BufReader::new(UnixStream::connect(&path).await.unwrap());
        let hello = send(
            &mut agent,
            json!({ "hello": { "token": "secret-token", "agent": "claude-code" } }),
        )
        .await;
        assert_eq!(hello["hello"], "ok");
        let init = send(
            &mut agent,
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} }),
        )
        .await;
        assert_eq!(init["result"]["serverInfo"]["name"], "croft");
        let list = send(
            &mut agent,
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
        )
        .await;
        assert_eq!(names(&list)[0], "devices_screenshot");
        let called = send(
            &mut agent,
            json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "devices_screenshot" } }),
        )
        .await;
        assert_eq!(called["result"]["isError"], false);
        assert_eq!(world.seen.lock().unwrap().calls[0].0, devices);
    }
}

#[cfg(windows)]
mod over_a_pipe {
    use std::time::Duration;

    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeClient};

    use super::*;
    use croft_core::mcp::{bind_pipe, pipe_name};

    /// The error Windows gives while the server is between two instances of the pipe.
    const PIPE_BUSY: i32 = 231;

    async fn connect(name: &str) -> BufReader<NamedPipeClient> {
        for _ in 0..50 {
            match ClientOptions::new().open(name) {
                Ok(client) => return BufReader::new(client),
                Err(e) if e.raw_os_error() == Some(PIPE_BUSY) => {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                Err(e) => panic!("couldn't open the pipe: {e}"),
            }
        }
        panic!("the pipe stayed busy");
    }

    async fn send(stream: &mut BufReader<NamedPipeClient>, line: Value) -> Value {
        stream
            .get_mut()
            .write_all(format!("{line}\n").as_bytes())
            .await
            .unwrap();
        let mut reply = String::new();
        stream.read_line(&mut reply).await.unwrap();
        serde_json::from_str(&reply).unwrap_or(Value::Null)
    }

    #[tokio::test]
    async fn fr_45_the_pipe_name_is_the_same_for_a_data_folder_and_differs_between_two() {
        let (a, b) = (World::new(), World::new());
        assert_eq!(pipe_name(&a.paths), pipe_name(&a.paths));
        assert_ne!(pipe_name(&a.paths), pipe_name(&b.paths));
        assert!(pipe_name(&a.paths).starts_with(r"\\.\pipe\croft-mcp-"));
    }

    #[tokio::test]
    async fn fr_45_a_second_croft_cannot_take_the_same_pipe() {
        let world = World::new();
        let name = pipe_name(&world.paths);
        let _first = bind_pipe(&name).unwrap();
        assert!(bind_pipe(&name).is_err());
    }

    #[tokio::test]
    async fn fr_45_an_agent_lists_and_calls_a_sprouts_tool_over_the_pipe() {
        let world = World::new();
        let devices = world.devices();
        world.allow("claude-code");
        let name = pipe_name(&world.paths);
        let first = bind_pipe(&name).unwrap();
        let server = world.server(true);
        tokio::spawn(server.serve_pipe(first, name.clone(), "secret-token".into()));

        // A wrong token is refused before anything is answered.
        let mut bad = connect(&name).await;
        let refused = send(
            &mut bad,
            json!({ "hello": { "token": "nope", "agent": "claude-code" } }),
        )
        .await;
        assert_eq!(refused["hello"], "refused");

        let mut agent = connect(&name).await;
        let hello = send(
            &mut agent,
            json!({ "hello": { "token": "secret-token", "agent": "claude-code" } }),
        )
        .await;
        assert_eq!(hello["hello"], "ok");
        let list = send(
            &mut agent,
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
        )
        .await;
        assert_eq!(names(&list)[0], "devices_screenshot");
        let called = send(
            &mut agent,
            json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "devices_screenshot" } }),
        )
        .await;
        assert_eq!(called["result"]["isError"], false);
        assert_eq!(world.seen.lock().unwrap().calls[0].0, devices);
    }
}
