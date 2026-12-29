// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `croft serve --headless` and `croft mcp` talking to each other for real, on every system
//! (FR-45; srctool/croft#288): the agent socket is a Unix socket on macOS and Linux and a named
//! pipe on Windows, and this is what keeps both working.
//!
//! It runs the two built programs, in a data folder of its own (the environment the programs see
//! is redirected to a temp folder). It needs the OS keychain, because the programs keep the
//! agent token there, so it is `#[ignore]`d for `cargo test` and run by the `agent-e2e` CI job
//! with `--ignored`, on a throw-away runner.

#![allow(clippy::unwrap_used)]

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use croft_core::fields::{FieldSpec, Fields};
use croft_core::mcp::{AgentState, Agents};
use croft_core::paths::{Env, Paths, Platform};
use serde_json::{Value, json};

const CROFT: &str = env!("CARGO_BIN_EXE_croft");

/// The environment the programs see: every folder they use is below `home`.
///
/// Not on macOS: the keychain is found through the real home folder, so a redirected home has no
/// keychain and the programs can't keep their token. There the programs use the real folders,
/// which is only done on a CI runner (see `home`).
fn redirect(command: &mut Command, home: &Path) {
    if cfg!(target_os = "macos") {
        let _ = home;
        return;
    }
    command
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("LOCALAPPDATA", home.join("local"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .env("XDG_STATE_HOME", home.join("state"));
}

fn paths_in(home: &Path) -> Paths {
    if cfg!(target_os = "macos") {
        return Paths::detect().unwrap();
    }
    let env = Env {
        home: Some(home.to_path_buf()),
        local_app_data: Some(home.join("local")),
        xdg_data_home: Some(home.join("data")),
        xdg_cache_home: Some(home.join("cache")),
        xdg_state_home: Some(home.join("state")),
    };
    Paths::for_platform(Platform::current(), &env).unwrap()
}

struct Shim {
    child: Child,
    lines: std::io::Lines<BufReader<std::process::ChildStdout>>,
}

impl Shim {
    /// Starts `croft mcp`; `None` while the headless Croft isn't listening yet.
    fn start(home: &Path, field: &str) -> Option<Self> {
        let mut command = Command::new(CROFT);
        redirect(&mut command, home);
        let mut child = command
            .args(["mcp", "--agent", "ci", "--field", field])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // Nothing is said before the hello is answered: a refused one ends the program.
        std::thread::sleep(Duration::from_millis(300));
        if child.try_wait().unwrap().is_some() {
            return None;
        }
        let stdout = child.stdout.take().unwrap();
        Some(Self {
            child,
            lines: BufReader::new(stdout).lines(),
        })
    }

    fn call(&mut self, id: u64, method: &str, params: Value) -> Value {
        let message = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        let stdin = self.child.stdin.as_mut().unwrap();
        writeln!(stdin, "{message}").unwrap();
        stdin.flush().unwrap();
        let line = self.lines.next().unwrap().unwrap();
        serde_json::from_str(&line).unwrap()
    }
}

impl Drop for Shim {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct Serving(Child);

impl Drop for Serving {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
#[ignore = "needs the OS keychain; the agent-e2e CI job runs it with --ignored"]
fn fr_45_croft_mcp_reaches_croft_serve_on_every_system() {
    if cfg!(target_os = "macos") {
        // The real data folder is used here, so never on a developer's own Mac.
        assert!(
            std::env::var_os("CI").is_some(),
            "on macOS this test writes into the real Croft folders: run it on a CI runner (CI=1)"
        );
    }
    let home = tempfile::tempdir().unwrap();
    let paths = paths_in(home.path());
    let field = Fields::new(paths.clone())
        .create(FieldSpec::blank())
        .unwrap()
        .id;
    // The user's yes for this agent, as Settings › Agents would write it.
    Agents::new(paths)
        .set_state(&field, "ci", AgentState::Allowed)
        .unwrap();

    let mut serve = Command::new(CROFT);
    redirect(&mut serve, home.path());
    let _serving = Serving(
        serve
            .args(["serve", "--headless", "--field", &field])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap(),
    );

    // It takes a moment to make the token and the socket (or pipe).
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut shim = loop {
        if let Some(shim) = Shim::start(home.path(), &field) {
            break shim;
        }
        assert!(
            Instant::now() < deadline,
            "croft mcp never reached croft serve"
        );
        std::thread::sleep(Duration::from_millis(500));
    };

    let init = shim.call(1, "initialize", json!({}));
    assert_eq!(init["result"]["serverInfo"]["name"], "croft");
    let list = shim.call(2, "tools/list", json!({}));
    let names: Vec<&str> = list["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    assert!(names.contains(&"croft_sprouts_list"), "tools: {names:?}");
    let called = shim.call(
        3,
        "tools/call",
        json!({ "name": "croft_sprouts_list", "arguments": {} }),
    );
    assert_eq!(called["result"]["isError"], false, "reply: {called}");
}
