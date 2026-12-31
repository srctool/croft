// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Companions and integrations (L2-10, FR-48, ADR-52 to ADR-54). A companion is a view of a sprout
//! that stays at the right edge of the window while the focused sprout changes. The rail lists the
//! companions of a field, and which one is open beside which sprout follows the integrations
//! between sprouts (ADR-53): it opens by itself beside the sprouts it has an available, turned-on
//! integration with, plus its own, and closes beside the others unless the user keeps it open.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use toml_edit::{Item, Table, value};

use crate::providers::split;
use crate::sprouts::{Sprouts, SproutsError};

/// One companion view of a sprout that is on in the field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Companion {
    pub sprout: String,
    pub sprout_name: String,
    pub version: String,
    /// The companion's id inside its sprout.
    pub id: String,
    pub title: String,
    /// The view's HTML file inside the sprout.
    pub entry: String,
    /// The sprout's icon (SVG source) and color tile art, for the rail; `None` draws its initial.
    pub icon: Option<String>,
    pub icon_art: Option<String>,
    /// The companion's own one-colour glyph (SVG source) from `contributes.companions[].icon`,
    /// for the rail; `None` falls back to the sprout's icon, then a generic panel glyph (FR-67).
    pub glyph: Option<String>,
    /// Opens by itself beside its own sprout (the default). `besideSelf = false` in the manifest
    /// keeps it away from the sprout it belongs to: a sprout whose main view already shows what the
    /// companion would, or that has no use for it there.
    pub beside_self: bool,
}

impl Companion {
    /// What the rail, the state and the commands call it: `sprout/id`.
    #[must_use]
    pub fn key(&self) -> String {
        format!("{}/{}", self.sprout, self.id)
    }
}

/// A pair of sprouts joined by an interface (ADR-53).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Integration {
    pub provider: String,
    pub provider_name: String,
    pub partner: String,
    pub partner_name: String,
    pub interface: String,
    /// Turned on for this field (the default); off keeps the pair but the provider treats the
    /// partner as absent.
    pub on: bool,
}

/// How the companion area sits at the right edge.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    Docked,
    /// A thin strip with the sprout's icon; the view pauses.
    Collapsed,
}

/// What a project remembers about its companion (ADR-52: each project remembers it).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CompanionState {
    /// The companion the user opened from the rail, `sprout/id`.
    pub open: Option<String>,
    /// The sprout that was focused when it was opened: it stays open beside that sprout.
    pub opened_on: Option<String>,
    /// Companions the user closed, so they don't open by themselves again.
    pub dismissed: BTreeSet<String>,
    /// Open beside every sprout.
    pub keep_open: bool,
    /// Docked by its own sprout (`companions.dock`): shows beside whichever sprout is focused,
    /// until the sprout, or the user, closes it.
    pub follow: bool,
    pub mode: Mode,
    pub width: Option<u32>,
    /// The last one used, for the toggle key.
    pub last: Option<String>,
}

/// The widest and narrowest the area can be dragged.
pub const WIDTH_LIMITS: (u32, u32) = (200, 800);

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

/// The companions of every sprout that is on in the field, parts that are off excluded. A
/// companion names a `view` of its sprout, or gives an `entry` of its own.
///
/// # Errors
///
/// Files that can't be read.
pub fn list(sprouts: &Sprouts, field: &str) -> Result<Vec<Companion>, SproutsError> {
    let mut out = Vec::new();
    for enabled in sprouts.enabled_in(field)? {
        let Ok(sprout) = sprouts.get(&enabled.id) else {
            continue;
        };
        let contributes = sprouts.contributions(field, &enabled.id)?;
        let views = contributes
            .get("views")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for item in contributes
            .get("companions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let Some(id) = text(item, "id") else { continue };
            let entry = text(item, "entry").or_else(|| {
                let view = text(item, "view")?;
                views
                    .iter()
                    .find(|v| text(v, "id") == Some(view))
                    .and_then(|v| text(v, "entry"))
            });
            let Some(entry) = entry else { continue };
            let manifest = sprouts.manifest(&sprout).ok();
            let svg = |key: &str| {
                manifest
                    .as_ref()
                    .and_then(|m| crate::dock::svg_of(&sprout, m, key))
            };
            out.push(Companion {
                sprout: sprout.id.clone(),
                sprout_name: sprout.name.clone(),
                version: sprout.version.clone(),
                id: id.to_owned(),
                title: text(item, "title").unwrap_or(&sprout.name).to_owned(),
                entry: entry.to_owned(),
                icon: svg("icon"),
                icon_art: svg("icon_art"),
                glyph: crate::dock::svg_of(&sprout, item, "icon"),
                beside_self: item
                    .get("besideSelf")
                    .and_then(Value::as_bool)
                    .unwrap_or(true),
            });
        }
    }
    Ok(out)
}

fn interfaces(manifest: &Value, key: &str) -> Vec<String> {
    manifest
        .pointer(&format!("/interfaces/{key}"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|i| split(i).0.to_owned())
        .collect()
}

/// The integrations available in a field: a sprout that provides an interface, another that
/// requires or recommends it, both on in the field. Switched off in `sprouts.toml` under
/// `[integrations."<provider>"]` shows as `on = false`.
///
/// # Errors
///
/// Files that can't be read.
pub fn integrations(sprouts: &Sprouts, field: &str) -> Result<Vec<Integration>, SproutsError> {
    let doc = sprouts.field_doc(field)?;
    let mut declared = Vec::new();
    for enabled in sprouts.enabled_in(field)? {
        let Ok(sprout) = sprouts.get(&enabled.id) else {
            continue;
        };
        let manifest = sprouts.manifest(&sprout)?;
        let provides = interfaces(&manifest, "provides");
        let mut wants = interfaces(&manifest, "requires");
        wants.extend(interfaces(&manifest, "recommends"));
        declared.push((sprout, provides, wants));
    }
    let mut out = Vec::new();
    for (provider, provides, _) in &declared {
        for (partner, _, wants) in &declared {
            if provider.id == partner.id {
                continue;
            }
            for interface in provides.iter().filter(|i| wants.contains(i)) {
                let on = doc
                    .get("integrations")
                    .and_then(Item::as_table)
                    .and_then(|t| t.get(&provider.id))
                    .and_then(Item::as_table)
                    .and_then(|t| t.get(&partner.id))
                    .and_then(Item::as_bool)
                    .unwrap_or(true);
                out.push(Integration {
                    provider: provider.id.clone(),
                    provider_name: provider.name.clone(),
                    partner: partner.id.clone(),
                    partner_name: partner.name.clone(),
                    interface: interface.clone(),
                    on,
                });
            }
        }
    }
    Ok(out)
}

/// Turns an integration on or off for the field; values stay when it's off (ADR-53).
///
/// # Errors
///
/// A field that doesn't exist, or a file that can't be written.
pub fn set_integration(
    sprouts: &Sprouts,
    field: &str,
    provider: &str,
    partner: &str,
    on: bool,
) -> Result<(), SproutsError> {
    let mut doc = sprouts.field_doc(field)?;
    if doc.get("integrations").and_then(Item::as_table).is_none() {
        doc["integrations"] = Item::Table(Table::new());
    }
    let Some(all) = doc["integrations"].as_table_mut() else {
        return Ok(());
    };
    all.set_implicit(true);
    if all.get(provider).and_then(Item::as_table).is_none() {
        all[provider] = Item::Table(Table::new());
    }
    if let Some(table) = all[provider].as_table_mut() {
        table[partner] = value(on);
    }
    sprouts.write_field_doc(field, &doc)
}

/// Does the companion of `companion_sprout` open by itself beside `focused`: its own sprout, or a
/// partner it has an available, turned-on integration with.
#[must_use]
pub fn beside(integrations: &[Integration], companion_sprout: &str, focused: &str) -> bool {
    companion_sprout == focused
        || integrations
            .iter()
            .any(|i| i.on && i.provider == companion_sprout && i.partner == focused)
}

/// May this companion show beside `focused` by itself: its own sprout (unless it opted out with
/// `besideSelf = false`), or a partner it has an available, turned-on integration with.
#[must_use]
pub fn connects(companion: &Companion, integrations: &[Integration], focused: &str) -> bool {
    (companion.beside_self && companion.sprout == focused)
        || integrations
            .iter()
            .any(|i| i.on && i.provider == companion.sprout && i.partner == focused)
}

/// What the rail lists for the focused sprout: the companions that may show beside it, and the one
/// that is open now (so it can be closed). Empty, so the rail is hidden, when none connects. With
/// no sprout focused it lists them all.
#[must_use]
pub fn rail<'a>(
    companions: &'a [Companion],
    integrations: &[Integration],
    state: &CompanionState,
    focused: Option<&str>,
) -> Vec<&'a Companion> {
    let Some(focused) = focused else {
        return companions.iter().collect();
    };
    let open = shown(companions, integrations, state, Some(focused)).map(Companion::key);
    companions
        .iter()
        .filter(|c| connects(c, integrations, focused) || open.as_deref() == Some(&c.key()))
        .collect()
}

/// Which companion shows now, if any, for the focused sprout.
#[must_use]
pub fn shown<'a>(
    companions: &'a [Companion],
    integrations: &[Integration],
    state: &CompanionState,
    focused: Option<&str>,
) -> Option<&'a Companion> {
    if let Some(key) = &state.open
        && let Some(companion) = companions.iter().find(|c| c.key() == *key)
        && (state.keep_open
            || state.follow
            || focused.is_some_and(|f| {
                state.opened_on.as_deref() == Some(f) || connects(companion, integrations, f)
            })
            || focused.is_none())
    {
        return Some(companion);
    }
    let focused = focused?;
    companions
        .iter()
        .find(|c| !state.dismissed.contains(&c.key()) && connects(c, integrations, focused))
}

/// The rail icon was tapped: closes the companion if it shows, else opens it beside the focused
/// sprout (always allowed, ADR-54).
pub fn toggle(
    state: &mut CompanionState,
    companions: &[Companion],
    integrations: &[Integration],
    focused: Option<&str>,
    key: &str,
) {
    let showing = shown(companions, integrations, state, focused).map(Companion::key);
    if showing.as_deref() == Some(key) {
        state.open = None;
        state.opened_on = None;
        state.follow = false;
        state.dismissed.insert(key.to_owned());
    } else if companions.iter().any(|c| c.key() == key) {
        state.open = Some(key.to_owned());
        state.opened_on = focused.map(str::to_owned);
        state.follow = false;
        state.dismissed.remove(key);
        state.last = Some(key.to_owned());
        // Opening it again from the strip also expands it.
        state.mode = Mode::Docked;
    }
}

/// A sprout asked for its companion to show (`companions.show`): it opens beside the sprout that
/// asked, like the rail icon does, and is not dismissed any more.
pub fn show(state: &mut CompanionState, key: &str, beside_sprout: &str) {
    state.open = Some(key.to_owned());
    state.opened_on = Some(beside_sprout.to_owned());
    state.follow = false;
    state.dismissed.remove(key);
    state.last = Some(key.to_owned());
    state.mode = Mode::Docked;
}

/// A sprout asked for its companion to hide (`companions.hide`): the one that is open closes and
/// does not open by itself again, as when the user closes it. Any other state is left alone.
pub fn hide(state: &mut CompanionState, key: &str) {
    if state.open.as_deref() == Some(key) {
        state.open = None;
        state.opened_on = None;
        state.follow = false;
    }
    state.dismissed.insert(key.to_owned());
}

/// A sprout asked to move to its companion (`companions.dock`): the companion opens and follows
/// the focus, so it stays when the shell focuses the sprout that was focused before.
pub fn dock(state: &mut CompanionState, key: &str) {
    state.open = Some(key.to_owned());
    state.opened_on = None;
    state.follow = true;
    state.dismissed.remove(key);
    state.last = Some(key.to_owned());
    state.mode = Mode::Docked;
}

/// The width the area is dragged to, kept inside the limits.
pub fn set_width(state: &mut CompanionState, width: u32) {
    state.width = Some(width.clamp(WIDTH_LIMITS.0, WIDTH_LIMITS.1));
}
