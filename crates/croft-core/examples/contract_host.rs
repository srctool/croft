// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The real host's plugin API, for the contract suite (`tests/contract`, AGENTS.md §4).
//!
//! Not shipped. It builds a throwaway Croft data folder with one field, one project and one
//! sprout, and then answers JSON lines on stdin with the same `croft_core::api::Api` the app
//! uses, so the suite that runs on the fake host runs here too.
//!
//! Argument: the fixture as JSON, `{ "permissions": ["fs.read"], "project": { "id", "name" },
//! "files": { "path": "text" } }`. Optional second argument `headless`: the API is then the one of
//! the headless host (`croft serve --headless`), so the suite runs on the fake host, the app's
//! API and the headless host alike (srctool/croft#221, H5). Input lines: `{ "id", "method", "params", "endpoint" }`
//! (endpoint `view` or `sidecar`) or `{ "id", "received": true }`. Output lines: `{ "id",
//! "result" }` or `{ "id", "error": { "code", "message", "data": { "code" } } }`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]

use std::fs;
use std::io::{BufRead, Write};
use std::sync::Arc;
use std::time::Duration;

use croft_core::api::{Api, Endpoint, Notice, Origin};
use croft_core::broker::Broker;
use croft_core::fields::{FieldSpec, Fields};
use croft_core::headless::Headless;
use croft_core::paths::Paths;
use croft_core::projects::Project;
use croft_core::sprouts::Sprouts;
use serde_json::{Value, json};

const SPROUT: &str = "test.contract";

/// The manifest's `permissions` for flat names such as `fs.read`. `secrets` stands for two
/// names the cases use, `contract-token` and `other-token`.
fn permissions(names: &[&str]) -> String {
    let mut fs = Vec::new();
    let mut other = Vec::new();
    let mut clipboard = Vec::new();
    for name in names {
        match *name {
            "fs.read" => fs.push("read = [\"project\"]"),
            "fs.write" => fs.push("write = [\"project\"]"),
            "secrets" => other.push("secrets = [\"contract-token\", \"other-token\"]".to_owned()),
            "fs.direct" => fs.push("direct = [\"project\"]"),
            "clipboard.read" => clipboard.push("\"read\""),
            "clipboard.write" => clipboard.push("\"write\""),
            other => panic!("the contract host doesn't declare `{other}` yet"),
        }
    }
    if !clipboard.is_empty() {
        other.push(format!("clipboard = [{}]", clipboard.join(", ")));
    }
    if !fs.is_empty() {
        other.push(format!("fs = {{ {} }}", fs.join(", ")));
    }
    if other.is_empty() {
        String::new()
    } else {
        format!("permissions = {{ {} }}\n", other.join(", "))
    }
}

fn main() {
    let fixture: Value = serde_json::from_str(&std::env::args().nth(1).expect("fixture"))
        .expect("the fixture is JSON");
    let root = tempfile::tempdir().unwrap();
    let paths = Paths::under(&root.path().join("croft"));
    let field = Fields::new(paths.clone())
        .create(FieldSpec::blank())
        .unwrap()
        .id;

    let folder = root.path().join("project");
    fs::create_dir_all(&folder).unwrap();
    for (path, text) in fixture["files"].as_object().into_iter().flatten() {
        let target = folder.join(path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, text.as_str().unwrap()).unwrap();
    }
    let project = Project {
        id: fixture["project"]["id"].as_str().unwrap().to_owned(),
        root: folder,
        name: fixture["project"]["name"].as_str().unwrap().to_owned(),
        kinds: Vec::new(),
        nested: Vec::new(),
    };

    let names: Vec<&str> = fixture["permissions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let sprout = root.path().join("sprout");
    fs::create_dir_all(&sprout).unwrap();
    fs::write(
        sprout.join("sprout.toml"),
        format!(
            "id = \"{SPROUT}\"\nname = \"Contract\"\nversion = \"1.0.0\"\napi = \"^0.7\"\n\
             license = \"Apache-2.0\"\n\n[[parts]]\nid = \"main\"\nrequired = true\n{}",
            permissions(&names)
        ),
    )
    .unwrap();
    let sprouts = Sprouts::new(paths.clone());
    sprouts.add_dev(&sprout).unwrap();
    sprouts.enable(&field, SPROUT).unwrap();

    let headless = (std::env::args().nth(2).as_deref() == Some("headless"))
        .then(|| Headless::new(paths.clone(), &field, Duration::from_millis(50)));
    let own;
    let api: &Api = if let Some(headless) = &headless {
        // The dev folder was loaded: a host that skipped it would answer the suite for nothing.
        assert_eq!(headless.dev_sprouts().unwrap(), [SPROUT]);
        headless.api()
    } else {
        own = Api::new(paths.clone(), Arc::new(Broker::new(paths)));
        &own
    };
    // Never the real keychain: a run of the suite leaves nothing behind.
    api.set_vault(Arc::new(croft_core::api::MemoryVault::default()));
    api.set_clipboard(Arc::new(croft_core::api::MemoryClipboard::default()));
    let mut notices = api.subscribe();
    let open = std::slice::from_ref(&project);

    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let request: Value = serde_json::from_str(&line.unwrap()).unwrap();
        let id = request["id"].clone();
        let reply = if request["received"] == true {
            let mut got = Vec::new();
            while let Ok(notice) = notices.try_recv() {
                if let Notice::Deliver { method, params, .. } = notice {
                    got.push(json!({ "method": method, "params": params }));
                }
            }
            json!({ "id": id, "result": got })
        } else {
            let endpoint = if request["endpoint"] == "sidecar" {
                Endpoint::Sidecar
            } else {
                Endpoint::View
            };
            let origin = Origin {
                field: &field,
                sprout: SPROUT,
                endpoint,
                project: Some(&project),
                open,
            };
            let method = request["method"].as_str().unwrap();
            match api.call(&origin, method, &request["params"]) {
                Ok(result) => json!({ "id": id, "result": result }),
                Err(e) => json!({
                    "id": id,
                    "error": { "code": e.code, "message": e.message, "data": { "code": e.detail } },
                }),
            }
        };
        writeln!(out, "{reply}").unwrap();
        out.flush().unwrap();
    }
}
