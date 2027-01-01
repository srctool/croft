// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! A sprout's tool windows (FR-68): what `[[contributes.windows]]` declares, with the view it
//! shows resolved to its HTML file. The host makes the window; this only reads the manifest.

use serde_json::Value;

use crate::sprouts::Sprouts;

/// One declared tool window, ready to open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolWindow {
    pub id: String,
    pub title: String,
    /// The sprout's name and version, for what the frame is told.
    pub name: String,
    pub version: String,
    /// The view it shows and that view's HTML file inside the sprout.
    pub view: String,
    pub entry: String,
    pub min_width: Option<u32>,
    pub min_height: Option<u32>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

fn number(item: &Value, key: &str) -> Option<u32> {
    item.get(key)
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
}

/// The tool window `id` the sprout declares in this field, if its view exists.
#[must_use]
pub fn tool_window(sprouts: &Sprouts, field: &str, sprout: &str, id: &str) -> Option<ToolWindow> {
    let installed = sprouts.get(sprout).ok()?;
    let contributes = sprouts.contributions(field, sprout).ok()?;
    let item = contributes
        .get("windows")?
        .as_array()?
        .iter()
        .find(|w| w.get("id").and_then(Value::as_str) == Some(id))?;
    let view = item.get("view")?.as_str()?;
    let entry = contributes
        .get("views")?
        .as_array()?
        .iter()
        .find(|v| v.get("id").and_then(Value::as_str) == Some(view))?
        .get("entry")?
        .as_str()?;
    Some(ToolWindow {
        id: id.to_owned(),
        title: item
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or(&installed.name)
            .to_owned(),
        name: installed.name,
        version: installed.version,
        view: view.to_owned(),
        entry: entry.to_owned(),
        min_width: number(item, "minWidth"),
        min_height: number(item, "minHeight"),
        width: number(item, "width"),
        height: number(item, "height"),
    })
}
