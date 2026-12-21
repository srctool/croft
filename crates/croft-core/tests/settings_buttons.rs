// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The buttons sprouts put on the Settings page (srctool/croft#210): which entries count, and
//! the status text.

#![allow(clippy::unwrap_used)]

use std::fs;

use croft_core::fields::{FieldSpec, Fields};
use croft_core::paths::Paths;
use croft_core::settings::{Scope, SettingValue, Settings};
use croft_core::settings_buttons::buttons;
use croft_core::sprouts::Sprouts;

const TAIL: &str = r#"
[[contributes.commands]]
id = "test.keeper.download"
part = "main"
title = "Download"

[[contributes.settings]]
kind = "button"
id = "download"
part = "main"
label = "Download ffmpeg"
command = "test.keeper.download"
status = "ffmpegStatus"

[[contributes.settings]]
kind = "button"
id = "plain"
part = "main"
label = "No status"
command = "test.keeper.download"

[[contributes.settings]]
kind = "toggle"
id = "other"
part = "main"
"#;

#[test]
fn fr_11_a_button_is_listed_with_its_status_and_other_kinds_are_not() {
    let root = tempfile::tempdir().unwrap();
    let paths = Paths::under(&root.path().join("croft"));
    let field = Fields::new(paths.clone())
        .create(FieldSpec::blank())
        .unwrap()
        .id;
    let folder = root.path().join("keeper");
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        folder.join("sprout.toml"),
        format!(
            "id = \"test.keeper\"\nname = \"Keeper\"\nversion = \"1.0.0\"\napi = \"^0.7\"\n\
             license = \"Apache-2.0\"\n[[parts]]\nid = \"main\"\nrequired = true\n{TAIL}"
        ),
    )
    .unwrap();
    let sprouts = Sprouts::new(paths.clone());
    // Not on in the field yet: nothing to show.
    sprouts.add_dev(&folder).unwrap();
    assert!(buttons(&paths, &field).is_empty());
    sprouts.enable(&field, "test.keeper").unwrap();

    let found = buttons(&paths, &field);
    let names: Vec<_> = found
        .iter()
        .map(|b| (b.id.as_str(), b.status.clone()))
        .collect();
    assert_eq!(names, [("download", None), ("plain", None)]);
    assert_eq!(found[0].sprout_name, "Keeper");
    assert_eq!(found[0].command, "test.keeper.download");

    // The status is the named setting's value, as text.
    let scope = Scope::SproutInField {
        field: field.clone(),
        sprout: "test.keeper".into(),
    };
    Settings::new(paths.clone())
        .set(
            &scope,
            "ffmpegStatus",
            SettingValue::String("Installed 7.1".into()),
        )
        .unwrap();
    let found = buttons(&paths, &field);
    assert_eq!(found[0].status.as_deref(), Some("Installed 7.1"));
    assert_eq!(found[1].status, None);
}
