// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `providers.call` and `providers.available` on the real router (L2-6, FR-44, ADR-7): one
//! sprout uses an interface another provides, the host checks both sides, and the call reaches
//! the provider through the host. The delivery to a sidecar is a test double.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::sync::{Arc, Mutex};

use croft_core::api::{Api, CallError, Endpoint, Origin, Provider};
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

/// Stands in for the provider's sidecar: answers what it was told to and remembers the calls.
#[derive(Default)]
struct Sidecars {
    calls: Mutex<Vec<(String, Value)>>,
    /// Sprouts that can't be reached.
    down: Mutex<Vec<String>>,
}

impl Provider for Sidecars {
    fn invoke(&self, _field: &str, provider: &str, call: &Value) -> Result<Value, CallError> {
        if self.down.lock().unwrap().iter().any(|s| s == provider) {
            return Err(CallError {
                code: -32004,
                message: "down".into(),
                detail: "test-down",
            });
        }
        self.calls
            .lock()
            .unwrap()
            .push((provider.to_owned(), call.clone()));
        Ok(json!({ "from": provider, "echo": call["params"] }))
    }
}

fn interfaces(lines: &str) -> String {
    format!("[interfaces]\n{lines}\n")
}

impl World {
    fn sidecars(&self) -> Arc<Sidecars> {
        let s = Arc::new(Sidecars::default());
        self.api.set_provider(s.clone());
        s
    }
}

fn status(interface: &str) -> Value {
    json!({ "interface": interface, "method": "status" })
}

#[test]
fn fr_44_a_sprout_calls_an_interface_another_sprout_provides() {
    let world = World::new();
    let side = world.sidecars();
    let tend = world.sprout_with("tend", "", &interfaces("requires = [\"scm\"]"));
    let graft = world.sprout_with("graft", "", &interfaces("provides = [\"scm\"]"));
    let call = json!({ "interface": "scm", "method": "status", "params": { "file": "a" } });
    assert_eq!(
        world.call(&tend, "providers.call", call.clone()),
        Ok(json!({ "from": graft, "echo": { "file": "a" } }))
    );
    assert_eq!(side.calls.lock().unwrap()[0], (graft, call));
    assert_eq!(
        world.call(&tend, "providers.available", json!({ "interface": "scm" })),
        Ok(json!({ "available": true, "version": "1" }))
    );
}

#[test]
fn fr_44_both_sides_must_have_said_so() {
    let world = World::new();
    let side = world.sidecars();
    let silent = world.sprout("silent", "");
    let tend = world.sprout_with("tend", "", &interfaces("requires = [\"scm\"]"));
    // The provider never listed it under `provides`: nothing to call.
    world.sprout_with("graft", "", &interfaces("provides = [\"hosting\"]"));
    assert_eq!(
        world.call(&tend, "providers.call", status("scm")),
        Err(-32004)
    );
    assert_eq!(
        world.call(&tend, "providers.available", json!({ "interface": "scm" })),
        Ok(json!({ "available": false }))
    );
    // The caller never listed it under `requires` or `recommends`: refused, even if it exists.
    world.sprout_with("hub", "", &interfaces("provides = [\"scm\"]"));
    assert_eq!(
        world.call(&silent, "providers.call", status("scm")),
        Err(-32000)
    );
    assert_eq!(
        world.call(
            &silent,
            "providers.available",
            json!({ "interface": "scm" })
        ),
        Err(-32000)
    );
    assert!(world.call(&tend, "providers.call", status("scm")).is_ok());
    assert_eq!(side.calls.lock().unwrap().len(), 1);
}

#[test]
fn fr_44_a_sprout_off_in_the_field_provides_nothing() {
    let world = World::new();
    world.sidecars();
    let tend = world.sprout_with("tend", "", &interfaces("requires = [\"scm\"]"));
    let graft = world.sprout_with("graft", "", &interfaces("provides = [\"scm\"]"));
    Sprouts::new(world.paths.clone())
        .disable(&world.field, &graft)
        .unwrap();
    assert_eq!(
        world.call(&tend, "providers.call", status("scm")),
        Err(-32004)
    );
}

#[test]
fn fr_44_a_namespaced_interface_is_versioned_and_a_bare_name_takes_the_highest() {
    let world = World::new();
    world.sidecars();
    let tend = world.sprout_with(
        "tend",
        "",
        &interfaces("requires = [\"srctool.tend/language\"]"),
    );
    let one = world.sprout_with(
        "one",
        "",
        &interfaces("provides = [\"srctool.tend/language@1\"]"),
    );
    let two = world.sprout_with(
        "two",
        "",
        &interfaces("provides = [\"srctool.tend/language@2\", \"srctool.tend/language@1\"]"),
    );
    let available = |interface: &str| {
        world.call(
            &tend,
            "providers.available",
            json!({ "interface": interface }),
        )
    };
    assert_eq!(
        available("srctool.tend/language"),
        Ok(json!({ "available": true, "version": "2" }))
    );
    assert_eq!(
        available("srctool.tend/language@1"),
        Ok(json!({ "available": true, "version": "1" }))
    );
    assert_eq!(
        available("srctool.tend/language@3"),
        Ok(json!({ "available": false }))
    );
    let call = |interface: &str| {
        world
            .call(&tend, "providers.call", status(interface))
            .unwrap()
    };
    assert_eq!(call("srctool.tend/language")["from"], two.as_str());
    // @1 is provided by both: the sprout id breaks the tie.
    assert_eq!(call("srctool.tend/language@1")["from"], one.as_str());
}

#[test]
fn fr_44_a_provider_that_cannot_be_reached_is_skipped() {
    let world = World::new();
    let side = world.sidecars();
    let tend = world.sprout_with("tend", "", &interfaces("recommends = [\"scm\"]"));
    let one = world.sprout_with("one", "", &interfaces("provides = [\"scm\"]"));
    let two = world.sprout_with("two", "", &interfaces("provides = [\"scm\"]"));
    side.down.lock().unwrap().push(one);
    assert_eq!(
        world.call(&tend, "providers.call", status("scm")).unwrap()["from"],
        two.as_str()
    );
    side.down.lock().unwrap().push(two);
    assert_eq!(
        world.call(&tend, "providers.call", status("scm")),
        Err(-32004)
    );
}

#[test]
fn fr_44_a_sprout_never_calls_itself_and_a_call_needs_a_delivery_and_a_sane_size() {
    let world = World::new();
    let both = world.sprout_with(
        "both",
        "",
        &interfaces("requires = [\"scm\"]\nprovides = [\"scm\"]"),
    );
    assert_eq!(
        world.call(&both, "providers.call", status("scm")),
        Err(-32004)
    );
    let tend = world.sprout_with("tend", "", &interfaces("requires = [\"scm\"]"));
    world.sprout_with("graft", "", &interfaces("provides = [\"scm\"]"));
    // Nobody carries the call yet.
    assert_eq!(
        world.call(&tend, "providers.call", status("scm")),
        Err(-32004)
    );
    world.sidecars();
    assert_eq!(
        world.call(&tend, "providers.call", json!({ "interface": "scm" })),
        Err(-32602)
    );
    let big = "x".repeat(2 * 1024 * 1024);
    assert_eq!(
        world.call(
            &tend,
            "providers.call",
            json!({ "interface": "scm", "method": "x", "params": big })
        ),
        Err(-32602)
    );
}

impl World {
    /// An extension of `extends`. The manifest has no table of its own for an extension's data
    /// (it lives in files in its folder), so what a provider reads is `extends` and the folder.
    fn extension(&self, name: &str, extends: &str) -> String {
        let folder = self.root.path().join(name);
        fs::create_dir_all(&folder).unwrap();
        let id = format!("test.{name}");
        fs::write(
            folder.join("sprout.toml"),
            format!(
                "id = \"{id}\"\nname = \"{name}\"\nversion = \"2.0.0\"\napi = \"^0.7\"\n\
                 license = \"Apache-2.0\"\nkind = \"extension\"\nextends = \"{extends}\"\n"
            ),
        )
        .unwrap();
        let sprouts = Sprouts::new(self.paths.clone());
        sprouts.add_dev(&folder).unwrap();
        sprouts.enable(&self.field, &id).unwrap();
        id
    }
}

#[test]
fn fr_44_the_provider_lists_the_enabled_extensions_of_its_interface() {
    let world = World::new();
    let tend = world.sprout_with(
        "tend",
        "",
        &interfaces("provides = [\"srctool.tend/language@1\"]"),
    );
    let dart = world.extension("dart", "srctool.tend/language@1");
    // Another version of the interface, and one that is installed but off in this field.
    world.extension("future", "srctool.tend/language@2");
    let off = world.extension("off", "srctool.tend/language@1");
    Sprouts::new(world.paths.clone())
        .disable(&world.field, &off)
        .unwrap();
    let ask = json!({ "interface": "srctool.tend/language@1" });
    let reply = world
        .call_as(
            &tend,
            Endpoint::Sidecar,
            "providers.extensions",
            ask.clone(),
        )
        .unwrap();
    let list = reply["extensions"].as_array().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["id"], json!(dart));
    assert_eq!(list[0]["version"], "2.0.0");
    assert_eq!(list[0]["manifest"]["extends"], "srctool.tend/language@1");
    // The sidecar gets the folder the files are in; a view never gets an OS path (ADR-58).
    assert!(list[0]["dir"].as_str().unwrap().ends_with("dart"));
    let view = world
        .call(&tend, "providers.extensions", ask.clone())
        .unwrap();
    assert!(view["extensions"][0].get("dir").is_none());
}

#[test]
fn fr_44_only_the_provider_of_an_interface_lists_its_extensions() {
    let world = World::new();
    world.sprout_with(
        "tend",
        "",
        &interfaces("provides = [\"srctool.tend/language@1\"]"),
    );
    let other = world.sprout("other", "");
    world.extension("dart", "srctool.tend/language@1");
    let ask = json!({ "interface": "srctool.tend/language@1" });
    assert_eq!(
        world.call_as(&other, Endpoint::Sidecar, "providers.extensions", ask),
        Err(-32000)
    );
}
