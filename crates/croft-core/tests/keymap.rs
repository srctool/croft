// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The keymap (L2-8, FR-46, ADR-50): every command can be bound, conflicts are found, the file
//! is the user's changes on top of a preset.

#![allow(clippy::unwrap_used)]

use croft_core::keymap::{
    Entry, Keymap, KeymapError, Scope, SproutCommands, catalog, is_reserved, normalize,
    switcher_prefix,
};

fn farmhand() -> SproutCommands {
    SproutCommands {
        id: "srctool.farmhand".into(),
        name: "Farmhand".into(),
        commands: vec![(
            "farmhand.newChat".into(),
            "New Chat".into(),
            Some("mod+alt+C".into()),
            None,
        )],
        switchers: vec![("profile".into(), "Profile".into(), Some("mod+alt+P".into()))],
        items: vec![(
            "profile".into(),
            vec![
                ("work".into(), "Work".into()),
                ("home".into(), "Personal".into()),
            ],
        )],
    }
}

fn tend() -> SproutCommands {
    SproutCommands {
        id: "srctool.tend".into(),
        name: "Tend".into(),
        commands: vec![
            (
                "tend.introduce".into(),
                "Introduce Parameter".into(),
                Some("mod+alt+P".into()),
                Some("editor".into()),
            ),
            ("tend.run".into(), "Run".into(), Some("ctrl+r".into()), None),
        ],
        ..SproutCommands::default()
    }
}

fn cat() -> Vec<Entry> {
    catalog(
        "croft",
        &[farmhand(), tend()],
        &["srctool.farmhand".into(), "srctool.tend".into()],
    )
}

fn entry<'a>(cat: &'a [Entry], id: &str) -> &'a Entry {
    cat.iter().find(|e| e.id == id).unwrap()
}

#[test]
fn fr_46_keys_are_written_one_way() {
    assert_eq!(normalize("mod+alt+P").unwrap(), "mod+alt+p");
    assert_eq!(normalize("Shift+Ctrl+Cmd+K").unwrap(), "mod+ctrl+shift+k");
    assert_eq!(normalize("option+esc").unwrap(), "alt+escape");
    for bad in ["", "mod", "mod+k+j", "mod+mod+k", "mod+k mod+s", "mod++"] {
        assert!(
            matches!(normalize(bad), Err(KeymapError::BadKey(..))),
            "{bad}"
        );
    }
}

#[test]
fn fr_46_every_command_can_be_bound() {
    let cat = cat();
    // Croft's own, the sprouts by position and by name, a sprout's commands, and a switcher with
    // its picker, next, previous and one command per item.
    for id in [
        "croft.sprout.focusAt:1",
        "croft.sprout.focusAt:9",
        "croft.sprout.focus:srctool.farmhand",
        "croft.sprout.next",
        "croft.project.quickSwitch",
        "farmhand.newChat",
        "farmhand.switcher.profile",
        "farmhand.switcher.profile.next",
        "farmhand.switcher.profile.previous",
        "farmhand.switcher.profile:work",
        "farmhand.switcher.profile:home",
        "tend.run",
    ] {
        let mut keymap = Keymap::default();
        keymap
            .bind(&cat, id, "ctrl+alt+9", None, false)
            .unwrap_or_else(|e| panic!("{id}: {e}"));
        assert!(
            keymap
                .rows(&cat)
                .iter()
                .find(|r| r.entry.id == id)
                .unwrap()
                .keys
                .iter()
                .any(|k| k.key == "ctrl+alt+9")
        );
    }
    assert_eq!(
        switcher_prefix("srctool.farmhand", "profile"),
        "farmhand.switcher.profile"
    );
    assert_eq!(
        entry(&cat, "farmhand.switcher.profile:work").title,
        "Switch to Work"
    );
    assert_eq!(entry(&cat, "croft.sprout.focusAt:3").keys, ["mod+3"]);
}

#[test]
fn fr_46_a_key_another_command_uses_is_a_conflict_unless_the_scopes_do_not_meet() {
    let cat = cat();
    let mut keymap = Keymap::default();
    // Tend's `mod+alt+p` works only in its editor, Farmhand's in Farmhand: they don't overlap.
    let rows = keymap.rows(&cat);
    assert!(
        rows.iter()
            .flat_map(|r| &r.keys)
            .all(|k| k.conflicts.is_empty()),
        "defaults collide"
    );
    // A host key is everywhere, so it meets every sprout's.
    let err = keymap
        .bind(&cat, "tend.run", "mod+p", None, false)
        .unwrap_err();
    match err {
        KeymapError::Conflict { with, key } => {
            assert_eq!(key, "mod+p");
            assert_eq!(with[0].command, "croft.project.quickSwitch");
        }
        other => panic!("{other}"),
    }
    // Widening a sprout command to anywhere meets the other sprout's key too.
    let err = keymap
        .bind(
            &cat,
            "farmhand.newChat",
            "ctrl+r",
            Some(Scope::Anywhere),
            false,
        )
        .unwrap_err();
    assert!(matches!(err, KeymapError::Conflict { ref with, .. } if with[0].command == "tend.run"));
    // The same key in the same sprout meets.
    assert!(
        keymap
            .bind(
                &cat,
                "farmhand.switcher.profile.next",
                "mod+alt+c",
                None,
                false
            )
            .is_err()
    );
    // Two sprouts' own scopes do not.
    keymap
        .bind(&cat, "tend.run", "mod+alt+c", None, false)
        .unwrap();
}

#[test]
fn fr_46_replace_frees_the_key_for_the_other_command_only() {
    let cat = cat();
    let mut keymap = Keymap::default();
    keymap.bind(&cat, "tend.run", "mod+p", None, true).unwrap();
    let rows = keymap.rows(&cat);
    let quick = rows
        .iter()
        .find(|r| r.entry.id == "croft.project.quickSwitch")
        .unwrap();
    assert!(quick.keys.is_empty(), "{:?}", quick.keys);
    let run = rows.iter().find(|r| r.entry.id == "tend.run").unwrap();
    assert!(run.keys.iter().any(|k| k.key == "mod+p" && k.changed));
    // Other commands keep their keys.
    assert_eq!(
        rows.iter()
            .find(|r| r.entry.id == "croft.sprout.next")
            .unwrap()
            .keys[0]
            .key,
        "mod+alt+]"
    );
}

#[test]
fn fr_46_a_key_the_system_owns_cannot_be_set() {
    let cat = cat();
    let mut keymap = Keymap::default();
    for key in ["mod+q", "Cmd+Tab", "alt+f4"] {
        assert!(
            matches!(
                keymap.bind(&cat, "tend.run", key, None, true),
                Err(KeymapError::Reserved(_))
            ),
            "{key}"
        );
        assert!(is_reserved(key));
    }
    assert!(!is_reserved("mod+k"));
    assert_eq!(keymap, Keymap::default());
}

#[test]
fn fr_46_unbinding_a_default_frees_it_and_a_second_key_can_be_added() {
    let cat = cat();
    let mut keymap = Keymap::default();
    keymap.unbind("croft.sprout.next", "mod+alt+]").unwrap();
    keymap
        .bind(&cat, "croft.sprout.next", "ctrl+alt+j", None, false)
        .unwrap();
    keymap
        .bind(&cat, "croft.sprout.next", "ctrl+alt+k", None, false)
        .unwrap();
    let keys: Vec<_> = keymap
        .rows(&cat)
        .into_iter()
        .find(|r| r.entry.id == "croft.sprout.next")
        .unwrap()
        .keys
        .into_iter()
        .map(|k| k.key)
        .collect();
    assert_eq!(keys, ["ctrl+alt+j", "ctrl+alt+k"]);
    // The freed key is free for another command.
    keymap
        .bind(&cat, "tend.run", "mod+alt+]", None, false)
        .unwrap();
}

#[test]
fn fr_46_a_key_for_an_item_that_is_gone_stays_marked_missing_and_returns_with_the_item() {
    let mut keymap = Keymap::default();
    keymap
        .bind(
            &cat(),
            "farmhand.switcher.profile:work",
            "ctrl+alt+2",
            None,
            false,
        )
        .unwrap();
    let mut gone = farmhand();
    gone.items.clear();
    let without = catalog("croft", &[gone, tend()], &[]);
    let rows = keymap.rows(&without);
    let row = rows
        .iter()
        .find(|r| r.entry.id == "farmhand.switcher.profile:work")
        .unwrap();
    assert!(row.missing);
    assert_eq!(row.keys[0].key, "ctrl+alt+2");
    let back = keymap.rows(&cat());
    assert!(
        !back
            .iter()
            .find(|r| r.entry.id == "farmhand.switcher.profile:work")
            .unwrap()
            .missing
    );
}

#[test]
fn fr_46_a_preset_sets_the_defaults_and_the_users_changes_sit_on_top() {
    let sprouts = [tend()];
    let jetbrains = catalog("jetbrains", &sprouts, &[]);
    assert_eq!(
        entry(&jetbrains, "croft.palette.open").keys,
        ["mod+shift+a"]
    );
    assert_eq!(
        entry(&catalog("croft", &sprouts, &[]), "croft.palette.open").keys,
        ["mod+shift+p"]
    );
    let mut keymap = Keymap::default();
    keymap.set_preset("jetbrains").unwrap();
    keymap
        .bind(&jetbrains, "croft.palette.open", "mod+k", None, false)
        .unwrap();
    let row = keymap
        .rows(&jetbrains)
        .into_iter()
        .find(|r| r.entry.id == "croft.palette.open")
        .unwrap();
    assert_eq!(
        row.keys.iter().map(|k| k.key.as_str()).collect::<Vec<_>>(),
        ["mod+shift+a", "mod+k"]
    );
    assert!(matches!(
        keymap.set_preset("emacs"),
        Err(KeymapError::UnknownPreset(_))
    ));
}

#[test]
fn fr_46_the_file_is_toml_in_the_field_and_a_default_keymap_leaves_none() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("keymap.toml");
    let cat = cat();
    let mut keymap = Keymap::default();
    keymap.save(&path).unwrap();
    assert!(!path.exists());
    keymap.set_preset("jetbrains").unwrap();
    keymap
        .bind(
            &cat,
            "farmhand.switcher.profile:work",
            "ctrl+alt+2",
            Some(Scope::Anywhere),
            false,
        )
        .unwrap();
    keymap.unbind("croft.sprout.last", "mod+alt+;").unwrap();
    keymap.save(&path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("preset = \"jetbrains\""), "{text}");
    assert!(
        text.contains("command = \"farmhand.switcher.profile:work\""),
        "{text}"
    );
    assert!(text.contains("scope = \"anywhere\""), "{text}");
    assert_eq!(Keymap::load(&path).unwrap(), keymap);
    // What a person writes by hand is read too, whatever the case of the key.
    std::fs::write(&path, "preset = \"vscode\"\n[[bind]]\ncommand = \"tend.run\"\nkey = \"Mod+Alt+R\"\n[[unbind]]\nkey = \"mod+alt+[\"\n").unwrap();
    let loaded = Keymap::load(&path).unwrap();
    assert_eq!(loaded.binds[0].key, "mod+alt+r");
    assert_eq!(loaded.unbinds[0].command, None);
    std::fs::write(&path, "preset = \"emacs\"\n").unwrap();
    assert!(matches!(
        Keymap::load(&path),
        Err(KeymapError::UnknownPreset(_))
    ));
    std::fs::write(&path, "[[bind]]\nkey = 3\n").unwrap();
    assert_eq!(
        Keymap::load(&path).unwrap_err().code(),
        "croft-keymap-load-badFile"
    );
}

#[test]
fn fr_46_reset_goes_back_to_the_preset_for_one_command_one_sprout_or_all() {
    let cat = cat();
    let mut keymap = Keymap::default();
    keymap
        .bind(&cat, "tend.run", "ctrl+alt+r", None, false)
        .unwrap();
    keymap
        .bind(&cat, "farmhand.newChat", "ctrl+alt+c", None, false)
        .unwrap();
    keymap.unbind("farmhand.newChat", "mod+alt+c").unwrap();
    keymap.reset(|c| c == "tend.run");
    assert_eq!(keymap.binds.len(), 1);
    keymap.reset(|c| c.starts_with("farmhand."));
    assert_eq!(keymap, Keymap::default());
}
