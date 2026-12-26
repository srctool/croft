// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Croft's own icon follows the look the user chose (Settings › Appearance). Nine pictures are
//! built in, made by `scripts/app-icons.py`. The bundle's icon is not changed: this lasts while
//! Croft runs, so it is applied at every start.

use croft_core::look::{IconLook, IconShape, IconStyle};
use tauri::AppHandle;

use crate::look_cmd;

macro_rules! built_in {
    ($name:literal) => {
        include_bytes!(concat!("../icons/appearance/", $name, ".png"))
    };
}

fn png(look: IconLook) -> &'static [u8] {
    use IconShape::{Circle, Rounded, Squircle};
    use IconStyle::{Color, Mono, Tinted};
    match (look.shape, look.style) {
        (Squircle, Color) => built_in!("squircle-color"),
        (Squircle, Tinted) => built_in!("squircle-tinted"),
        (Squircle, Mono) => built_in!("squircle-mono"),
        (Circle, Color) => built_in!("circle-color"),
        (Circle, Tinted) => built_in!("circle-tinted"),
        (Circle, Mono) => built_in!("circle-mono"),
        (Rounded, Color) => built_in!("rounded-color"),
        (Rounded, Tinted) => built_in!("rounded-tinted"),
        (Rounded, Mono) => built_in!("rounded-mono"),
    }
}

/// Shows the stored look: at start and for each new window.
pub fn refresh(app: &AppHandle) {
    apply(app, look_cmd::current(app));
}

/// A failure is logged and never stops Croft: the icon is decoration.
pub fn apply(app: &AppHandle, look: IconLook) {
    let bytes = png(look);
    #[cfg(target_os = "macos")]
    {
        let done = app.run_on_main_thread(move || {
            if let Err(e) = croft_dock_icon::set(bytes) {
                tracing::warn!("couldn't set the Dock icon: {e}");
            }
        });
        if let Err(e) = done {
            tracing::warn!("couldn't set the Dock icon: {e}");
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        use tauri::Manager as _;
        let image = match tauri::image::Image::from_bytes(bytes) {
            Ok(image) => image,
            Err(e) => return tracing::warn!("couldn't read the app icon: {e}"),
        };
        for window in app.webview_windows().into_values() {
            if let Err(e) = window.set_icon(image.clone()) {
                tracing::warn!("couldn't set the window icon: {e}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nine_app_icons_are_distinct_512px_pngs() {
        let mut seen = std::collections::HashSet::new();
        for shape in [IconShape::Squircle, IconShape::Circle, IconShape::Rounded] {
            for style in [IconStyle::Color, IconStyle::Tinted, IconStyle::Mono] {
                let bytes = png(IconLook { shape, style });
                assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "{shape:?} {style:?}");
                assert_eq!(&bytes[12..16], b"IHDR");
                let side = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().expect("4"));
                assert_eq!((side(16), side(20)), (512, 512), "{shape:?} {style:?}");
                assert!(seen.insert(bytes), "{shape:?} {style:?} repeats another");
            }
        }
    }
}
