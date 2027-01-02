// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! L0-3: the plugin API schemas cover the Plugin API note, the examples validate against
//! them, the hand-written handshake types agree with them, and generation is deterministic
//! and up to date (FR-40).

use std::collections::BTreeSet;
use std::path::PathBuf;

use croft_codegen::{Paths, bundle, generate, stale};
use croft_protocol::generated::{self, MethodKind};
use serde_json::{Value, json};

fn paths() -> Paths {
    Paths::in_repo(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

fn examples() -> serde_json::Map<String, Value> {
    let path = paths().bundle.with_file_name("examples.json");
    let text = std::fs::read_to_string(path).expect("examples.json");
    match serde_json::from_str(&text).expect("valid JSON") {
        Value::Object(map) => map,
        other => panic!("examples.json must be an object, got {other}"),
    }
}

/// Every method and event the Plugin API note's Namespaces table names, with the sprout's
/// side of the wire spelled `namespace.name`.
const NOTE_METHODS: &[&str] = &[
    "commands.register",
    "commands.execute",
    "projects.list",
    "projects.active",
    "projects.roots",
    "projects.selection",
    "projects.setSelection",
    "projects.addKind",
    // Not in the vault note yet: srctool/croft#260 (Wiki adds it to the Plugin API note).
    "projects.open",
    "projects.close",
    // Not in the vault note yet: srctool/croft#275 (Wiki adds it to the Plugin API note).
    "projects.worktrees",
    "events.subscribe",
    "events.unsubscribe",
    "events.publish",
    "fs.read",
    "fs.write",
    "fs.list",
    "fs.stat",
    "fs.delete",
    "fs.rename",
    "fs.copyTo",
    "fs.watch",
    "fs.streamUrl",
    "fs.localPath",
    "fs.reveal",
    "process.spawn",
    "process.write",
    "process.kill",
    "process.output",
    "process.exit",
    "terminal.open",
    "terminal.write",
    "terminal.resize",
    "terminal.close",
    "terminal.data",
    "terminal.exit",
    "http.request",
    "http.cancel",
    "secrets.get",
    "secrets.set",
    "secrets.delete",
    "ui.notify",
    "ui.quickPick",
    "ui.input",
    "ui.confirm",
    "ui.progress",
    "ui.badge",
    "ui.statusItem",
    "ui.setFullScreen",
    "ui.fullScreenChanged",
    "ui.resourceMenu",
    "clipboard.write",
    "clipboard.read",
    "sidecar.call",
    "workbench.setLayout",
    "workbench.current",
    "workbench.setSide",
    "workbench.side",
    "workbench.sideChanged",
    "workbench.layoutChanged",
    "settings.get",
    "settings.changed",
    "fields.current",
    "fields.changed",
    "storage.path",
    "storage.cachePath",
    "storage.usage",
    "lifecycle.hidden",
    "lifecycle.shown",
    "lifecycle.saveState",
    "lifecycle.restoreState",
    "tools.ensure",
    "jobs.start",
    "jobs.update",
    "jobs.finish",
    "jobs.cancel",
    "streams.open",
    "streams.write",
    "streams.close",
    "streams.read",
    "openers.open",
    "openers.handle",
    "providers.call",
    "providers.available",
    "providers.extensions",
    "switchers.setItems",
    "switchers.setCurrent",
    "companions.show",
    "companions.hide",
    "companions.dock",
    "companions.openWorkbench",
    "integrations.available",
    "integrations.changed",
    "mcp.call",
    // Handshake and Transport.
    "initialize",
    "initialized",
    "shutdown",
    "exit",
    "$/cancelRequest",
    "$/progress",
];

/// Methods the schemas add so the note's methods are usable; each is a ruling in
/// `plans/progress.md`.
const ADDED: &[&str] = &[
    // 0.12.0: a sprout reads which of its parts are on (needs the Plugin API note to list it).
    "parts.list",
    // 0.12.0: a menu item with a check mark (needs the Plugin API note to list it).
    "commands.setChecked",
    // 0.12.0: the tabs of the top bar (needs the Plugin API note to list them).
    "ui.setTabs",
    "ui.tabActivated",
    "ui.tabClosed",
    "ui.doubleShift",
    "ui.tabRequested",
    // 0.12.0: a sprout's tool windows.
    "ui.openWindow",
    "ui.windowParams",
    "ui.windowClosed",
    "events.event",
    "fs.unwatch",
    "fs.changed",
    "fs.rescan",
    "fs.imageUrl",
    "fs.imageReady",
    "switchers.selected",
    "process.closeStdin",
];

/// The Plugin API note's Host events table.
const NOTE_TOPICS: &[&str] = &[
    "project.opened",
    "project.closed",
    "project.activated",
    "sprout.focused",
    "sprout.hidden",
    "field.switched",
    "selection.changed",
    "fs.changed",
    "fs.rescan",
    "theme.changed",
    "keymap.changed",
    // Not in the Plugin API note yet: added for srctool/croft#266 (see the changelog's
    // Unreleased entry); the note needs it listed.
    "sidecar.restarted",
];

fn names() -> BTreeSet<&'static str> {
    generated::METHODS
        .iter()
        .map(|method| method.name)
        .collect()
}

#[test]
fn fr40_every_method_in_the_plugin_api_note_has_a_schema() {
    let have = names();
    let missing: Vec<_> = NOTE_METHODS
        .iter()
        .filter(|name| !have.contains(*name))
        .collect();
    assert!(missing.is_empty(), "no schema for {missing:?}");
}

#[test]
fn fr40_every_extra_method_is_a_documented_addition() {
    let note: BTreeSet<_> = NOTE_METHODS.iter().copied().collect();
    let added: BTreeSet<_> = ADDED.iter().copied().collect();
    let extra: Vec<_> = names()
        .into_iter()
        .filter(|n| !note.contains(n) && !added.contains(n))
        .collect();
    assert!(
        extra.is_empty(),
        "undocumented methods {extra:?}: add them to ADDED and the ledger"
    );
    let unused: Vec<_> = added
        .iter()
        .filter(|name| !names().contains(*name))
        .collect();
    assert!(unused.is_empty(), "ADDED names no method: {unused:?}");
}

#[test]
fn fr40_every_host_event_topic_has_a_payload_schema() {
    let have: BTreeSet<_> = generated::TOPICS.iter().map(|topic| topic.topic).collect();
    let want: BTreeSet<_> = NOTE_TOPICS.iter().copied().collect();
    assert_eq!(have, want);
}

#[test]
fn fr40_the_registry_is_sorted_and_consistent() {
    let names: Vec<_> = generated::METHODS
        .iter()
        .map(|method| method.name)
        .collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    assert_eq!(names, sorted);
    for method in generated::METHODS {
        match method.kind {
            MethodKind::Request => assert!(method.result.is_some(), "{}", method.name),
            MethodKind::Notification => assert!(method.result.is_none(), "{}", method.name),
        }
    }
}

#[test]
fn fr40_every_method_has_an_example_and_every_example_validates() {
    let bundle = bundle(&paths().schema_dir).expect("bundles");
    let definitions = bundle["definitions"].clone();
    let validate = |what: &str, type_name: &str, instance: &Value| {
        let schema =
            json!({ "$ref": format!("#/definitions/{type_name}"), "definitions": definitions });
        let validator = jsonschema::validator_for(&schema).expect("compiles");
        let errors: Vec<String> = validator
            .iter_errors(instance)
            .map(|e| e.to_string())
            .collect();
        assert!(
            errors.is_empty(),
            "{what} ({type_name}) doesn't validate: {errors:?}\n{instance}"
        );
    };
    let examples = examples();
    for method in generated::METHODS {
        let example = examples
            .get(method.name)
            .unwrap_or_else(|| panic!("no example for {}", method.name));
        for (key, type_name) in [("params", method.params), ("result", method.result)] {
            match (type_name, example.get(key)) {
                (Some(type_name), Some(instance)) => {
                    validate(&format!("{} {key}", method.name), type_name, instance)
                }
                (Some(_), None) => panic!("{}: example has no {key}", method.name),
                (None, Some(_)) => panic!(
                    "{}: example has {key} but the method takes none",
                    method.name
                ),
                (None, None) => {}
            }
        }
    }
    let known = names();
    for name in examples.keys() {
        assert!(
            known.contains(name.as_str()),
            "example for unknown method {name}"
        );
    }
}

#[test]
fn fr40_invalid_instances_are_rejected() {
    let bundle = bundle(&paths().schema_dir).expect("bundles");
    let check = |type_name: &str, instance: Value| {
        let schema = json!({ "$ref": format!("#/definitions/{type_name}"), "definitions": bundle["definitions"].clone() });
        let validator = jsonschema::validator_for(&schema).expect("compiles");
        assert!(
            !validator.is_valid(&instance),
            "{type_name} accepted {instance}"
        );
    };
    check("FsReadParams", json!({}));
    check("FsReadParams", json!({ "uri": "" }));
    check(
        "FsReadParams",
        json!({ "uri": "croft://local/p/a", "encoding": "latin1" }),
    );
    check("FsStat", json!({ "kind": "socket", "size": 1 }));
    check(
        "HttpResponse",
        json!({ "status": 99, "headers": {}, "body": { "data": "", "encoding": "utf8" } }),
    );
    check(
        "TerminalResizeParams",
        json!({ "terminalId": "t", "cols": 0, "rows": 10 }),
    );
    check(
        "UiProgressParams",
        json!({ "id": "x", "title": "t", "fraction": 1.5 }),
    );
    check("ProtocolCancelParams", json!({ "id": 1.5 }));
}

#[test]
fn fr40_unknown_fields_are_ignored_by_the_generated_types() {
    let params: generated::FsReadParams =
        serde_json::from_value(json!({ "uri": "croft://local/p/a", "addedLater": [1, 2] }))
            .expect("tolerates");
    assert_eq!(params.uri.as_str(), "croft://local/p/a");
}

#[test]
fn fr40_the_handwritten_handshake_agrees_with_the_schema() {
    use croft_protocol::handshake::{IdRef, InitializeParams, SproutInfo};
    let params = InitializeParams {
        api_version: croft_protocol::api_version(),
        sprout: SproutInfo {
            id: "srctool.bloom".into(),
            version: "0.1.0".into(),
        },
        field: IdRef {
            id: "software".into(),
        },
        device: IdRef { id: "local".into() },
        locale: "en".into(),
        theme: json!({ "--camo-color-primary": "#61afef" }),
    };
    let value = serde_json::to_value(&params).expect("serializes");
    let generated: generated::ProtocolInitializeParams =
        serde_json::from_value(value.clone()).expect("the generated type reads it");
    assert_eq!(serde_json::to_value(&generated).expect("serializes"), value);
}

#[test]
fn fr40_the_example_initialize_reads_into_the_handwritten_types() {
    let example = examples()["initialize"]["params"].clone();
    let params: croft_protocol::handshake::InitializeParams =
        serde_json::from_value(example).expect("hand-written type reads the example");
    assert_eq!(params.sprout.id, "srctool.bloom");
}

#[test]
fn fr40_generation_is_deterministic() {
    let first = generate(&paths()).expect("generates");
    let second = generate(&paths()).expect("generates");
    assert_eq!(first, second);
}

#[test]
fn fr40_checked_in_generated_files_are_up_to_date() {
    let stale = stale(&paths()).expect("checks");
    assert!(
        stale.is_empty(),
        "stale generated files {stale:?}: run `cargo run -p croft-codegen` and commit"
    );
}
