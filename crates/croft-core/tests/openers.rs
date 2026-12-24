// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `openers.open` on the real router (L2-5, FR-43, ADR-67): which sprout opens a resource, the
//! hand-off and the access it grants, and the OS's default app. The shell's side of the hand-off
//! is a test double; nothing here opens a real app.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex};

use croft_core::api::{Api, Asker, CallError, Desktop, Endpoint, Handoff, Origin, Picker};
use croft_core::broker::{Answer, Broker, Prompt};
use croft_core::fields::{FieldSpec, Fields};
use croft_core::paths::Paths;
use croft_core::projects::Project;
use croft_core::sprouts::Sprouts;
use serde_json::{Value, json};

/// Answers every question at once, the way the user's click would.
struct Answers(Arc<Broker>, Answer);

impl Asker for Answers {
    fn ask(&self, _field: &str, prompt: Prompt) {
        self.0.answer(prompt.id, self.1).unwrap();
    }
}

/// Takes the hand-off and says what the test told it to; remembers what it was asked.
#[derive(Default)]
struct Shell {
    handled: Mutex<Vec<(String, Value)>>,
    /// Sprouts that decline.
    declining: Mutex<Vec<String>>,
    picks: Mutex<Vec<String>>,
    asked: Mutex<Vec<Vec<String>>>,
}

impl Handoff for Shell {
    fn handle(&self, _field: &str, sprout: &str, params: &Value) -> Result<bool, CallError> {
        self.handled
            .lock()
            .unwrap()
            .push((sprout.to_owned(), params.clone()));
        Ok(!self.declining.lock().unwrap().iter().any(|s| s == sprout))
    }
}

impl Picker for Shell {
    fn pick(&self, _field: &str, _title: &str, choices: &[(String, String)]) -> Option<String> {
        self.asked
            .lock()
            .unwrap()
            .push(choices.iter().map(|c| c.0.clone()).collect());
        let mut picks = self.picks.lock().unwrap();
        if picks.is_empty() {
            None
        } else {
            Some(picks.remove(0))
        }
    }
}

#[derive(Default)]
struct Opened(Mutex<Vec<String>>);

impl Desktop for Opened {
    fn trash(&self, _path: &Path) -> io::Result<()> {
        Ok(())
    }
    fn reveal(&self, _path: &Path) -> io::Result<()> {
        Ok(())
    }
    fn open(&self, path: &Path) -> io::Result<()> {
        self.0
            .lock()
            .unwrap()
            .push(path.file_name().unwrap().to_string_lossy().into_owned());
        Ok(())
    }
}

struct World {
    root: tempfile::TempDir,
    paths: Paths,
    api: Api,
    broker: Arc<Broker>,
    field: String,
    project: Project,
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
        Self {
            project: Project {
                id: "p1".into(),
                root: folder,
                name: "demo".into(),
                kinds: Vec::new(),
                nested: Vec::new(),
            },
            api,
            broker,
            paths,
            field,
            root,
        }
    }

    fn sprout(&self, name: &str, permissions: &str) -> String {
        self.sprout_with(name, permissions, "")
    }

    fn sprout_with(&self, name: &str, permissions: &str, contributes: &str) -> String {
        let folder = self.root.path().join(name);
        fs::create_dir_all(&folder).unwrap();
        let id = format!("test.{name}");
        fs::write(
            folder.join("sprout.toml"),
            format!(
                "id = \"{id}\"\nname = \"{name}\"\nversion = \"1.0.0\"\napi = \"^0.7\"\n\
                 license = \"Apache-2.0\"\n\n[[parts]]\nid = \"main\"\nrequired = true\n{permissions}\n{contributes}\n"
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
}

impl World {
    fn shell(&self) -> Arc<Shell> {
        let shell = Arc::new(Shell::default());
        self.api.set_handoff(shell.clone());
        self.api.set_picker(shell.clone());
        shell
    }

    fn file(&self, name: &str, content: &str) {
        fs::write(self.project.root.join(name), content).unwrap();
    }

    fn open(&self, from: &str, params: Value) -> Result<Value, i32> {
        self.call(from, "openers.open", params)
    }
}

fn opener(id: &str, view: &str, patterns: &str, extra: &str) -> String {
    format!(
        "[[contributes.views]]\nid = \"{view}\"\npart = \"main\"\nentry = \"index.html\"\n\n\
         [[contributes.openers]]\npart = \"main\"\nid = \"{id}\"\nview = \"{view}\"\n\
         patterns = [{patterns}]\n{extra}"
    )
}

const PNG: &str = "\"*.png\"";
const URI: &str = "croft://local/p1/a.png";

#[test]
fn fr_43_an_opener_is_handed_the_resource_and_gets_access_to_exactly_it() {
    let world = World::new();
    let shell = world.shell();
    world.file("a.png", "png");
    world.file("b.png", "other");
    let caller = world.sprout("caller", "");
    let bloom = world.sprout_with("bloom", "", &opener("image", "viewer", PNG, ""));

    assert_eq!(
        world.open(&caller, json!({ "uri": URI })),
        Ok(json!({ "opened": true, "sproutId": bloom }))
    );
    assert_eq!(
        shell.handled.lock().unwrap()[0],
        (
            bloom.clone(),
            json!({ "uris": [URI], "openerId": "image", "viewId": "viewer", "reason": "open" })
        )
    );
    // The opener declared no `fs`, yet reads what it was handed, and nothing else.
    let read = |uri: &str| world.call(&bloom, "fs.read", json!({ "uri": uri }));
    assert_eq!(read(URI).unwrap()["content"], "png");
    assert_eq!(read("croft://local/p1/b.png"), Err(-32000));
    // Read only unless the opener edits.
    let write = |uri: &str| world.call(&bloom, "fs.write", json!({ "uri": uri, "content": "x" }));
    assert_eq!(write(URI), Err(-32000));
    // The caller got nothing from it.
    assert_eq!(
        world.call(&caller, "fs.read", json!({ "uri": URI })),
        Err(-32000)
    );
}

#[test]
fn fr_43_an_address_with_a_query_opens_by_its_path_and_the_opener_gets_the_query() {
    let world = World::new();
    let shell = world.shell();
    world.file("a.png", "png");
    world.file("b.png", "other");
    let caller = world.sprout("caller", "");
    let bloom = world.sprout_with("bloom", "", &opener("image", "viewer", PNG, ""));

    // The query names more files; they are data for the opener, not part of the path.
    let with_query = format!("{URI}?review=b.png&review=src/../c.png");
    assert_eq!(
        world.open(&caller, json!({ "uri": with_query })),
        Ok(json!({ "opened": true, "sproutId": bloom }))
    );
    assert_eq!(
        shell.handled.lock().unwrap()[0],
        (
            bloom.clone(),
            json!({ "uris": [with_query], "openerId": "image", "viewId": "viewer", "reason": "open" })
        )
    );
    // What it was handed is the file the path names, read by that address; the query grants
    // nothing and is no address for reading.
    let read = |uri: &str| world.call(&bloom, "fs.read", json!({ "uri": uri }));
    assert_eq!(read(URI).unwrap()["content"], "png");
    assert_eq!(read("croft://local/p1/b.png"), Err(-32000));
    assert_eq!(read(&with_query), Err(-32000));
}

#[test]
fn fr_43_a_query_is_refused_where_an_address_must_name_one_file_or_folder() {
    let world = World::new();
    world.file("a.png", "png");
    let caller = world.sprout("caller", "");
    let with_query = format!("{URI}?x=1");
    assert_eq!(
        world.call(&caller, "fs.read", json!({ "uri": with_query })),
        Err(-32000)
    );
}

#[test]
fn fr_43_an_editing_opener_may_write_what_it_was_handed_but_not_delete_it() {
    let world = World::new();
    world.shell();
    world.file("a.png", "png");
    let caller = world.sprout("caller", "");
    let paint = world.sprout_with(
        "paint",
        "",
        &opener("image", "canvas", PNG, "access = \"edit\"\n"),
    );
    world.open(&caller, json!({ "uri": URI })).unwrap();
    assert!(
        world
            .call(&paint, "fs.write", json!({ "uri": URI, "content": "new" }))
            .is_ok()
    );
    assert_eq!(
        fs::read_to_string(world.project.root.join("a.png")).unwrap(),
        "new"
    );
    assert_eq!(
        world.call(&paint, "fs.delete", json!({ "uri": URI })),
        Err(-32000)
    );
}

#[test]
fn fr_43_a_better_rank_wins_and_a_preferred_sprout_wins_over_rank() {
    let world = World::new();
    let shell = world.shell();
    world.file("a.png", "png");
    let caller = world.sprout("caller", "");
    let low = world.sprout_with("low", "", &opener("image", "v", PNG, "rank = 1\n"));
    let high = world.sprout_with("high", "", &opener("image", "v", PNG, "rank = 9\n"));
    assert_eq!(
        world.open(&caller, json!({ "uri": URI })).unwrap()["sproutId"],
        high.as_str()
    );
    let prefer = json!({ "uri": URI, "preferSprout": low });
    assert_eq!(
        world.open(&caller, prefer).unwrap()["sproutId"],
        low.as_str()
    );
    // Nothing needed asking: the ranks differ.
    assert!(shell.asked.lock().unwrap().is_empty());
}

#[test]
fn fr_43_two_sprouts_of_the_same_standing_ask_once_and_the_choice_is_kept() {
    let world = World::new();
    let shell = world.shell();
    world.file("a.png", "png");
    let caller = world.sprout("caller", "");
    let one = world.sprout_with("one", "", &opener("image", "v", PNG, ""));
    let two = world.sprout_with("two", "", &opener("image", "v", PNG, ""));
    // Dismissed: nothing opens, nothing is kept.
    assert_eq!(
        world.open(&caller, json!({ "uri": URI })),
        Ok(json!({ "opened": false }))
    );
    assert!(shell.handled.lock().unwrap().is_empty());
    shell.picks.lock().unwrap().push(two.clone());
    assert_eq!(
        world.open(&caller, json!({ "uri": URI })).unwrap()["sproutId"],
        two.as_str()
    );
    assert_eq!(shell.asked.lock().unwrap()[0], [one, two.clone()]);
    // Asked twice in all; the third open follows the default.
    assert_eq!(shell.asked.lock().unwrap().len(), 2);
    assert_eq!(
        world.open(&caller, json!({ "uri": URI })).unwrap()["sproutId"],
        two.as_str()
    );
    assert_eq!(shell.asked.lock().unwrap().len(), 2);
}

#[test]
fn fr_43_an_opener_that_declines_passes_it_on_and_loses_the_access() {
    let world = World::new();
    let shell = world.shell();
    world.file("a.png", "png");
    let caller = world.sprout("caller", "");
    let first = world.sprout_with("first", "", &opener("image", "v", PNG, "rank = 9\n"));
    let second = world.sprout_with("second", "", &opener("image", "v", PNG, ""));
    shell.declining.lock().unwrap().push(first.clone());
    assert_eq!(
        world.open(&caller, json!({ "uri": URI })).unwrap()["sproutId"],
        second.as_str()
    );
    assert_eq!(
        world.call(&first, "fs.read", json!({ "uri": URI })),
        Err(-32000)
    );
    assert!(
        world
            .call(&second, "fs.read", json!({ "uri": URI }))
            .is_ok()
    );
    // Nobody takes it: not opened, and no access left behind.
    shell.declining.lock().unwrap().push(second.clone());
    let again = world.open(&caller, json!({ "uri": URI }));
    assert_eq!(again, Ok(json!({ "opened": false })));
}

#[test]
fn fr_43_no_opener_means_not_opened_and_bad_addresses_are_refused() {
    let world = World::new();
    world.shell();
    world.file("a.txt", "t");
    let caller = world.sprout("caller", "");
    assert_eq!(
        world.open(&caller, json!({ "uri": "croft://local/p1/a.txt" })),
        Ok(json!({ "opened": false }))
    );
    assert_eq!(
        world.open(&caller, json!({ "uri": "croft://phone/p1/a.txt" })),
        Err(-32004)
    );
    assert_eq!(
        world.open(&caller, json!({ "uri": "croft://local/other/a.txt" })),
        Err(-32000)
    );
    assert_eq!(
        world.open(&caller, json!({ "uri": "croft://local/p1/nope.txt" })),
        Err(-32002)
    );
    assert_eq!(
        world.open(&caller, json!({ "uri": "not an address" })),
        Err(-32000)
    );
    assert_eq!(world.open(&caller, json!({})), Err(-32602));
    assert_eq!(
        world.open(
            &caller,
            json!({ "uri": "croft://local/p1/a.txt", "target": "wat" })
        ),
        Err(-32602)
    );
}

const SYSTEM: &str = r#"permissions = { system = { open = true } }"#;

#[test]
fn fr_43_the_default_app_needs_system_open_and_a_program_that_runs_code_asks_every_time() {
    let world = World::new();
    let opened = Arc::new(Opened::default());
    world.api.set_desktop(opened.clone());
    world
        .api
        .set_asker(Arc::new(Answers(world.broker.clone(), Answer::Always)));
    world.file("a.png", "png");
    world.file("go.command", "#!/bin/sh");
    let none = world.sprout("none", "");
    let may = world.sprout("may", SYSTEM);
    let system = |uri: &str| json!({ "uri": uri, "target": "system" });

    assert_eq!(world.open(&none, system(URI)), Err(-32000));
    assert!(opened.0.lock().unwrap().is_empty());
    assert_eq!(world.open(&may, system(URI)), Ok(json!({ "opened": true })));
    assert_eq!(*opened.0.lock().unwrap(), ["a.png"]);

    // "Always" was answered, yet a script type asks again each time.
    let asked = Arc::new(Mutex::new(0));
    struct Counting(Arc<Broker>, Arc<Mutex<u32>>);
    impl Asker for Counting {
        fn ask(&self, _field: &str, prompt: Prompt) {
            *self.1.lock().unwrap() += 1;
            self.0.answer(prompt.id, Answer::Always).unwrap();
        }
    }
    world
        .api
        .set_asker(Arc::new(Counting(world.broker.clone(), asked.clone())));
    let script = "croft://local/p1/go.command";
    world.open(&may, system(script)).unwrap();
    world.open(&may, system(script)).unwrap();
    assert_eq!(*asked.lock().unwrap(), 2);
    // A plain file already granted for the session doesn't ask again.
    world.open(&may, system(URI)).unwrap();
    assert_eq!(*asked.lock().unwrap(), 2);
}

#[test]
fn fr_43_open_with_offers_the_openers_then_the_default_app() {
    let world = World::new();
    let shell = world.shell();
    let opened = Arc::new(Opened::default());
    world.api.set_desktop(opened.clone());
    world
        .api
        .set_asker(Arc::new(Answers(world.broker.clone(), Answer::Once)));
    world.file("a.png", "png");
    let may = world.sprout("may", SYSTEM);
    let bloom = world.sprout_with("bloom", "", &opener("image", "v", PNG, ""));
    let ask = json!({ "uri": URI, "target": "ask" });

    shell.picks.lock().unwrap().push(bloom.clone());
    assert_eq!(
        world.open(&may, ask.clone()).unwrap()["sproutId"],
        bloom.as_str()
    );
    assert_eq!(
        shell.asked.lock().unwrap()[0],
        [bloom, "croft:default-app".to_owned()]
    );
    shell
        .picks
        .lock()
        .unwrap()
        .push("croft:default-app".to_owned());
    assert_eq!(world.open(&may, ask.clone()), Ok(json!({ "opened": true })));
    assert_eq!(*opened.0.lock().unwrap(), ["a.png"]);
    // Dismissed.
    assert_eq!(world.open(&may, ask), Ok(json!({ "opened": false })));
}
