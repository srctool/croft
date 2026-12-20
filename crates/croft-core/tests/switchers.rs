// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `switchers.setItems` and `switchers.setCurrent` on the real router (L2-8, ADR-50): a sprout
//! reports the items of a switcher its manifest declares; the host keeps them for the keymap.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::sync::Arc;

use croft_core::api::{Api, Endpoint, Notice, Origin};
use croft_core::broker::Broker;
use croft_core::fields::{FieldSpec, Fields};
use croft_core::paths::Paths;
use croft_core::projects::Project;
use croft_core::sprouts::Sprouts;
use serde_json::{Value, json};

struct World {
    root: tempfile::TempDir,
    paths: Paths,
    api: Api,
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
        let api = Api::new(paths.clone(), broker);
        Self {
            project: Project {
                id: "p1".into(),
                root: folder,
                name: "demo".into(),
                kinds: Vec::new(),
                nested: Vec::new(),
            },
            api,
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
                "id = \"{id}\"\nname = \"{name}\"\nversion = \"1.0.0\"\napi = \"^0.6\"\n\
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

const PROFILES: &str = "[[contributes.switchers]]\nid = \"profile\"\npart = \"main\"\ntitle = \"Profile\"\nkeybinding = \"mod+alt+P\"\n";

fn items(list: &[(&str, &str)]) -> Value {
    json!({
        "switcherId": "profile",
        "items": list.iter().map(|(id, label)| json!({ "id": id, "label": label })).collect::<Vec<_>>(),
    })
}

#[test]
fn fr_46_a_sprout_reports_the_items_of_a_switcher_it_declares() {
    let world = World::new();
    let mut notices = world.api.subscribe();
    let farmhand = world.sprout_with("farmhand", "", PROFILES);
    assert_eq!(
        world.call(
            &farmhand,
            "switchers.setItems",
            items(&[("work", "Work"), ("home", "Personal")])
        ),
        Ok(Value::Null)
    );
    assert_eq!(
        world.call(
            &farmhand,
            "switchers.setCurrent",
            json!({ "switcherId": "profile", "itemId": "work" })
        ),
        Ok(Value::Null)
    );
    let reported = world.api.switchers(&world.field);
    assert_eq!(reported.len(), 1);
    let (sprout, id, switcher) = &reported[0];
    assert_eq!(
        (sprout.as_str(), id.as_str()),
        (farmhand.as_str(), "profile")
    );
    assert_eq!(
        switcher.items,
        [
            ("work".to_owned(), "Work".to_owned()),
            ("home".to_owned(), "Personal".to_owned())
        ]
    );
    assert_eq!(switcher.current.as_deref(), Some("work"));
    assert!(matches!(
        notices.try_recv(),
        Ok(Notice::SwitchersChanged { .. })
    ));
}

#[test]
fn fr_46_a_switcher_the_manifest_does_not_declare_and_a_bad_item_are_refused() {
    let world = World::new();
    let plain = world.sprout("plain", "");
    assert_eq!(
        world.call(&plain, "switchers.setItems", items(&[("a", "A")])),
        Err(-32602)
    );
    let farmhand = world.sprout_with("farmhand", "", PROFILES);
    assert_eq!(
        world.call(
            &farmhand,
            "switchers.setItems",
            items(&[("a", "A"), ("a", "B")])
        ),
        Err(-32602)
    );
    assert_eq!(
        world.call(
            &farmhand,
            "switchers.setItems",
            json!({ "switcherId": "profile", "items": [{ "label": "x" }] })
        ),
        Err(-32602)
    );
    // Current has to be one of the items.
    assert_eq!(
        world.call(
            &farmhand,
            "switchers.setCurrent",
            json!({ "switcherId": "profile", "itemId": "work" })
        ),
        Err(-32602)
    );
    assert!(
        world
            .api
            .switchers(&world.field)
            .iter()
            .all(|(_, _, s)| s.items.is_empty())
    );
}

#[test]
fn fr_46_the_current_item_is_dropped_when_it_leaves_and_everything_goes_with_the_sprout() {
    let world = World::new();
    let farmhand = world.sprout_with("farmhand", "", PROFILES);
    world
        .call(
            &farmhand,
            "switchers.setItems",
            items(&[("work", "Work"), ("home", "Personal")]),
        )
        .unwrap();
    world
        .call(
            &farmhand,
            "switchers.setCurrent",
            json!({ "switcherId": "profile", "itemId": "work" }),
        )
        .unwrap();
    world
        .call(
            &farmhand,
            "switchers.setItems",
            items(&[("home", "Personal")]),
        )
        .unwrap();
    assert_eq!(world.api.switchers(&world.field)[0].2.current, None);
    world.api.forget(&world.field, &farmhand);
    assert!(world.api.switchers(&world.field).is_empty());
}

#[test]
fn fr_46_choosing_an_item_tells_the_sprout() {
    let world = World::new();
    let mut notices = world.api.subscribe();
    let farmhand = world.sprout_with("farmhand", "", PROFILES);
    world
        .api
        .select_item(&world.field, &farmhand, "profile", "work");
    let Ok(Notice::Deliver {
        sprout,
        method,
        params,
        ..
    }) = notices.try_recv()
    else {
        panic!("no notice");
    };
    assert_eq!(
        (sprout.as_str(), method),
        (farmhand.as_str(), "switchers.selected")
    );
    assert_eq!(params, json!({ "switcherId": "profile", "itemId": "work" }));
}

const COMMANDS: &str =
    "[[contributes.commands]]\nid = \"farmhand.newChat\"\npart = \"main\"\ntitle = \"New Chat\"\n";

#[test]
fn fr_47_a_menu_item_runs_a_sprouts_command_in_that_sprout_and_leaves_croft_s_own_alone() {
    let world = World::new();
    let mut notices = world.api.subscribe();
    let farmhand = world.sprout_with("farmhand", "", COMMANDS);
    assert!(world.api.run_for_menu(&world.field, "farmhand.newChat"));
    let Ok(Notice::Deliver {
        sprout,
        method,
        params,
        ..
    }) = notices.try_recv()
    else {
        panic!("the sprout wasn't told");
    };
    assert_eq!(
        (sprout.as_str(), method),
        (farmhand.as_str(), "commands.execute")
    );
    assert_eq!(params, json!({ "id": "farmhand.newChat" }));
    // Croft's own and unknown commands are not the sprouts' to run.
    assert!(!world.api.run_for_menu(&world.field, "croft.settings.open"));
    assert!(!world.api.run_for_menu(&world.field, "nobody.does.this"));
    assert!(notices.try_recv().is_err());
}
