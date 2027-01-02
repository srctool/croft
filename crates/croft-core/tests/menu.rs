// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The app menu (L2-9, FR-47, ADR-51): the host's menus, the focused sprout's menu and sections.

#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;

use croft_core::menu::{Command, Context, Contribution, Focused, Item, Menu, build, contributions};
use serde_json::json;

fn farmhand() -> Focused {
    let menu = |menu: &str,
                command: Option<&str>,
                switcher: Option<&str>,
                group: &str,
                order: i64,
                toggle: bool| Contribution {
        menu: menu.into(),
        command: command.map(Into::into),
        switcher: switcher.map(Into::into),
        group: Some(group.into()),
        order,
        toggle,
    };
    Focused {
        id: "srctool.farmhand".into(),
        name: "Farmhand".into(),
        menus: vec![
            menu("sprout", Some("farmhand.stop"), None, "chat", 2, false),
            menu("sprout", Some("farmhand.newChat"), None, "chat", 1, false),
            menu("sprout", None, Some("profile"), "profile", 1, false),
            menu("file", Some("farmhand.newChat"), None, "chat", 1, false),
            menu(
                "view",
                Some("farmhand.toggleSessionPanel"),
                None,
                "panels",
                1,
                true,
            ),
            menu("help", Some("farmhand.help"), None, "docs", 1, false),
        ],
        commands: vec![
            ("farmhand.newChat".into(), "New Chat".into()),
            ("farmhand.stop".into(), "Stop".into()),
            ("farmhand.toggleSessionPanel".into(), "Session Panel".into()),
            ("farmhand.help".into(), "Farmhand Help".into()),
        ],
        switchers: vec![(
            "profile".into(),
            "Profile".into(),
            vec![
                ("home".into(), "Personal".into()),
                ("work".into(), "Work".into()),
            ],
            Some("work".into()),
        )],
        crashed: false,
        checked: Vec::new(),
    }
}

fn ctx() -> Context {
    Context {
        mac: true,
        focus: Some(farmhand()),
        has_project: true,
        dock: vec![
            ("srctool.farmhand".into(), "Farmhand".into()),
            ("srctool.graft".into(), "Graft".into()),
        ],
        keys: BTreeMap::from([
            ("farmhand.newChat".to_owned(), "mod+n".to_owned()),
            (
                "farmhand.switcher.profile:work".to_owned(),
                "ctrl+alt+2".to_owned(),
            ),
            ("croft.settings.open".to_owned(), "mod+,".to_owned()),
        ]),
        disabled: vec!["farmhand.stop".into()],
        on: vec!["farmhand.toggleSessionPanel".into()],
    }
}

fn menu<'a>(bar: &'a [Menu], id: &str) -> &'a Menu {
    bar.iter()
        .find(|m| m.id == id)
        .unwrap_or_else(|| panic!("no {id} menu"))
}

fn commands(items: &[Item]) -> Vec<&Command> {
    items
        .iter()
        .flat_map(|item| match item {
            Item::Command(c) => vec![c],
            Item::Submenu { items, .. } => commands(items),
            Item::Separator => Vec::new(),
        })
        .collect()
}

fn titles(menu: &Menu) -> Vec<String> {
    commands(&menu.items)
        .iter()
        .map(|c| c.title.clone())
        .collect()
}

#[test]
fn fr_47_the_focused_sprouts_menu_follows_go_and_is_named_after_it() {
    let bar = build(&ctx());
    let order: Vec<_> = bar.iter().map(|m| (m.id, m.title.as_str())).collect();
    assert_eq!(
        order,
        [
            ("croft", "Croft"),
            ("file", "File"),
            ("edit", "Edit"),
            ("view", "View"),
            ("go", "Go"),
            ("sprout", "Farmhand"),
            ("window", "Window"),
            ("help", "Help")
        ]
    );
}

#[test]
fn fr_47_with_no_sprout_focused_only_the_hosts_menus_show() {
    let bar = build(&Context {
        focus: None,
        ..ctx()
    });
    assert!(bar.iter().all(|m| m.id != "sprout"));
    // The sections are empty: nothing of Farmhand's is in File, View or Help.
    for id in ["file", "view", "help"] {
        assert!(
            !titles(menu(&bar, id))
                .iter()
                .any(|t| t.contains("Chat") || t.contains("Panel")),
            "{id}"
        );
    }
    // A host item that needs a project is greyed out without one.
    let none = build(&Context {
        focus: None,
        has_project: false,
        ..ctx()
    });
    let close = commands(&menu(&none, "file").items)
        .into_iter()
        .find(|c| c.id == "croft.project.close")
        .unwrap()
        .enabled;
    assert!(!close);
}

#[test]
fn fr_47_sections_go_into_file_view_and_help_after_the_hosts_items() {
    let bar = build(&ctx());
    let file = titles(menu(&bar, "file"));
    assert!(
        file.iter().position(|t| t == "Open Folder…") < file.iter().position(|t| t == "New Chat")
    );
    assert!(
        file.iter().position(|t| t == "New Chat") < file.iter().position(|t| t == "Close Project")
    );
    assert!(titles(menu(&bar, "view")).contains(&"Session Panel".to_owned()));
    assert_eq!(
        titles(menu(&bar, "help")).last().map(String::as_str),
        Some("Farmhand Help")
    );
    // It can't add to Croft, Go or Window.
    for id in ["croft", "go", "window"] {
        assert!(
            !titles(menu(&bar, id))
                .iter()
                .any(|t| t.contains("Chat") || t == "Stop"),
            "{id}"
        );
    }
}

#[test]
fn fr_47_items_show_the_keys_from_the_keymap_and_follow_the_commands_state() {
    let bar = build(&ctx());
    let sprout = menu(&bar, "sprout");
    let all = commands(&sprout.items);
    let new_chat = all.iter().find(|c| c.id == "farmhand.newChat").unwrap();
    assert_eq!(new_chat.key.as_deref(), Some("mod+n"));
    // Stop is greyed out while nothing runs, and sits after New Chat by `order`.
    let stop = all.iter().find(|c| c.id == "farmhand.stop").unwrap();
    assert!(!stop.enabled);
    let order: Vec<_> = all.iter().map(|c| c.title.as_str()).collect();
    assert!(order.iter().position(|t| *t == "New Chat") < order.iter().position(|t| *t == "Stop"));
    assert_eq!(
        commands(&menu(&bar, "croft").items)
            .iter()
            .find(|c| c.id == "croft.settings.open")
            .unwrap()
            .key
            .as_deref(),
        Some("mod+,")
    );
    // A toggle shows a check from the sprout's state.
    let panel = commands(&menu(&bar, "view").items)
        .into_iter()
        .find(|c| c.id == "farmhand.toggleSessionPanel")
        .unwrap()
        .checked;
    assert_eq!(panel, Some(true));
}

#[test]
fn fr_69_a_toggle_the_sprout_checked_shows_a_check() {
    let mut context = ctx();
    context.on.clear();
    let panel = |context: &Context| {
        commands(&menu(&build(context), "view").items)
            .into_iter()
            .find(|c| c.id == "farmhand.toggleSessionPanel")
            .unwrap()
            .checked
    };
    assert_eq!(panel(&context), Some(false));
    context.focus.as_mut().unwrap().checked = vec!["farmhand.toggleSessionPanel".into()];
    assert_eq!(panel(&context), Some(true));
}

#[test]
fn fr_47_a_switcher_is_a_submenu_with_the_current_item_checked() {
    let bar = build(&ctx());
    let Some(Item::Submenu { title, items }) = menu(&bar, "sprout")
        .items
        .iter()
        .find(|i| matches!(i, Item::Submenu { .. }))
    else {
        panic!("no submenu");
    };
    assert_eq!(title, "Profile");
    let seen: Vec<_> = commands(items)
        .iter()
        .map(|c| (c.title.as_str(), c.checked, c.key.as_deref()))
        .collect();
    assert_eq!(
        seen,
        [
            ("Personal", Some(false), None),
            ("Work", Some(true), Some("ctrl+alt+2"))
        ]
    );
    assert_eq!(commands(items)[1].id, "farmhand.switcher.profile:work");
}

#[test]
fn fr_47_every_sprouts_menu_ends_with_its_settings_and_parts_and_restart_only_when_crashed() {
    let mut context = ctx();
    let tail = |bar: &[Menu]| {
        titles(menu(bar, "sprout"))
            .into_iter()
            .rev()
            .take(3)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        tail(&build(&context)),
        ["Configure Parts…", "Farmhand Settings…", "Work"]
    );
    context.focus.as_mut().unwrap().crashed = true;
    assert_eq!(tail(&build(&context))[0], "Restart Farmhand");
}

#[test]
fn fr_47_go_lists_the_dock_with_a_check_on_the_focused_sprout() {
    let bar = build(&ctx());
    let Some(Item::Submenu { items, .. }) = menu(&bar, "go").items.first() else {
        panic!("no Sprouts submenu")
    };
    let seen: Vec<_> = commands(items)
        .iter()
        .map(|c| (c.id.as_str(), c.checked))
        .collect();
    assert_eq!(
        seen,
        [
            ("croft.sprout.focus:srctool.farmhand", Some(true)),
            ("croft.sprout.focus:srctool.graft", Some(false))
        ]
    );
}

#[test]
fn fr_47_windows_and_linux_have_no_croft_menu_and_fold_its_items_into_file() {
    let bar = build(&Context {
        mac: false,
        ..ctx()
    });
    assert!(bar.iter().all(|m| m.id != "croft"));
    let file = titles(menu(&bar, "file"));
    for title in [
        "Settings…",
        "Sprouts in This Field…",
        "Install a Sprout…",
        "Exit",
    ] {
        assert!(file.contains(&title.to_owned()), "{title}: {file:?}");
    }
    // The bar never grows past one extra menu.
    assert_eq!(bar.len(), 7);
}

#[test]
fn fr_47_the_manifest_contributions_are_read() {
    let read = contributions(&json!({ "menus": [
        { "part": "main", "menu": "file", "command": "a.b", "group": "g", "order": 2 },
        { "part": "main", "menu": "sprout", "switcher": "profile" },
        { "part": "main", "command": "no.menu" }
    ] }));
    assert_eq!(read.len(), 2);
    assert_eq!(read[0].order, 2);
    assert_eq!(read[1].switcher.as_deref(), Some("profile"));
}
