// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `ui` and `clipboard` on the real router (L2-4e, FR-40). The host draws; here a test
//! presenter answers for the user and a memory clipboard stands in for the system's.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::sync::{Arc, Mutex};

use croft_core::api::{Api, Clipboard, Endpoint, MemoryClipboard, Notice, Origin, Presenter};
use croft_core::broker::Broker;
use croft_core::fields::{FieldSpec, Fields};
use croft_core::paths::Paths;
use croft_core::projects::Project;
use croft_core::sprouts::Sprouts;
use serde_json::{Value, json};
use tokio::sync::broadcast::Receiver;

/// Answers what the user would, and remembers what it was asked.
#[derive(Default)]
struct Script {
    answers: Mutex<Vec<Option<Value>>>,
    asked: Mutex<Vec<(String, Value)>>,
    full_screen: Mutex<Vec<bool>>,
    focused: bool,
}

impl Presenter for Script {
    fn ask(
        &self,
        _field: &str,
        _sprout: &str,
        kind: &'static str,
        params: &Value,
    ) -> Option<Value> {
        self.asked
            .lock()
            .unwrap()
            .push((kind.to_owned(), params.clone()));
        let mut answers = self.answers.lock().unwrap();
        if answers.is_empty() {
            None
        } else {
            answers.remove(0)
        }
    }

    fn full_screen(&self, _field: &str, _sprout: &str, on: bool) -> bool {
        if self.focused {
            self.full_screen.lock().unwrap().push(on);
        }
        self.focused
    }
}

struct World {
    root: tempfile::TempDir,
    paths: Paths,
    api: Api,
    notices: Mutex<Receiver<Notice>>,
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
            notices: Mutex::new(api.subscribe()),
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
        let folder = self.root.path().join(name);
        fs::create_dir_all(&folder).unwrap();
        let id = format!("test.{name}");
        fs::write(
            folder.join("sprout.toml"),
            format!(
                "id = \"{id}\"\nname = \"{name}\"\nversion = \"1.0.0\"\napi = \"^0.7\"\n\
                 license = \"Apache-2.0\"\n\n[[parts]]\nid = \"main\"\nrequired = true\n{permissions}\n"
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
    fn presenter(&self, focused: bool, answers: Vec<Option<Value>>) -> Arc<Script> {
        let script = Arc::new(Script {
            answers: Mutex::new(answers),
            focused,
            ..Script::default()
        });
        self.api.set_presenter(script.clone());
        script
    }

    fn shown(&self) -> Vec<(String, Value)> {
        let mut seen = Vec::new();
        let mut notices = self.notices.lock().unwrap();
        while let Ok(notice) = notices.try_recv() {
            if let Notice::Ui { kind, params, .. } = notice {
                seen.push((kind.to_owned(), params));
            }
        }
        seen
    }
}

const NOTHING: &str = "";

/// A sprout that declares its own tabs for the top bar.
const TABS: &str = "\n[[contributes.tabs]]\npart = \"main\"\n";

#[test]
fn fr_40_toasts_progress_badges_and_status_items_reach_the_shell() {
    let world = World::new();
    let s = world.sprout("one", NOTHING);
    let calls = [
        (
            "ui.notify",
            json!({ "level": "info", "message": "hi" }),
            "notify",
        ),
        (
            "ui.progress",
            json!({ "id": "a", "title": "T", "fraction": 0.5 }),
            "progress",
        ),
        ("ui.badge", json!({ "count": 3 }), "badge"),
        (
            "ui.statusItem",
            json!({ "id": "s", "text": "x" }),
            "statusItem",
        ),
    ];
    for (method, params, _) in &calls {
        assert_eq!(
            world.call(&s, method, params.clone()),
            Ok(Value::Null),
            "{method}"
        );
    }
    let shown = world.shown();
    assert_eq!(shown.len(), 4);
    for (shown, (_, params, kind)) in shown.iter().zip(&calls) {
        assert_eq!(&shown.0, kind);
        assert_eq!(&shown.1, params);
    }
}

#[test]
fn fr_40_ui_calls_that_break_the_contract_are_refused() {
    let world = World::new();
    let s = world.sprout("one", NOTHING);
    for (method, params) in [
        ("ui.notify", json!({ "level": "loud", "message": "x" })),
        ("ui.notify", json!({ "level": "info" })),
        (
            "ui.progress",
            json!({ "id": "a", "title": "T", "fraction": 2 }),
        ),
        ("ui.badge", json!({ "count": -1 })),
        ("ui.statusItem", json!({})),
        ("ui.quickPick", json!({})),
        ("ui.input", json!({})),
        ("ui.confirm", json!({})),
        ("ui.setFullScreen", json!({})),
        (
            "ui.resourceMenu",
            json!({ "uris": [], "at": { "x": 1, "y": 1 }, "items": [] }),
        ),
    ] {
        assert_eq!(world.call(&s, method, params), Err(-32602), "{method}");
    }
    assert!(world.shown().is_empty());
}

#[test]
fn fr_40_pick_input_and_confirm_return_what_the_user_chose_and_null_when_dismissed() {
    let world = World::new();
    let s = world.sprout("one", NOTHING);
    let items = json!([{ "id": "a", "label": "A" }, { "id": "b", "label": "B" }]);
    // Nobody to ask: dismissed.
    assert_eq!(
        world.call(&s, "ui.quickPick", json!({ "items": items })),
        Ok(json!({ "ids": null }))
    );
    assert_eq!(
        world.call(&s, "ui.input", json!({ "prompt": "p" })),
        Ok(json!({ "value": null }))
    );
    assert_eq!(
        world.call(&s, "ui.confirm", json!({ "message": "m" })),
        Ok(json!({ "confirmed": false }))
    );

    world.presenter(
        false,
        vec![
            Some(json!({ "ids": ["b"] })),
            // An id that was never offered is dropped; one choice only without `multiple`.
            Some(json!({ "ids": ["zzz"] })),
            Some(json!({ "ids": ["a", "b"] })),
            Some(json!({ "value": "typed" })),
            None,
            Some(json!({ "confirmed": true })),
        ],
    );
    let pick = |extra: Value| {
        let mut p = json!({ "items": items });
        p.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        world.call(&s, "ui.quickPick", p)
    };
    assert_eq!(pick(json!({})), Ok(json!({ "ids": ["b"] })));
    // Nothing that was offered: as good as dismissed.
    assert_eq!(pick(json!({})), Ok(json!({ "ids": null })));
    assert_eq!(
        pick(json!({ "multiple": true })),
        Ok(json!({ "ids": ["a", "b"] }))
    );
    assert_eq!(
        world.call(&s, "ui.input", json!({ "prompt": "p" })),
        Ok(json!({ "value": "typed" }))
    );
    assert_eq!(
        world.call(&s, "ui.input", json!({ "prompt": "p" })),
        Ok(json!({ "value": null }))
    );
    assert_eq!(
        world.call(&s, "ui.confirm", json!({ "message": "m" })),
        Ok(json!({ "confirmed": true }))
    );
}

#[test]
fn fr_40_full_screen_is_refused_to_a_view_that_is_not_focused_and_to_a_sidecar() {
    let world = World::new();
    let s = world.sprout("one", NOTHING);
    // No presenter at all.
    assert_eq!(
        world.call(&s, "ui.setFullScreen", json!({ "on": true })),
        Err(-32000)
    );
    let hidden = world.presenter(false, vec![]);
    assert_eq!(
        world.call(&s, "ui.setFullScreen", json!({ "on": true })),
        Err(-32000)
    );
    assert!(hidden.full_screen.lock().unwrap().is_empty());

    let focused = world.presenter(true, vec![]);
    assert_eq!(
        world.call(&s, "ui.setFullScreen", json!({ "on": true })),
        Ok(Value::Null)
    );
    assert_eq!(
        world.call(&s, "ui.setFullScreen", json!({ "on": false })),
        Ok(Value::Null)
    );
    assert_eq!(*focused.full_screen.lock().unwrap(), [true, false]);
    // Only a view has a screen to fill.
    assert_eq!(
        world.call_as(
            &s,
            Endpoint::Sidecar,
            "ui.setFullScreen",
            json!({ "on": true })
        ),
        Err(-32000)
    );
    assert_eq!(focused.full_screen.lock().unwrap().len(), 2);
}

#[test]
fn fr_40_the_resource_menu_returns_the_sprouts_own_choice_and_runs_standard_items_in_the_host() {
    let world = World::new();
    let s = world.sprout("one", NOTHING);
    fs::write(world.project.root.join("a.txt"), "x").unwrap();
    let uri = "croft://local/p1/a.txt".to_string();
    let menu = |uris: Value| {
        json!({ "uris": uris, "at": { "x": 1, "y": 2 },
                "items": [{ "id": "own", "label": "Own" }, { "id": "off", "label": "Off", "disabled": true }] })
    };
    let clipboard = Arc::new(MemoryClipboard::default());
    world.api.set_clipboard(clipboard.clone());
    world.presenter(
        false,
        vec![
            Some(json!({ "chosen": "own" })),
            Some(json!({ "chosen": "off" })),
            Some(json!({ "chosen": "unknown" })),
            Some(json!({ "standard": "copyPath" })),
            None,
        ],
    );
    let call = |uris: Value| world.call(&s, "ui.resourceMenu", menu(uris));
    assert_eq!(call(json!([uri])), Ok(json!({ "chosen": "own" })));
    // A disabled or unknown item is not a choice.
    assert_eq!(call(json!([uri])), Ok(json!({})));
    assert_eq!(call(json!([uri])), Ok(json!({})));
    assert_eq!(call(json!([uri])), Ok(json!({})));
    let copied = clipboard.read_text().unwrap().unwrap();
    assert!(copied.ends_with("a.txt"), "{copied}");
    assert_eq!(call(json!([uri])), Ok(json!({})));
    // An address outside the project never reaches the menu.
    assert_eq!(call(json!(["croft://local/other/a.txt"])), Err(-32000));
}

const BOTH: &str = r#"permissions = { clipboard = ["read", "write"] }"#;

#[test]
fn fr_40_clipboard_write_and_read_need_their_own_declaration_and_serve_text_only() {
    let world = World::new();
    let both = world.sprout("both", BOTH);
    let writer = world.sprout("writer", r#"permissions = { clipboard = ["write"] }"#);
    let none = world.sprout("none", NOTHING);
    // Without a system clipboard behind it, the call can't be served.
    assert_eq!(
        world.call(
            &both,
            "clipboard.write",
            json!({ "items": [{ "type": "text/plain", "data": "x" }] })
        ),
        Err(-32004)
    );
    world
        .api
        .set_clipboard(Arc::new(MemoryClipboard::default()));
    let write = |s: &str, items: Value| world.call(s, "clipboard.write", json!({ "items": items }));
    let read = |s: &str, types: Value| world.call(s, "clipboard.read", json!({ "types": types }));

    assert_eq!(
        read(&both, json!(["text/plain"])),
        Ok(json!({ "items": [] }))
    );
    assert_eq!(
        write(&both, json!([{ "type": "text/plain", "data": "hello" }])),
        Ok(Value::Null)
    );
    assert_eq!(
        read(&both, json!(["image/png", "text/plain"])),
        Ok(json!({ "items": [{ "type": "text/plain", "data": "hello" }] }))
    );
    assert_eq!(
        write(&both, json!([{ "type": "image/png", "data": "x" }])),
        Err(-32004)
    );
    assert_eq!(read(&both, json!(["image/png"])), Err(-32004));
    assert_eq!(write(&both, json!([])), Err(-32602));
    // Declared for write only: reading is refused; and a sprout that declared nothing can't.
    assert_eq!(
        write(&writer, json!([{ "type": "text/plain", "data": "w" }])),
        Ok(Value::Null)
    );
    assert_eq!(read(&writer, json!(["text/plain"])), Err(-32000));
    assert_eq!(
        write(&none, json!([{ "type": "text/plain", "data": "n" }])),
        Err(-32000)
    );
}

#[test]
fn fr_61_ui_set_tabs_shows_a_strip_and_refuses_what_breaks_its_limits() {
    let world = World::new();
    let s = world.sprout("one", TABS);
    let tabs = |n: usize| -> Value {
        (0..n)
            .map(|i| json!({ "id": format!("t{i}"), "title": format!("Tab {i}") }))
            .collect()
    };
    let ok = json!({ "tabs": tabs(2), "activeId": "t1" });
    assert_eq!(world.call(&s, "ui.setTabs", ok.clone()), Ok(Value::Null));
    assert_eq!(
        world.call(&s, "ui.setTabs", json!({ "tabs": [] })),
        Ok(Value::Null)
    );
    assert_eq!(
        world.call(&s, "ui.setTabs", json!({ "tabs": tabs(32) })),
        Ok(Value::Null)
    );
    let shown = world.shown();
    assert_eq!((shown[0].0.as_str(), &shown[0].1), ("tabs", &ok));
    for params in [
        json!({}),
        json!({ "tabs": tabs(33) }),
        json!({ "tabs": [{ "id": "a", "title": "A" }, { "id": "a", "title": "B" }] }),
        json!({ "tabs": [{ "id": "", "title": "A" }] }),
        json!({ "tabs": [{ "id": "a" }] }),
        json!({ "tabs": [{ "id": "a", "title": "x".repeat(65) }] }),
        json!({ "tabs": tabs(2), "activeId": "nope" }),
    ] {
        assert_eq!(
            world.call(&s, "ui.setTabs", params.clone()),
            Err(-32602),
            "{params}"
        );
    }
    // Nothing refused reaches the host's strip.
    assert!(world.shown().is_empty());
}

#[test]
fn fr_61_a_sprout_without_contributes_tabs_has_no_strip() {
    let world = World::new();
    let plain = world.sprout("plain", NOTHING);
    let ok = json!({ "tabs": [{ "id": "a", "title": "A" }] });
    // The call is valid and changes nothing; the limits still apply.
    assert_eq!(world.call(&plain, "ui.setTabs", ok), Ok(Value::Null));
    assert_eq!(
        world.call(&plain, "ui.setTabs", json!({ "tabs": "no" })),
        Err(-32602)
    );
    assert!(world.shown().is_empty());
}

#[test]
fn fr_61_what_the_user_does_in_the_strip_reaches_the_sprout() {
    let world = World::new();
    let s = world.sprout("one", TABS);
    let mut got = Vec::new();
    for (kind, id) in [
        ("activated", Some("a")),
        ("closed", Some("a")),
        ("requested", None),
    ] {
        world.api.tab_event(&world.field, &s, kind, id).unwrap();
    }
    let mut notices = world.notices.lock().unwrap();
    while let Ok(notice) = notices.try_recv() {
        if let Notice::Deliver {
            method,
            params,
            sprout,
            ..
        } = notice
        {
            assert_eq!(sprout, s);
            got.push((method, params));
        }
    }
    assert_eq!(
        got,
        [
            ("ui.tabActivated", json!({ "id": "a" })),
            ("ui.tabClosed", json!({ "id": "a" })),
            ("ui.tabRequested", json!({})),
        ]
    );
    for (kind, id) in [("activated", None), ("opened", Some("a")), ("closed", None)] {
        assert!(world.api.tab_event(&world.field, &s, kind, id).is_err());
    }
}

/// A sprout with a view and a tool window for it.
const WINDOWS: &str = "\n[[contributes.views]]\nid = \"tool\"\npart = \"main\"\nentry = \"tool.html\"\n\
     \n[[contributes.windows]]\nid = \"find\"\npart = \"main\"\ntitle = \"Find\"\nview = \"tool\"\n";

#[test]
fn fr_68_a_sprout_opens_only_the_tool_windows_it_declared() {
    let world = World::new();
    let s = world.sprout("one", WINDOWS);
    let ok = json!({ "id": "find", "params": { "folder": "x" } });
    assert_eq!(world.call(&s, "ui.openWindow", ok.clone()), Ok(Value::Null));
    assert_eq!(
        world.call(&s, "ui.openWindow", json!({ "id": "find" })),
        Ok(Value::Null)
    );
    let shown = world.shown();
    assert_eq!((shown[0].0.as_str(), &shown[0].1), ("openWindow", &ok));
    for params in [
        json!({}),
        json!({ "id": "other" }),
        json!({ "id": "find", "params": "no" }),
        json!({ "id": "find", "params": { "big": "x".repeat(70_000) } }),
    ] {
        assert_eq!(
            world.call(&s, "ui.openWindow", params.clone()),
            Err(-32602),
            "{params}"
        );
    }
    let plain = world.sprout("plain", NOTHING);
    assert_eq!(
        world.call(&plain, "ui.openWindow", json!({ "id": "find" })),
        Err(-32602)
    );
    assert!(world.shown().is_empty());
}

#[test]
fn fr_68_the_sprout_is_told_when_its_window_opens_again_and_when_it_closes() {
    let world = World::new();
    let s = world.sprout("one", WINDOWS);
    world
        .api
        .window_event(&world.field, &s, "params", "find", Some(json!({ "n": 1 })))
        .unwrap();
    world
        .api
        .window_event(&world.field, &s, "closed", "find", None)
        .unwrap();
    assert!(
        world
            .api
            .window_event(&world.field, &s, "nope", "find", None)
            .is_err()
    );
    let mut got = Vec::new();
    let mut notices = world.notices.lock().unwrap();
    while let Ok(notice) = notices.try_recv() {
        if let Notice::Deliver { method, params, .. } = notice {
            got.push((method, params));
        }
    }
    assert_eq!(
        got,
        [
            (
                "ui.windowParams",
                json!({ "id": "find", "params": { "n": 1 } })
            ),
            ("ui.windowClosed", json!({ "id": "find" })),
        ]
    );
}

#[test]
fn fr_68_a_declared_tool_window_resolves_to_its_view() {
    use croft_core::tools::tool_window;
    let world = World::new();
    let s = world.sprout(
        "one",
        "\n[[contributes.views]]\nid = \"tool\"\npart = \"main\"\nentry = \"tool.html\"\n\
         \n[[contributes.windows]]\nid = \"find\"\npart = \"main\"\ntitle = \"Find\"\nview = \"tool\"\nminWidth = 480\n",
    );
    let sprouts = Sprouts::new(world.paths.clone());
    let spec = tool_window(&sprouts, &world.field, &s, "find").unwrap();
    assert_eq!(
        (
            spec.title.as_str(),
            spec.view.as_str(),
            spec.entry.as_str(),
            spec.min_width
        ),
        ("Find", "tool", "tool.html", Some(480))
    );
    assert_eq!(tool_window(&sprouts, &world.field, &s, "other"), None);
}

#[test]
fn fr_71_the_sprout_hears_a_double_shift_from_outside_its_views() {
    let world = World::new();
    let s = world.sprout("one", NOTHING);
    world.api.double_shift(&world.field, &s);
    let mut notices = world.notices.lock().unwrap();
    let mut got = Vec::new();
    while let Ok(notice) = notices.try_recv() {
        if let Notice::Deliver {
            method,
            params,
            sprout,
            ..
        } = notice
        {
            got.push((sprout, method, params));
        }
    }
    assert_eq!(got, [(s, "ui.doubleShift", json!({}))]);
}
