// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! What the Sprouts page and Configure parts read and change (FR-21, FR-23; H14, H16): the
//! installed sprouts as one field sees them, and the parts a field has on.

use std::collections::BTreeMap;

use crate::dock;
use crate::fields::Fields;
use crate::installer::{InstallerError, ReviewPart, plain_permissions, review_part};
use crate::package::TrustStore;
use crate::paths::Paths;
use crate::sprouts::{InstalledSprout, Sprouts};

/// Who made a sprout, as far as Croft knows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Signer {
    /// The key pinned when it was first installed.
    Key(String),
    Unsigned,
    /// A folder in development.
    Dev,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub name: String,
    pub version: String,
    pub dev: bool,
    pub icon: Option<String>,
    pub icon_art: Option<String>,
    pub signer: Signer,
    /// The titles of the parts on in this field; empty when it isn't on here.
    pub parts: Vec<String>,
    /// The names of the other fields it is on in.
    pub elsewhere: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Page {
    /// On in this field.
    pub here: Vec<Row>,
    /// Installed, but not on in this field.
    pub others: Vec<Row>,
}

/// A sprout's parts and which of them a field has on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parts {
    pub id: String,
    pub name: String,
    /// Empty for a sprout without `[[parts]]`.
    pub parts: Vec<ReviewPart>,
    /// `None` when the sprout isn't on in the field.
    pub on: Option<Vec<String>>,
}

fn titles(sprout: &InstalledSprout, on: &[String]) -> Vec<String> {
    sprout
        .parts
        .iter()
        .filter(|part| on.contains(&part.id))
        .map(|part| part.title.clone().unwrap_or_else(|| part.id.clone()))
        .collect()
}

/// The installed sprouts, by name, as `field` sees them.
///
/// # Errors
///
/// Files that can't be read.
pub fn page(paths: &Paths, field: &str) -> Result<Page, InstallerError> {
    let sprouts = Sprouts::new(paths.clone());
    let trust = TrustStore::load(&paths.trust_file())?;
    let mut on: BTreeMap<String, Vec<String>> = sprouts
        .enabled_in(field)?
        .into_iter()
        .map(|sprout| (sprout.id, sprout.parts))
        .collect();
    let mut elsewhere: BTreeMap<String, Vec<String>> = BTreeMap::new();
    // A field that can't be read doesn't hide the rest of the page.
    for other in Fields::new(paths.clone()).list().unwrap_or_default() {
        if other.id == field {
            continue;
        }
        for sprout in sprouts.enabled_in(&other.id).unwrap_or_default() {
            elsewhere
                .entry(sprout.id)
                .or_default()
                .push(other.spec.name.clone());
        }
    }
    let mut page = Page::default();
    for sprout in sprouts.list()? {
        let manifest = sprouts.manifest(&sprout)?;
        let here = on.remove(&sprout.id);
        let row = Row {
            icon: dock::svg_of(&sprout, &manifest, "icon"),
            icon_art: dock::svg_of(&sprout, &manifest, "icon_art"),
            signer: if sprout.dev {
                Signer::Dev
            } else {
                trust
                    .pinned(&sprout.id)
                    .map_or(Signer::Unsigned, Signer::Key)
            },
            parts: here
                .as_deref()
                .map(|on| titles(&sprout, on))
                .unwrap_or_default(),
            elsewhere: elsewhere.remove(&sprout.id).unwrap_or_default(),
            id: sprout.id,
            name: sprout.name,
            version: sprout.version,
            dev: sprout.dev,
        };
        if here.is_some() {
            page.here.push(row);
        } else {
            page.others.push(row);
        }
    }
    Ok(page)
}

/// What Configure parts shows.
///
/// # Errors
///
/// A sprout that isn't installed, or files that can't be read.
pub fn parts(paths: &Paths, field: &str, id: &str) -> Result<Parts, InstallerError> {
    let sprouts = Sprouts::new(paths.clone());
    let sprout = sprouts.get(id)?;
    let on = sprouts
        .enabled_in(field)?
        .into_iter()
        .find(|enabled| enabled.id == id)
        .map(|enabled| enabled.parts);
    Ok(Parts {
        id: sprout.id,
        name: sprout.name,
        parts: sprout.parts.into_iter().map(review_part).collect(),
        on,
    })
}

/// Sets the parts a field has on, turning the sprout on first if it isn't. Nothing is
/// reinstalled: what a part that is off contributes is simply no longer read.
///
/// # Errors
///
/// An unknown part or one this system can't run, which leaves the field as it was.
pub fn set_parts(
    paths: &Paths,
    field: &str,
    id: &str,
    wanted: &[String],
) -> Result<(), InstallerError> {
    let sprouts = Sprouts::new(paths.clone());
    let was_on = sprouts.enabled_in(field)?.iter().any(|on| on.id == id);
    if !was_on {
        sprouts.enable(field, id)?;
    }
    // A sprout without parts has its implicit one, and nothing to choose.
    if sprouts.get(id)?.parts.is_empty() {
        return Ok(());
    }
    if let Err(error) = sprouts.set_parts(field, id, wanted) {
        if !was_on {
            sprouts.disable(field, id)?;
        }
        return Err(error.into());
    }
    Ok(())
}

/// What one sprout may do in a field, in plain words (US-6, Settings › Permissions).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Allowed {
    pub id: String,
    pub name: String,
    pub permissions: Vec<String>,
}

/// The declared permissions of every sprout that is on in `field`, parts that are on only.
///
/// # Errors
///
/// Files that can't be read.
pub fn allowed(paths: &Paths, field: &str) -> Result<Vec<Allowed>, InstallerError> {
    let sprouts = Sprouts::new(paths.clone());
    let mut all = Vec::new();
    for enabled in sprouts.enabled_in(field)? {
        let sprout = sprouts.get(&enabled.id)?;
        let mut words = Vec::new();
        for (_, permissions) in sprouts.permissions(field, &enabled.id)? {
            for line in plain_permissions(&permissions) {
                if !words.contains(&line) {
                    words.push(line);
                }
            }
        }
        all.push(Allowed {
            id: sprout.id,
            name: sprout.name,
            permissions: words,
        });
    }
    all.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(all)
}

/// A run-time grant (`Request::grant_key`) in plain words.
#[must_use]
pub fn grant_words(what: &str) -> String {
    match what.split_once(':') {
        Some(("network", host)) => format!("Connect to {host}"),
        Some(("process", program)) => format!("Run {program}"),
        _ if what == crate::broker::COMPUTER => {
            "Open any folder or disk, with no question".to_owned()
        }
        _ if what == "system.open" => "Open files in your computer's default apps".to_owned(),
        _ => what.to_owned(),
    }
}
