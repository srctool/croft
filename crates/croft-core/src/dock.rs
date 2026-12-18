// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The sprout dock (FR-3, ADR-14, ADR-54): which sprouts get an icon, in which order, and how each
//! field wants the dock. The preferences live in the field's `sprouts.toml`, so duplicating a
//! field copies them with its sprouts.

use std::fs;

use serde_json::Value;
use toml_edit::{Array, Item, Table, value};

use crate::paths::Paths;
use crate::sprouts::{InstalledSprout, Sprouts, SproutsError};

/// An icon is drawn at 18 px; anything larger than this is a mistake.
pub(crate) const ICON_LIMIT: u64 = 64 * 1024;

/// The window edge a docked dock sits at.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DockEdge {
    #[default]
    Left,
    Right,
    Top,
    Bottom,
}

impl DockEdge {
    fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }

    /// Anything unknown in the file is the default.
    fn parse(text: &str) -> Self {
        match text {
            "right" => Self::Right,
            "top" => Self::Top,
            "bottom" => Self::Bottom,
            _ => Self::Left,
        }
    }
}

/// How a field wants its dock.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DockPrefs {
    /// A movable bar instead of the strip at an edge.
    pub floating: bool,
    /// Only a floating dock hides.
    pub auto_hide: bool,
    /// Names beside the icons; collapsed, the rail shows icons only.
    pub expanded: bool,
    /// Sprout ids in the user's order; sprouts not listed come after, by name.
    pub order: Vec<String>,
    /// Where the floating bar is, as fractions of the window's width and height.
    pub position: Option<(f64, f64)>,
    /// Where the strip is while it isn't floating.
    pub edge: DockEdge,
}

/// One icon of the dock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockItem {
    pub id: String,
    pub name: String,
    pub dev: bool,
    /// The sprout's SVG, or `None` to draw its initial.
    pub icon: Option<String>,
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
                icon: icon(&sprout, &manifest),
                id: sprout.id,
                name: sprout.name,
                dev: sprout.dev,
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
        let flag = |key: &str| dock.get(key).and_then(Item::as_bool).unwrap_or_default();
        let number = |key: &str| {
            let item = dock.get(key)?;
            item.as_float()
                .or_else(|| item.as_integer().map(|n| n as f64))
        };
        Ok(DockPrefs {
            floating: flag("floating"),
            auto_hide: flag("auto_hide"),
            expanded: flag("expanded"),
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
            edge: dock
                .get("edge")
                .and_then(Item::as_str)
                .map(DockEdge::parse)
                .unwrap_or_default(),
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
        dock["floating"] = value(prefs.floating);
        dock["auto_hide"] = value(prefs.auto_hide);
        dock["expanded"] = value(prefs.expanded);
        dock["order"] = value(order);
        dock["edge"] = value(prefs.edge.as_str());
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

/// The manifest's `icon`, if it is an SVG of reasonable size inside the sprout's own folder.
pub(crate) fn icon(sprout: &InstalledSprout, manifest: &Value) -> Option<String> {
    let name = manifest.get("icon")?.as_str()?;
    let root = fs::canonicalize(&sprout.dir).ok()?;
    let path = fs::canonicalize(root.join(name)).ok()?;
    let svg = path.extension().is_some_and(|ext| ext == "svg");
    if !svg || !path.starts_with(&root) || fs::metadata(&path).ok()?.len() > ICON_LIMIT {
        return None;
    }
    fs::read_to_string(path).ok()
}
