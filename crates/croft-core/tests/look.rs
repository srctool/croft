// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The icon look (shape and style of sprout tiles), kept in the app's `settings.toml`.

#![allow(clippy::unwrap_used)]

use std::fs;

use croft_core::look::{self, IconLook, IconShape, IconStyle};
use croft_core::paths::Paths;
use croft_core::settings::Settings;

fn world(settings_toml: Option<&str>) -> (tempfile::TempDir, Settings) {
    let root = tempfile::tempdir().unwrap();
    let paths = Paths::under(root.path());
    if let Some(text) = settings_toml {
        let file = paths.settings_file();
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    (root, Settings::new(paths))
}

#[test]
fn fr11_the_icon_look_defaults_to_color_squircles() {
    let (_root, settings) = world(None);
    let look = look::read(&settings).unwrap();
    assert_eq!(look, IconLook::default());
    assert_eq!(look.shape, IconShape::Squircle);
    assert_eq!(look.style, IconStyle::Color);
}

#[test]
fn fr11_every_shape_and_style_is_written_and_read_back() {
    let (_root, settings) = world(None);
    for shape in [IconShape::Squircle, IconShape::Circle, IconShape::Rounded] {
        for style in [IconStyle::Color, IconStyle::Tinted, IconStyle::Mono] {
            let look = IconLook { shape, style };
            look::write(&settings, look).unwrap();
            assert_eq!(look::read(&settings).unwrap(), look);
        }
    }
}

#[test]
fn fr11_a_hand_edited_value_that_means_nothing_falls_back_to_that_default() {
    for bad in ["\"neon\"", "3"] {
        let (_root, settings) = world(Some(&format!(
            "[look]\niconStyle = {bad}\niconShape = \"circle\"\n"
        )));
        let look = look::read(&settings).unwrap();
        assert_eq!(look.style, IconStyle::Color, "{bad}");
        assert_eq!(look.shape, IconShape::Circle, "{bad}");
    }
}
