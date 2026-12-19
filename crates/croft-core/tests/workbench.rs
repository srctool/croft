// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `workbench.setLayout` and `workbench.current` on the real router (L2-12, ADR-68): a sprout
//! switches between the layouts its manifest declares, the host remembers the choice per
//! project, and only the sprout's own layouts exist for it.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::sync::Arc;
use std::time::{Duration, Instant};

use croft_core::api::{Api, Endpoint, Notice, Origin};
use croft_core::broker::Broker;
use croft_core::fields::{FieldSpec, Fields};
use croft_core::lifecycle::{Area, workbench};
use croft_core::paths::Paths;
use croft_core::projects::Project;
use croft_core::sprouts::Sprouts;
use serde_json::{Value, json};
use tokio::sync::broadcast::Receiver;

struct World {
    root: tempfile::TempDir,
    paths: Paths,
    api: Api,
    notices: std::sync::Mutex<Receiver<Notice>>,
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
            notices: std::sync::Mutex::new(api.subscribe()),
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
                "id = \"{id}\"\nname = \"{name}\"\nversion = \"1.0.0\"\napi = \"^0.3\"\n\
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

const BLOOM: &str = r#"
[[contributes.views]]
id = "folders"
part = "main"
entry = "folders.html"
[[contributes.views]]
id = "gallery"
part = "main"
entry = "gallery.html"
[[contributes.views]]
id = "viewer"
part = "main"
entry = "viewer.html"

[[contributes.workbench.layouts]]
id = "grid"
part = "main"
title = "Grid"
views = ["side:folders", "main:gallery"]

[[contributes.workbench.layouts]]
id = "carousel"
part = "main"
title = "Carousel"
views = ["main:viewer"]
"#;

impl World {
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

    fn in_project(&self, id: &str) -> Project {
        Project {
            id: id.into(),
            ..self.project.clone()
        }
    }

    fn call_in(
        &self,
        project: &Project,
        sprout: &str,
        method: &str,
        params: Value,
    ) -> Result<Value, i32> {
        self.api
            .call(
                &Origin {
                    field: &self.field,
                    sprout,
                    endpoint: Endpoint::View,
                    project: Some(project),
                    open: std::slice::from_ref(project),
                },
                method,
                &params,
            )
            .map_err(|e| e.code)
    }
}

#[test]
fn fr_5_the_manifest_layouts_become_the_workbench_of_the_sprout() {
    let world = World::new();
    let bloom = world.sprout_with("bloom", "", BLOOM);
    let bench = workbench(&Sprouts::new(world.paths.clone()), &world.field, &bloom).unwrap();
    assert_eq!(bench.layouts.len(), 2);
    assert_eq!(bench.layouts[0].id, "grid");
    assert_eq!(
        bench.layouts[0].views,
        [
            (Area::Side, "folders".to_owned()),
            (Area::Main, "gallery".to_owned())
        ]
    );
    assert_eq!(bench.layouts[1].title, "Carousel");
}

#[test]
fn fr_5_a_sprout_without_layouts_has_none_to_switch() {
    let world = World::new();
    let plain = world.sprout("plain", "");
    assert_eq!(
        world.call(&plain, "workbench.current", json!({})),
        Err(-32004)
    );
    assert_eq!(
        world.call(&plain, "workbench.setLayout", json!({ "layoutId": "grid" })),
        Err(-32602)
    );
}

#[test]
fn fr_5_the_first_layout_is_current_until_the_sprout_switches() {
    let world = World::new();
    let bloom = world.sprout_with("bloom", "", BLOOM);
    assert_eq!(
        world.call(&bloom, "workbench.current", json!({})),
        Ok(json!({ "layoutId": "grid" }))
    );
    assert_eq!(
        world.call(
            &bloom,
            "workbench.setLayout",
            json!({ "layoutId": "carousel" })
        ),
        Ok(Value::Null)
    );
    assert_eq!(
        world.call(&bloom, "workbench.current", json!({})),
        Ok(json!({ "layoutId": "carousel" }))
    );
    // Only its own layouts exist for it.
    assert_eq!(
        world.call(&bloom, "workbench.setLayout", json!({ "layoutId": "nope" })),
        Err(-32602)
    );
    assert_eq!(
        world.call(&bloom, "workbench.current", json!({})),
        Ok(json!({ "layoutId": "carousel" }))
    );
}

#[test]
fn fr_5_the_choice_is_kept_per_project_and_survives_a_new_router() {
    let world = World::new();
    let bloom = world.sprout_with("bloom", "", BLOOM);
    let two = world.in_project("p2");
    world
        .call(
            &bloom,
            "workbench.setLayout",
            json!({ "layoutId": "carousel" }),
        )
        .unwrap();
    assert_eq!(
        world.call_in(&two, &bloom, "workbench.current", json!({})),
        Ok(json!({ "layoutId": "grid" }))
    );
    // What the host reads when the sprout opens again, after a freeze or a restart.
    let later = Api::new(
        world.paths.clone(),
        Arc::new(Broker::new(world.paths.clone())),
    );
    assert_eq!(
        later.layout_of(&world.field, Some("p1"), &bloom).as_deref(),
        Some("carousel")
    );
    assert_eq!(
        later.layout_of(&world.field, Some("p2"), &bloom).as_deref(),
        Some("grid")
    );
}

#[test]
fn fr_5_the_sprouts_views_are_told_once_per_change_with_the_params() {
    let world = World::new();
    let bloom = world.sprout_with("bloom", "", BLOOM);
    let set = |id: &str, params: Value| {
        let mut p = json!({ "layoutId": id });
        if !params.is_null() {
            p["params"] = params;
        }
        world.call(&bloom, "workbench.setLayout", p).unwrap();
    };
    set("carousel", json!({ "selected": "a.png" }));
    // The layout it is already in changes nothing.
    set("carousel", Value::Null);
    set("grid", Value::Null);
    let told = world.collect("workbench.layoutChanged", |seen| seen.len() >= 2);
    assert_eq!(
        told,
        [
            json!({ "layoutId": "carousel", "params": { "selected": "a.png" } }),
            json!({ "layoutId": "grid" })
        ]
    );
}

#[test]
fn fr_5_one_sprout_cannot_switch_the_layouts_of_another() {
    let world = World::new();
    let bloom = world.sprout_with("bloom", "", BLOOM);
    let other = world.sprout_with("other", "", "");
    assert_eq!(
        world.call(
            &other,
            "workbench.setLayout",
            json!({ "layoutId": "carousel" })
        ),
        Err(-32602)
    );
    assert_eq!(
        world.call(&bloom, "workbench.current", json!({})),
        Ok(json!({ "layoutId": "grid" }))
    );
}
