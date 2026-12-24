// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Which sprout views are live, hidden or frozen (FR-5, FR-27, ADR-25; Performance › What's
//! allowed to run).
//!
//! This is policy only: it holds no view. The shell owns the frames, asks which one to freeze
//! next, calls `saveState`, and reports what happened. A view whose state couldn't be saved is
//! never frozen.

use std::collections::HashMap;

use serde_json::Value;

use crate::projects::StateScope;
use crate::sprouts::{Sprouts, SproutsError};

/// What a view without a declaration is expected to use until it's measured.
pub const DEFAULT_VIEW_MB: u32 = 50;

/// Where a view sits in the sprout's workbench.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Area {
    Side,
    Main,
    Bottom,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    pub id: String,
    /// The view's HTML file inside the sprout.
    pub entry: String,
    pub area: Area,
}

/// A named arrangement of a sprout's views (ADR-68): which view is in which area.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    pub id: String,
    pub title: String,
    /// The views the layout shows and where; a view that isn't listed is hidden.
    pub views: Vec<(Area, String)>,
}

/// What to show when a sprout is focused, from its manifest and the parts that are on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workbench {
    pub sprout: String,
    pub name: String,
    pub version: String,
    pub scope: StateScope,
    /// Keeps working while hidden, so it's never frozen.
    pub keep_alive: bool,
    pub expected_mb: u32,
    /// A part that is on asks to show video in a picture-in-picture window (`ui.pictureInPicture`).
    pub picture_in_picture: bool,
    pub views: Vec<View>,
    /// `contributes.workbench.layouts` of the parts that are on; the first is the default.
    pub layouts: Vec<Layout>,
}

/// `"80MB"`, `"1.5 GB"` or `"500KB"` in whole megabytes, rounded up.
fn megabytes(size: &str) -> Option<u32> {
    let size = size.trim();
    let split = size.find(|c: char| c.is_ascii_alphabetic())?;
    let number: f64 = size[..split].trim().parse().ok()?;
    let mb = match &size[split..] {
        "KB" => number / 1024.0,
        "MB" => number,
        "GB" => number * 1024.0,
        _ => return None,
    };
    // The cast saturates, and a negative number can't pass the manifest's pattern.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let whole = mb.ceil() as u32;
    Some(whole)
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn area_named(name: &str) -> Option<Area> {
    match name {
        "side" => Some(Area::Side),
        "main" => Some(Area::Main),
        "bottom" => Some(Area::Bottom),
        _ => None,
    }
}

/// The workbench of a sprout that is on in a field.
///
/// # Errors
///
/// A sprout that isn't installed or on in the field, or files that can't be read.
pub fn workbench(sprouts: &Sprouts, field: &str, id: &str) -> Result<Workbench, SproutsError> {
    let sprout = sprouts.get(id)?;
    let manifest = sprouts.manifest(&sprout)?;
    let contributes = sprouts.contributions(field, id)?;
    let on: Vec<String> = sprouts
        .enabled_in(field)?
        .into_iter()
        .find(|enabled| enabled.id == id)
        .map(|enabled| enabled.parts)
        .unwrap_or_default();

    let layout: Vec<(Area, &str)> = manifest
        .pointer("/workbench/layout")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter_map(|entry| entry.split_once(':'))
        .filter_map(|(area, view)| Some((area_named(area)?, view)))
        .collect();
    let views: Vec<View> = contributes
        .get("views")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|view| {
            let id = text(view, "id")?;
            let area = layout
                .iter()
                .find(|(_, placed)| *placed == id)
                .map(|(area, _)| *area)
                .or_else(|| text(view, "area").and_then(area_named))
                .unwrap_or(Area::Main);
            Some(View {
                id: id.to_owned(),
                entry: text(view, "entry")?.to_owned(),
                area,
            })
        })
        .collect();

    let declared: Vec<u32> = manifest
        .get("parts")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|part| text(part, "id").is_some_and(|id| on.iter().any(|p| p == id)))
        .filter_map(|part| part.pointer("/memory/views").and_then(Value::as_str))
        .filter_map(megabytes)
        .collect();
    let expected_mb = if declared.is_empty() {
        let count = u32::try_from(views.len().max(1)).unwrap_or(u32::MAX);
        DEFAULT_VIEW_MB.saturating_mul(count)
    } else {
        declared.into_iter().fold(0, u32::saturating_add)
    };

    Ok(Workbench {
        sprout: sprout.id,
        name: sprout.name,
        version: sprout.version,
        // `window` state has no store of its own yet; it follows the field, not the project.
        scope: match manifest.pointer("/scope/state").and_then(Value::as_str) {
            Some("field" | "window") => StateScope::Field,
            _ => StateScope::Project,
        },
        keep_alive: manifest
            .pointer("/sidecar/keepAlive")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        expected_mb,
        picture_in_picture: sprouts
            .permissions(field, id)?
            .iter()
            .any(|(_, permissions)| {
                permissions
                    .pointer("/ui/pictureInPicture")
                    .and_then(Value::as_bool)
                    == Some(true)
            }),
        views,
        layouts: layouts(&manifest, &on),
    })
}

/// The layouts of the parts that are on, in the order the manifest lists them. An entry that
/// doesn't read as `area:view` is skipped.
fn layouts(manifest: &Value, on: &[String]) -> Vec<Layout> {
    manifest
        .pointer("/contributes/workbench/layouts")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|layout| text(layout, "part").is_some_and(|part| on.iter().any(|p| p == part)))
        .filter_map(|layout| {
            Some(Layout {
                id: text(layout, "id")?.to_owned(),
                title: text(layout, "title")?.to_owned(),
                views: layout
                    .get("views")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .filter_map(|entry| entry.split_once(':'))
                    .filter_map(|(area, view)| Some((area_named(area)?, view.to_owned())))
                    .collect(),
            })
        })
        .collect()
}

/// Which part of a sprout's views an instance is: its workbench, or one of its companions
/// (ADR-52). Each is shown, hidden and frozen on its own, so a hidden companion can be reclaimed
/// while its sprout's workbench stays live, and the reverse.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub enum Surface {
    #[default]
    Workbench,
    /// The companion's id inside its sprout.
    Companion(String),
}

/// One surface of one sprout in one window. A sprout whose state follows the project has one per
/// project, so views that can't be frozen stay with the project they were made for.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Instance {
    pub window: String,
    pub sprout: String,
    /// `None` for state that follows the field, or when no project is open.
    pub project: Option<String>,
    pub surface: Surface,
}

impl Surface {
    /// The name a surface's saved state is kept under: the sprout's own for the workbench, and
    /// `<sprout>#companion/<id>` for a companion (`#` can't be in a sprout id).
    #[must_use]
    pub fn state_key(&self, sprout: &str) -> String {
        match self {
            Self::Workbench => sprout.to_owned(),
            Self::Companion(id) => format!("{sprout}#companion/{id}"),
        }
    }
}

impl Instance {
    fn is_workbench(&self) -> bool {
        self.surface == Surface::Workbench
    }
}

/// What the instance was before it got the focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Was {
    New,
    Live,
    Frozen,
}

/// Why an instance stays live although it isn't focused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    /// The sprout has no `saveState`: it's always live.
    NoHooks,
    /// `saveState` failed; freezing is tried again after it was focused once more.
    SaveFailed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveState {
    Active,
    Hidden,
    Frozen,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub instance: Instance,
    pub state: LiveState,
    pub mb: u32,
    pub kept: Option<Kept>,
    pub keep_alive: bool,
}

#[derive(Debug)]
struct Entry {
    state: LiveState,
    mb: u32,
    keep_alive: bool,
    kept: Option<Kept>,
    used: u64,
}

/// The live memory budget over every window's instances.
#[derive(Debug, Default)]
pub struct Lifecycle {
    entries: HashMap<Instance, Entry>,
    measured: HashMap<String, u32>,
    clock: u64,
}

impl Lifecycle {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Gives an instance the focus of its window. Call it before the view is made, so the
    /// budget counts what is about to be opened.
    pub fn focus(&mut self, instance: Instance, expected_mb: u32, keep_alive: bool) -> Was {
        // Focusing a workbench hides the other workbench, not the companion beside it, and the
        // other way round: each kind of surface has one shown at a time.
        self.hide_shown(&instance.window, instance.is_workbench());
        self.clock += 1;
        let mb = self
            .measured
            .get(&instance.sprout)
            .copied()
            .unwrap_or(expected_mb);
        let used = self.clock;
        let was = match self.entries.get(&instance).map(|entry| entry.state) {
            None => Was::New,
            Some(LiveState::Frozen) => Was::Frozen,
            Some(_) => Was::Live,
        };
        let kept = self
            .entries
            .get(&instance)
            .and_then(|entry| entry.kept)
            .filter(|kept| *kept == Kept::NoHooks);
        self.entries.insert(
            instance,
            Entry {
                state: LiveState::Active,
                mb,
                keep_alive,
                kept,
                used,
            },
        );
        was
    }

    /// No sprout has the window's focus: the workbench that had it is hidden. A companion that
    /// is shown stays shown.
    pub fn blur(&mut self, window: &str) {
        self.hide_shown(window, true);
    }

    /// No companion is shown in the window (collapsed, or none beside the focused sprout).
    pub fn blur_companions(&mut self, window: &str) {
        self.hide_shown(window, false);
    }

    fn hide_shown(&mut self, window: &str, workbench: bool) {
        for (instance, entry) in &mut self.entries {
            if instance.window == window
                && instance.is_workbench() == workbench
                && entry.state == LiveState::Active
            {
                entry.state = LiveState::Hidden;
            }
        }
    }

    /// What all live views are expected to use.
    #[must_use]
    pub fn live_mb(&self) -> u64 {
        self.entries
            .values()
            .filter(|entry| entry.state != LiveState::Frozen)
            .map(|entry| u64::from(entry.mb))
            .sum()
    }

    /// Whether any surface of the sprout, in any window, has views loaded (not frozen).
    #[must_use]
    pub fn has_live(&self, sprout: &str) -> bool {
        self.entries
            .iter()
            .any(|(instance, entry)| instance.sprout == sprout && entry.state != LiveState::Frozen)
    }

    /// The sprouts that have views loaded in any window.
    #[must_use]
    pub fn live_sprouts(&self) -> Vec<String> {
        let mut sprouts: Vec<String> = self
            .entries
            .iter()
            .filter(|(_, entry)| entry.state != LiveState::Frozen)
            .map(|(instance, _)| instance.sprout.clone())
            .collect();
        sprouts.sort();
        sprouts.dedup();
        sprouts
    }

    /// The instance of this window to freeze next: the least recently used hidden one, while
    /// the live views don't fit the budget. Never a focused one.
    #[must_use]
    pub fn next_freeze(&self, window: &str, budget_mb: u64) -> Option<Instance> {
        if self.live_mb() <= budget_mb {
            return None;
        }
        self.entries
            .iter()
            .filter(|(instance, entry)| {
                instance.window == window
                    && entry.state == LiveState::Hidden
                    && !entry.keep_alive
                    && entry.kept.is_none()
            })
            .min_by_key(|(_, entry)| entry.used)
            .map(|(instance, _)| instance.clone())
    }

    /// The view was saved and unloaded.
    pub fn freeze(&mut self, instance: &Instance) {
        if let Some(entry) = self.entries.get_mut(instance)
            && entry.state == LiveState::Hidden
        {
            entry.state = LiveState::Frozen;
        }
    }

    /// The view couldn't be saved, so it stays.
    pub fn keep(&mut self, instance: &Instance, why: Kept) {
        if let Some(entry) = self.entries.get_mut(instance) {
            entry.kept = Some(why);
        }
    }

    /// What a sprout was seen to use replaces what it declares.
    pub fn measured(&mut self, sprout: &str, mb: u32) {
        self.measured.insert(sprout.to_owned(), mb);
        for (instance, entry) in &mut self.entries {
            if instance.sprout == sprout {
                entry.mb = mb;
            }
        }
    }

    pub fn close(&mut self, instance: &Instance) {
        self.entries.remove(instance);
    }

    pub fn close_window(&mut self, window: &str) {
        self.entries.retain(|instance, _| instance.window != window);
    }

    /// The sprout was turned off, updated or removed.
    pub fn forget(&mut self, sprout: &str) {
        self.entries.retain(|instance, _| instance.sprout != sprout);
        self.measured.remove(sprout);
    }

    /// The window's instances, most recently used first.
    #[must_use]
    pub fn rows(&self, window: &str) -> Vec<Row> {
        let mut found: Vec<(&Instance, &Entry)> = self
            .entries
            .iter()
            .filter(|(instance, _)| instance.window == window)
            .collect();
        found.sort_by_key(|(_, entry)| std::cmp::Reverse(entry.used));
        found
            .into_iter()
            .map(|(instance, entry)| Row {
                instance: instance.clone(),
                state: entry.state,
                mb: entry.mb,
                kept: entry.kept,
                keep_alive: entry.keep_alive,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(sprout: &str) -> Instance {
        Instance {
            window: "main".into(),
            sprout: sprout.into(),
            project: None,
            surface: Surface::Workbench,
        }
    }

    fn companion(sprout: &str, id: &str) -> Instance {
        Instance {
            surface: Surface::Companion(id.into()),
            ..at(sprout)
        }
    }

    struct Case {
        name: &'static str,
        budget: u64,
        /// Focused in this order; the last one has the focus: (sprout, MB, keepAlive).
        opened: &'static [(&'static str, u32, bool)],
        /// What `saveState` does for these; the others save fine.
        refuses: &'static [(&'static str, Kept)],
        frozen: &'static [&'static str],
    }

    #[test]
    fn fr27_the_freeze_order_follows_the_budget() {
        const AB: &[(&str, u32, bool)] = &[("a", 100, false), ("b", 100, false), ("c", 100, false)];
        let cases = [
            Case {
                name: "everything fits",
                budget: 300,
                opened: AB,
                refuses: &[],
                frozen: &[],
            },
            Case {
                name: "the least recently used goes first",
                budget: 250,
                opened: AB,
                refuses: &[],
                frozen: &["a"],
            },
            Case {
                name: "as many as it takes, oldest first",
                budget: 100,
                opened: AB,
                refuses: &[],
                frozen: &["a", "b"],
            },
            Case {
                name: "never the focused one, even alone over budget",
                budget: 10,
                opened: &[("a", 100, false)],
                refuses: &[],
                frozen: &[],
            },
            Case {
                name: "a view without hooks is always live",
                budget: 200,
                opened: AB,
                refuses: &[("a", Kept::NoHooks)],
                frozen: &["b"],
            },
            Case {
                name: "a failing saveState keeps the view live",
                budget: 200,
                opened: AB,
                refuses: &[("a", Kept::SaveFailed)],
                frozen: &["b"],
            },
            Case {
                name: "keepAlive is never frozen",
                budget: 100,
                opened: &[("a", 100, true), ("b", 100, false), ("c", 100, false)],
                refuses: &[],
                frozen: &["b"],
            },
            Case {
                name: "one big view makes room for itself",
                budget: 600,
                opened: &[("a", 200, false), ("b", 200, false), ("c", 500, false)],
                refuses: &[],
                frozen: &["a", "b"],
            },
        ];
        for case in cases {
            let mut lifecycle = Lifecycle::new();
            for (sprout, mb, keep_alive) in case.opened {
                lifecycle.focus(at(sprout), *mb, *keep_alive);
            }
            let mut frozen = Vec::new();
            while let Some(next) = lifecycle.next_freeze("main", case.budget) {
                match case.refuses.iter().find(|(s, _)| *s == next.sprout) {
                    Some((_, why)) => lifecycle.keep(&next, *why),
                    None => {
                        lifecycle.freeze(&next);
                        frozen.push(next.sprout.clone());
                    }
                }
            }
            assert_eq!(frozen, case.frozen, "{}", case.name);
        }
    }

    #[test]
    fn fr27_a_failing_save_is_tried_again_after_the_view_was_used() {
        let mut lifecycle = Lifecycle::new();
        lifecycle.focus(at("a"), 100, false);
        lifecycle.focus(at("b"), 100, false);
        lifecycle.keep(&at("a"), Kept::SaveFailed);
        assert_eq!(lifecycle.next_freeze("main", 100), None);
        lifecycle.focus(at("a"), 100, false);
        lifecycle.focus(at("b"), 100, false);
        assert_eq!(lifecycle.next_freeze("main", 100), Some(at("a")));
        // Without hooks there's nothing to try again.
        lifecycle.keep(&at("a"), Kept::NoHooks);
        lifecycle.focus(at("a"), 100, false);
        lifecycle.focus(at("b"), 100, false);
        assert_eq!(lifecycle.next_freeze("main", 100), None);
    }

    #[test]
    fn fr5_focus_says_whether_the_view_has_to_be_made() {
        let mut lifecycle = Lifecycle::new();
        assert_eq!(lifecycle.focus(at("a"), 100, false), Was::New);
        assert_eq!(lifecycle.focus(at("b"), 100, false), Was::New);
        assert_eq!(lifecycle.focus(at("a"), 100, false), Was::Live);
        lifecycle.freeze(&at("b"));
        assert_eq!(lifecycle.focus(at("b"), 100, false), Was::Frozen);
        // The focused one can't be frozen by name either.
        lifecycle.freeze(&at("b"));
        assert_eq!(lifecycle.rows("main")[0].state, LiveState::Active);
    }

    #[test]
    fn fr27_other_windows_count_but_are_not_frozen_from_here() {
        let mut lifecycle = Lifecycle::new();
        let other = Instance {
            window: "window-1".into(),
            ..at("a")
        };
        lifecycle.focus(other.clone(), 400, false);
        lifecycle.blur("window-1");
        lifecycle.focus(at("b"), 100, false);
        assert_eq!(lifecycle.live_mb(), 500);
        assert_eq!(lifecycle.next_freeze("main", 300), None);
        assert_eq!(lifecycle.next_freeze("window-1", 300), Some(other));
        lifecycle.close_window("window-1");
        assert_eq!(lifecycle.live_mb(), 100);
    }

    #[test]
    fn fr27_what_was_measured_replaces_the_declaration() {
        let mut lifecycle = Lifecycle::new();
        lifecycle.focus(at("a"), 50, false);
        lifecycle.measured("a", 120);
        assert_eq!(lifecycle.live_mb(), 120);
        lifecycle.forget("a");
        assert_eq!(lifecycle.live_mb(), 0);
        lifecycle.focus(at("a"), 50, false);
        assert_eq!(lifecycle.live_mb(), 50);
    }

    #[test]
    fn fr27_sizes_from_the_manifest_are_read_in_megabytes() {
        for (size, mb) in [
            ("80MB", Some(80)),
            ("1.5 GB", Some(1536)),
            ("512KB", Some(1)),
            ("0MB", Some(0)),
            ("a lot", None),
        ] {
            assert_eq!(megabytes(size), mb, "{size}");
        }
    }

    #[test]
    fn fr27_a_hidden_companion_freezes_while_its_workbench_stays_live_and_the_reverse() {
        let mut lifecycle = Lifecycle::new();
        lifecycle.focus(companion("graft", "changes"), 100, false);
        lifecycle.focus(at("graft"), 100, false);
        // Focusing the workbench left the shown companion shown: both are live, neither hidden.
        assert_eq!(lifecycle.next_freeze("main", 150), None);
        // The companion is replaced (collapsed): it is hidden, and over budget it goes first.
        lifecycle.blur_companions("main");
        assert_eq!(
            lifecycle.next_freeze("main", 150),
            Some(companion("graft", "changes"))
        );
        lifecycle.freeze(&companion("graft", "changes"));
        assert_eq!(lifecycle.live_mb(), 100);
        // Beside another sprout's workbench the companion is shown again and the old workbench
        // is what is hidden and reclaimed.
        lifecycle.focus(at("tend"), 100, false);
        lifecycle.focus(companion("graft", "changes"), 100, false);
        assert_eq!(lifecycle.next_freeze("main", 300), None, "all three fit");
        assert_eq!(lifecycle.next_freeze("main", 250), Some(at("graft")));
    }

    #[test]
    fn fr27_keeping_one_surface_does_not_keep_the_other() {
        let mut lifecycle = Lifecycle::new();
        lifecycle.focus(companion("graft", "changes"), 100, false);
        lifecycle.focus(at("graft"), 100, false);
        lifecycle.blur("main");
        lifecycle.blur_companions("main");
        lifecycle.keep(&at("graft"), Kept::NoHooks);
        assert_eq!(
            lifecycle.next_freeze("main", 100),
            Some(companion("graft", "changes"))
        );
    }

    #[test]
    fn fr27_a_sprout_has_live_views_until_it_froze_or_closed() {
        let mut lifecycle = Lifecycle::new();
        assert!(!lifecycle.has_live("a"));
        lifecycle.focus(at("a"), 100, false);
        lifecycle.focus(at("b"), 100, false);
        assert!(lifecycle.has_live("a"), "hidden still counts");
        lifecycle.freeze(&at("a"));
        assert!(!lifecycle.has_live("a"));
        assert!(lifecycle.has_live("b"));
        lifecycle.close_window("main");
        assert!(!lifecycle.has_live("b"));
    }

    #[test]
    fn fr48_a_companions_state_has_its_own_key_beside_its_sprouts() {
        assert_eq!(
            Surface::Workbench.state_key("srctool.graft"),
            "srctool.graft"
        );
        assert_eq!(
            Surface::Companion("changes".into()).state_key("srctool.graft"),
            "srctool.graft#companion/changes"
        );
    }
}
