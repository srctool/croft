// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The sprout picker (FR-3, ADR-14): which sprouts get an entry, in which order, and where each
//! field keeps the floating sprout button. The preferences live in the field's `sprouts.toml`, so duplicating a
//! field copies them with its sprouts.

use std::fs;

use serde_json::Value;
use toml_edit::{Array, Item, Table, value};

use crate::paths::Paths;
use crate::sprouts::{InstalledSprout, Sprouts, SproutsError};

/// An icon or a tile's art is drawn small; anything larger than this is a mistake.
pub(crate) const ICON_LIMIT: u64 = 64 * 1024;

/// How a field wants its sprout button and picker (FR-3).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DockPrefs {
    /// Sprout ids in the user's order; sprouts not listed come after, by name.
    pub order: Vec<String>,
    /// Where the button rests, as fractions of the window's width and height.
    pub position: Option<(f64, f64)>,
}

/// One icon of the dock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockItem {
    pub id: String,
    pub name: String,
    pub dev: bool,
    /// The sprout's SVG, or `None` to draw its initial.
    pub icon: Option<String>,
    /// The color art for the sprout's tile, if it has any.
    pub icon_art: Option<String>,
    /// Whether it works only while a project is open (`[field] needsProject`).
    pub needs_project: bool,
}

#[derive(Debug, Clone)]
pub struct Dock {
    paths: Paths,
    sprouts: Sprouts,
}

impl Dock {
    #[must_use]
    pub fn new(paths: Paths) -> Self {
        Self {
            sprouts: Sprouts::new(paths.clone()),
            paths,
        }
    }

    /// The field's sprouts that have a workbench, in the field's order.
    ///
    /// # Errors
    ///
    /// A field or sprout file that can't be read.
    pub fn items(&self, field: &str) -> Result<Vec<DockItem>, SproutsError> {
        let enabled = self.sprouts.enabled_in(field)?;
        let order = self.prefs(field)?.order;
        let mut items = Vec::new();
        // `list` is already by name, and the sort below is stable.
        for sprout in self.sprouts.list()? {
            if !enabled.iter().any(|on| on.id == sprout.id) {
                continue;
            }
            let manifest = self.sprouts.manifest(&sprout)?;
            if !self.has_workbench(field, &sprout.id, &manifest)? {
                continue;
            }
            items.push(DockItem {
                icon: svg_of(&sprout, &manifest, "icon"),
                icon_art: svg_of(&sprout, &manifest, "icon_art"),
                id: sprout.id,
                name: sprout.name,
                dev: sprout.dev,
                needs_project: needs_project(&manifest),
            });
        }
        items.sort_by_key(|item| {
            order
                .iter()
                .position(|id| *id == item.id)
                .unwrap_or(order.len())
        });
        Ok(items)
    }

    /// A sprout without `[workbench]` that offers companions with the parts that are on lives on
    /// the companion rail only (ADR-54).
    fn has_workbench(&self, field: &str, id: &str, manifest: &Value) -> Result<bool, SproutsError> {
        if manifest.get("workbench").is_some() {
            return Ok(true);
        }
        let contributes = self.sprouts.contributions(field, id)?;
        Ok(contributes
            .get("companions")
            .and_then(Value::as_array)
            .is_none_or(Vec::is_empty))
    }

    /// # Errors
    ///
    /// A field file that can't be read.
    pub fn prefs(&self, field: &str) -> Result<DockPrefs, SproutsError> {
        let doc = self.sprouts.field_doc(field)?;
        let Some(dock) = doc.get("dock").and_then(Item::as_table) else {
            return Ok(DockPrefs::default());
        };
        let number = |key: &str| {
            let item = dock.get(key)?;
            item.as_float()
                .or_else(|| item.as_integer().map(|n| n as f64))
        };
        Ok(DockPrefs {
            order: dock
                .get("order")
                .and_then(Item::as_array)
                .map(|order| {
                    order
                        .iter()
                        .filter_map(|id| id.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default(),
            position: number("x").zip(number("y")),
        })
    }

    /// # Errors
    ///
    /// A field that doesn't exist, or a file that can't be written.
    pub fn set_prefs(&self, field: &str, prefs: &DockPrefs) -> Result<(), SproutsError> {
        let mut doc = self.sprouts.field_doc(field)?;
        let mut order = Array::new();
        for id in &prefs.order {
            order.push(id.as_str());
        }
        let mut dock = Table::new();
        dock["order"] = value(order);
        if let Some((x, y)) = prefs.position
            && x.is_finite()
            && y.is_finite()
        {
            dock["x"] = value(x.clamp(0.0, 1.0));
            dock["y"] = value(y.clamp(0.0, 1.0));
        }
        doc.insert("dock", Item::Table(dock));
        // A field that was deleted while its window was open must not come back.
        if !self.paths.field_dir(field)?.is_dir() {
            return Ok(());
        }
        self.sprouts.write_field_doc(field, &doc)
    }
}

/// The file the manifest names at `key`, if it is an SVG of reasonable size inside the sprout's
/// own folder.
pub(crate) fn svg_of(sprout: &InstalledSprout, manifest: &Value, key: &str) -> Option<String> {
    let name = manifest.get(key)?.as_str()?;
    let root = fs::canonicalize(&sprout.dir).ok()?;
    let path = fs::canonicalize(root.join(name)).ok()?;
    let svg = path.extension().is_some_and(|ext| ext == "svg");
    if !svg || !path.starts_with(&root) || fs::metadata(&path).ok()?.len() > ICON_LIMIT {
        return None;
    }
    fs::read_to_string(path).ok()
}

/// Whether a sprout works only while a project is open: `[field] needsProject` in its manifest,
/// else the older `[field] modes` (a list with `general` in it means it needs none), else yes.
/// Every sprout is offered in every field; this is what decides what it shows with no project.
#[must_use]
pub fn needs_project(manifest: &Value) -> bool {
    let field = manifest.get("field");
    if let Some(needs) = field
        .and_then(|f| f.get("needsProject"))
        .and_then(Value::as_bool)
    {
        return needs;
    }
    !field
        .and_then(|f| f.get("modes"))
        .and_then(Value::as_array)
        .is_some_and(|modes| modes.iter().any(|m| m.as_str() == Some("general")))
}
