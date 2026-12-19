// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The two sample sprouts as they are in `sprouts/`, on the real router (L2-14, the first two
//! *Done when* lines of L2): a sprout is denied what it didn't declare, and one sample opens a
//! file in the other. The shell's side of the hand-off is a test double.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use croft_core::api::{Api, CallError, Endpoint, Handoff, Origin};
use croft_core::broker::Broker;
use croft_core::fields::{FieldSpec, Fields};
use croft_core::paths::Paths;
use croft_core::projects::Project;
use croft_core::sprouts::Sprouts;
use serde_json::{Value, json};

const NOTES: &str = "srctool.sample-notes";
const CLOCK: &str = "srctool.sample-clock";

#[derive(Default)]
struct Shell(Mutex<Vec<(String, Value)>>);

impl Handoff for Shell {
    fn handle(&self, _field: &str, sprout: &str, params: &Value) -> Result<bool, CallError> {
        self.0
            .lock()
            .unwrap()
            .push((sprout.to_owned(), params.clone()));
        Ok(true)
    }
}

struct World {
    _root: tempfile::TempDir,
    api: Api,
    field: String,
    project: Project,
    shell: Arc<Shell>,
}

fn sample(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../sprouts")
        .join(name)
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
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("todo.md"), "# todo").unwrap();
        let broker = Arc::new(Broker::new(paths.clone()));
        broker.set_trusted("p1", true).unwrap();
        let api = Api::new(paths.clone(), broker);
        let shell = Arc::new(Shell::default());
        api.set_handoff(shell.clone());
        let sprouts = Sprouts::new(paths);
        for name in ["sample-notes", "sample-clock"] {
            let id = sprouts.add_dev(&sample(name)).unwrap();
            sprouts.enable(&field, &id.id).unwrap();
        }
        Self {
            project: Project {
                id: "p1".into(),
                root: folder,
                name: "demo".into(),
                kinds: Vec::new(),
                nested: Vec::new(),
            },
            _root: root,
            api,
            field,
            shell,
        }
    }

    fn call(&self, sprout: &str, method: &str, params: Value) -> Result<Value, i32> {
        self.api
            .call_with_id(
                &Origin {
                    field: &self.field,
                    sprout,
                    endpoint: Endpoint::View,
                    project: Some(&self.project),
                    open: std::slice::from_ref(&self.project),
                },
                method,
                &params,
                None,
            )
            .map_err(|e| e.code)
    }
}

const NOTE: &str = "croft://local/p1/todo.md";

#[test]
fn fr_6_a_sample_is_denied_what_it_did_not_declare() {
    let world = World::new();
    // Clock declares no `fs`: the broker refuses before anything is read.
    assert_eq!(
        world.call(CLOCK, "fs.read", json!({ "uri": NOTE })),
        Err(-32000)
    );
    // Notes declares `fs.read` for the project, so the same call is allowed.
    assert_eq!(
        world
            .call(NOTES, "fs.read", json!({ "uri": NOTE }))
            .unwrap()["content"],
        "# todo"
    );
}

#[test]
fn fr_43_the_clock_opens_a_markdown_file_in_notes() {
    let world = World::new();
    assert_eq!(
        world.call(CLOCK, "openers.open", json!({ "uri": NOTE })),
        Ok(json!({ "opened": true, "sproutId": NOTES }))
    );
    let handled = world.shell.0.lock().unwrap();
    assert_eq!(handled[0].0, NOTES);
    assert_eq!(handled[0].1["uris"], json!([NOTE]));
    assert_eq!(handled[0].1["viewId"], "preview");
    drop(handled);
    // Clock still can't read it; Notes was handed access to exactly that file.
    assert_eq!(
        world.call(CLOCK, "fs.read", json!({ "uri": NOTE })),
        Err(-32000)
    );
}
