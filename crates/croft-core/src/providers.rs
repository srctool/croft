// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Providers and interfaces (FR-44, ADR-7, ADR-30): which sprout in a field implements which
//! interface. The host defines the core ones (`scm`, `hosting`, `devices`, `testFramework`,
//! `terminal`, `archive`); a sprout may publish its own, namespaced by its id and versioned
//! (`srctool.tend/language@1`). The manifest says it in `[interfaces]`: `provides`, `requires`
//! and `recommends`.

use serde_json::Value;

use crate::sprouts::{Sprouts, SproutsError};

/// An interface name and its version: `srctool.tend/language@1` is `("srctool.tend/language",
/// Some("1"))`; `scm` has none.
#[must_use]
pub fn split(interface: &str) -> (&str, Option<&str>) {
    match interface.rsplit_once('@') {
        Some((name, version)) if !name.is_empty() && !version.is_empty() => (name, Some(version)),
        _ => (interface, None),
    }
}

/// One sprout that provides an interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provider {
    pub sprout: String,
    /// The interface as the sprout declared it, with its version if it has one.
    pub provided: String,
}

impl Provider {
    /// The version it provides: the one after `@`, or `1` for an interface that has none.
    #[must_use]
    pub fn version(&self) -> String {
        split(&self.provided).1.unwrap_or("1").to_owned()
    }
}

fn listed<'a>(manifest: &'a Value, key: &str) -> impl Iterator<Item = &'a str> {
    manifest
        .pointer(&format!("/interfaces/{key}"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

/// Whether a sprout's manifest lets it use `interface`: it lists it under `requires` or
/// `recommends`. A name without a version, on either side, covers every version of it.
#[must_use]
pub fn may_use(manifest: &Value, interface: &str) -> bool {
    let (wanted, version) = split(interface);
    ["requires", "recommends"]
        .iter()
        .flat_map(|key| listed(manifest, key))
        .any(|declared| {
            let (name, declared_version) = split(declared);
            name == wanted
                && (version.is_none() || declared_version.is_none() || declared_version == version)
        })
}

/// The sprouts on in `field` that provide `interface`, best first: a request for a name without
/// a version takes the highest version, and ties go by sprout id so the order never depends on
/// how sprouts were listed.
///
/// # Errors
///
/// When the field's sprouts can't be read.
pub fn providers_of(
    sprouts: &Sprouts,
    field: &str,
    interface: &str,
) -> Result<Vec<Provider>, SproutsError> {
    let (wanted, version) = split(interface);
    let mut found = Vec::new();
    for enabled in sprouts.enabled_in(field)? {
        let Ok(sprout) = sprouts.get(&enabled.id) else {
            continue;
        };
        let Ok(manifest) = sprouts.manifest(&sprout) else {
            continue;
        };
        for provided in listed(&manifest, "provides") {
            let (name, provided_version) = split(provided);
            if name == wanted && (version.is_none() || version == provided_version) {
                found.push(Provider {
                    sprout: enabled.id.clone(),
                    provided: provided.to_owned(),
                });
            }
        }
    }
    let number = |p: &Provider| p.version().parse::<u64>().unwrap_or(0);
    found.sort_by(|a, b| {
        number(b)
            .cmp(&number(a))
            .then_with(|| a.sprout.cmp(&b.sprout))
    });
    Ok(found)
}

/// One enabled extension of an interface.
#[derive(Debug, Clone, PartialEq)]
pub struct Extension {
    pub id: String,
    pub version: String,
    pub manifest: Value,
    /// The folder its files are in.
    pub dir: std::path::PathBuf,
}

/// The extensions on in `field` that extend `interface` (`name@version`; a name alone matches any
/// version), by sprout id.
///
/// # Errors
///
/// When the field's sprouts can't be read.
pub fn extensions_of(
    sprouts: &Sprouts,
    field: &str,
    interface: &str,
) -> Result<Vec<Extension>, SproutsError> {
    let (wanted, version) = split(interface);
    let mut found = Vec::new();
    for enabled in sprouts.enabled_in(field)? {
        let Ok(sprout) = sprouts.get(&enabled.id) else {
            continue;
        };
        let Ok(manifest) = sprouts.manifest(&sprout) else {
            continue;
        };
        let Some(extends) = manifest.get("extends").and_then(Value::as_str) else {
            continue;
        };
        let (name, extended_version) = split(extends);
        if name == wanted && (version.is_none() || version == extended_version) {
            found.push(Extension {
                id: sprout.id,
                version: sprout.version,
                manifest,
                dir: sprout.dir,
            });
        }
    }
    found.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(found)
}

/// Whether a sprout can use an extension's interface (FR-28, ADR-35).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Extends {
    /// An installed sprout provides exactly this interface and version.
    Ready { provider: String },
    /// No installed sprout provides the interface at all.
    NoProvider { interface: String },
    /// Sprouts provide the interface, but not this version.
    NeedsVersion {
        interface: String,
        needed: String,
        provider: String,
        provides: Vec<String>,
    },
}

impl Extends {
    /// What the installer tells the user; `None` when it just works.
    #[must_use]
    pub fn message(&self) -> Option<String> {
        match self {
            Self::Ready { .. } => None,
            Self::NoProvider { interface } => Some(format!(
                "No sprout that provides `{interface}` is installed. Install one first; this extension has nothing to extend."
            )),
            Self::NeedsVersion {
                interface,
                needed,
                provider,
                provides,
            } => Some(format!(
                "Needs `{interface}@{needed}`; {provider} provides {}. It installs but won't start until {provider} is newer.",
                provides.join(", ")
            )),
        }
    }
}

/// Checks `extends` (`name@version`) against every installed sprout's `provides`. A dev folder
/// counts like any other.
///
/// # Errors
///
/// When the installed sprouts can't be listed.
pub fn extension_status(sprouts: &Sprouts, extends: &str) -> Result<Extends, SproutsError> {
    let (name, version) = split(extends);
    let mut same_name: Vec<(String, String)> = Vec::new();
    for installed in sprouts.list()? {
        let Ok(manifest) = sprouts.manifest(&installed) else {
            continue;
        };
        for provided in listed(&manifest, "provides") {
            let (provided_name, provided_version) = split(provided);
            if provided_name != name {
                continue;
            }
            if provided_version == version || (version.is_none() && provided_version.is_none()) {
                return Ok(Extends::Ready {
                    provider: installed.name,
                });
            }
            same_name.push((installed.name.clone(), provided.to_owned()));
        }
    }
    let Some((provider, _)) = same_name.first().cloned() else {
        return Ok(Extends::NoProvider {
            interface: extends.to_owned(),
        });
    };
    Ok(Extends::NeedsVersion {
        interface: name.to_owned(),
        needed: version.unwrap_or("1").to_owned(),
        provides: same_name
            .iter()
            .filter(|(p, _)| *p == provider)
            .map(|(_, provided)| provided.clone())
            .collect(),
        provider,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn fr_44_an_interface_name_splits_at_its_version() {
        assert_eq!(split("scm"), ("scm", None));
        assert_eq!(
            split("srctool.tend/language@2"),
            ("srctool.tend/language", Some("2"))
        );
        assert_eq!(split("odd@"), ("odd@", None));
        assert_eq!(split("@1"), ("@1", None));
    }

    #[test]
    fn fr_44_a_sprout_may_use_what_it_requires_or_recommends() {
        let manifest = json!({ "interfaces": {
            "requires": ["scm"], "recommends": ["srctool.tend/language@1"]
        } });
        assert!(may_use(&manifest, "scm"));
        assert!(may_use(&manifest, "srctool.tend/language@1"));
        assert!(may_use(&manifest, "srctool.tend/language"));
        assert!(!may_use(&manifest, "srctool.tend/language@2"));
        assert!(!may_use(&manifest, "hosting"));
        assert!(!may_use(&json!({}), "scm"));
        // A version-less declaration covers every version.
        assert!(may_use(
            &json!({ "interfaces": { "requires": ["a/b"] } }),
            "a/b@3"
        ));
    }

    #[test]
    fn fr_44_a_provider_reports_its_version() {
        let p = |provided: &str| Provider {
            sprout: "s".into(),
            provided: provided.into(),
        };
        assert_eq!(p("scm").version(), "1");
        assert_eq!(p("a/b@4").version(), "4");
    }
}
