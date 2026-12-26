// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The settings of more kinds on the Settings page (srctool/croft#252): defaults, saved values,
//! and what a value must be to be saved.

#![allow(clippy::unwrap_used)]

use std::fs;

use croft_core::fields::{FieldSpec, Fields};
use croft_core::paths::Paths;
use croft_core::settings_items::{ItemValue, Kind, SetError, default_for, items, set};
use croft_core::sprouts::Sprouts;
use serde_json::json;

const TAIL: &str = r#"
[[contributes.settings]]
part = "main"
kind = "number"
key = "fontSize"
label = "Font size"
default = 13
min = 8
max = 40
step = 1

[[contributes.settings]]
part = "main"
kind = "choice"
key = "shell"
label = "Shell"
default = "zsh"
options = [{ value = "zsh", label = "zsh" }, { value = "bash", label = "bash" }]

[[contributes.settings]]
part = "main"
kind = "switch"
key = "ligatures"
label = "Ligatures"
default = false

[[contributes.settings]]
part = "main"
kind = "text"
key = "title"
label = "Title"
default = "Tend"

[[contributes.settings]]
part = "main"
kind = "path"
key = "home"
label = "Home"
default = ""
mode = "folder"
"#;

fn world() -> (tempfile::TempDir, Paths, String) {
    let root = tempfile::tempdir().unwrap();
    let paths = Paths::under(&root.path().join("croft"));
    let field = Fields::new(paths.clone())
        .create(FieldSpec::blank())
        .unwrap()
        .id;
    let folder = root.path().join("tend");
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        folder.join("sprout.toml"),
        format!(
            "id = \"test.tend\"\nname = \"Tend\"\nversion = \"1.0.0\"\napi = \"^0.7\"\n\
             license = \"Apache-2.0\"\n[[parts]]\nid = \"main\"\nrequired = true\n{TAIL}"
        ),
    )
    .unwrap();
    let sprouts = Sprouts::new(paths.clone());
    sprouts.add_dev(&folder).unwrap();
    sprouts.enable(&field, "test.tend").unwrap();
    (root, paths, field)
}

#[test]
fn fr_11_settings_of_each_kind_are_listed_with_their_defaults_until_the_user_sets_one() {
    let (_root, paths, field) = world();
    let found = items(&paths, &field);
    let kinds: Vec<_> = found.iter().map(|i| (i.key.as_str(), i.kind)).collect();
    assert_eq!(
        kinds,
        [
            ("fontSize", Kind::Number),
            ("shell", Kind::Choice),
            ("ligatures", Kind::Switch),
            ("title", Kind::Text),
            ("home", Kind::Path),
        ]
    );
    assert_eq!(found[0].value, ItemValue::Number(13.0));
    assert_eq!(
        (found[0].min, found[0].max, found[0].step),
        (Some(8.0), Some(40.0), Some(1.0))
    );
    assert_eq!(found[1].options.len(), 2);
    assert_eq!(found[4].mode.as_deref(), Some("folder"));
    // What settings.get answers for a key nobody set.
    assert_eq!(
        default_for(&paths, &field, "test.tend", "fontSize"),
        Some(json!(13))
    );
    assert_eq!(
        default_for(&paths, &field, "test.tend", "ligatures"),
        Some(json!(false))
    );
    assert_eq!(default_for(&paths, &field, "test.tend", "nope"), None);

    set(
        &paths,
        &field,
        "test.tend",
        "fontSize",
        &ItemValue::Number(16.0),
    )
    .unwrap();
    set(
        &paths,
        &field,
        "test.tend",
        "shell",
        &ItemValue::Text("bash".into()),
    )
    .unwrap();
    let found = items(&paths, &field);
    assert_eq!(found[0].value, ItemValue::Number(16.0));
    assert_eq!(found[0].default, ItemValue::Number(13.0));
    assert_eq!(found[1].value, ItemValue::Text("bash".into()));
}

#[test]
fn fr_11_a_value_that_doesnt_fit_its_setting_is_refused_and_not_saved() {
    let (_root, paths, field) = world();
    let rows: &[(&str, &str, ItemValue)] = &[
        ("number above max", "fontSize", ItemValue::Number(99.0)),
        ("number below min", "fontSize", ItemValue::Number(1.0)),
        (
            "number that isn't finite",
            "fontSize",
            ItemValue::Number(f64::NAN),
        ),
        (
            "number given text",
            "fontSize",
            ItemValue::Text("12".into()),
        ),
        (
            "choice outside its options",
            "shell",
            ItemValue::Text("fish".into()),
        ),
        ("switch given a number", "ligatures", ItemValue::Number(1.0)),
        ("text given a boolean", "title", ItemValue::Bool(true)),
    ];
    for (what, key, value) in rows {
        let result = set(&paths, &field, "test.tend", key, value);
        assert!(matches!(result, Err(SetError::Invalid(_))), "{what}");
    }
    assert!(matches!(
        set(
            &paths,
            &field,
            "test.tend",
            "undeclared",
            &ItemValue::Bool(true)
        ),
        Err(SetError::Unknown)
    ));
    assert_eq!(items(&paths, &field)[0].value, ItemValue::Number(13.0));
}
