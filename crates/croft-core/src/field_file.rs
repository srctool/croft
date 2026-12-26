// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Reading a `.croft-field` file (Fields › Sharing a field). Export and the download of each
//! sprout come with L8-2; L1 only parses and checks the file, so onboarding can show what it
//! would install (plans/L1.md R-4).

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use thiserror::Error;

use crate::fields::{COLORS, DENSITIES, FieldSpec, ICONS, Look, MODES, SKINS, THEMES};
use crate::paths::check_id;

/// A field file is a small text file; anything bigger isn't one.
pub const MAX_BYTES: usize = 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLook {
    skin: Option<String>,
    density: Option<String>,
    theme: Option<String>,
    keymap: Option<String>,
    accent: Option<String>,
    font: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSprout {
    id: String,
    download: String,
    public_key: String,
    parts: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    name: String,
    icon: String,
    color: String,
    purpose: Option<String>,
    mode: Option<String>,
    look: Option<RawLook>,
    #[serde(default)]
    sprouts: Vec<RawSprout>,
    #[serde(default)]
    settings: BTreeMap<String, toml::Table>,
}

/// A sprout the field lists: where to get its latest release and which key signs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SproutRef {
    pub id: String,
    /// An HTTPS link to the author's releases (ADR-31).
    pub download: String,
    /// The author's minisign public key, to compare with what the installer shows.
    pub public_key: String,
    /// The parts to turn on; `None` means the sprout's defaults.
    pub parts: Option<Vec<String>>,
}

/// A parsed, checked field file.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldFile {
    pub spec: FieldSpec,
    pub sprouts: Vec<SproutRef>,
    /// Sprout settings to apply, by sprout id. Optional in an export.
    pub settings: BTreeMap<String, toml::Table>,
}

/// Why a field file was refused. Codes follow `module-layer-function-type`.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum FieldFileError {
    #[error("this file is too big to be a Croft field")]
    TooBig,
    #[error("this isn't a Croft field file: {0}")]
    Parse(String),
    #[error("the field file has a bad value for `{0}`")]
    Invalid(String),
}

impl FieldFileError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::TooBig => "croft-fields-import-tooBig",
            Self::Parse(_) => "croft-fields-import-parse",
            Self::Invalid(_) => "croft-fields-import-invalid",
        }
    }
}

fn invalid(what: &str) -> FieldFileError {
    FieldFileError::Invalid(what.to_string())
}

fn one_of(what: &str, value: &str, set: &[&str]) -> Result<(), FieldFileError> {
    if set.contains(&value) {
        Ok(())
    } else {
        Err(invalid(what))
    }
}

fn is_minisign_key(key: &str) -> bool {
    key.starts_with("RW")
        && key.len() >= 40
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '='))
}

/// Parses and checks a `.croft-field` file. Unknown keys are refused: a file this version can't
/// fully understand must not be half applied.
///
/// # Errors
///
/// [`FieldFileError`] naming what's wrong.
pub fn parse(text: &str) -> Result<FieldFile, FieldFileError> {
    if text.len() > MAX_BYTES {
        return Err(FieldFileError::TooBig);
    }
    let raw: Raw =
        toml::from_str(text).map_err(|e| FieldFileError::Parse(e.message().to_string()))?;

    let look = raw.look.unwrap_or(RawLook {
        skin: None,
        density: None,
        theme: None,
        keymap: None,
        accent: None,
        font: None,
    });
    let default = Look::default();
    let look = Look {
        skin: look.skin.unwrap_or(default.skin),
        density: look.density.unwrap_or(default.density),
        theme: look.theme.unwrap_or(default.theme),
        keymap: look.keymap.unwrap_or(default.keymap),
        accent: look.accent.unwrap_or(default.accent),
        font: look.font.unwrap_or(default.font),
    };
    one_of("look.skin", &look.skin, SKINS)?;
    one_of("look.density", &look.density, DENSITIES)?;
    one_of("look.theme", &look.theme, THEMES)?;
    check_id(&look.keymap).map_err(|_| invalid("look.keymap"))?;
    one_of("icon", &raw.icon, ICONS)?;
    one_of("color", &raw.color, COLORS)?;
    if let Some(mode) = &raw.mode {
        one_of("mode", mode, MODES)?;
    }
    let spec = FieldSpec {
        name: raw.name,
        icon: raw.icon,
        color: raw.color,
        purpose: raw.purpose.unwrap_or_default(),
        mode: raw.mode.unwrap_or_else(|| "project".into()),
        look,
    };
    spec.validate().map_err(|_| invalid("name"))?;

    let mut seen = BTreeSet::new();
    let mut sprouts = Vec::with_capacity(raw.sprouts.len());
    for s in raw.sprouts {
        check_id(&s.id).map_err(|_| invalid("sprouts.id"))?;
        if !seen.insert(s.id.clone()) {
            return Err(invalid("sprouts.id (listed twice)"));
        }
        if !s.download.starts_with("https://") || s.download.chars().any(char::is_whitespace) {
            return Err(invalid("sprouts.download (HTTPS only)"));
        }
        if !is_minisign_key(&s.public_key) {
            return Err(invalid("sprouts.public_key"));
        }
        if let Some(parts) = &s.parts {
            for part in parts {
                check_id(part).map_err(|_| invalid("sprouts.parts"))?;
            }
        }
        sprouts.push(SproutRef {
            id: s.id,
            download: s.download,
            public_key: s.public_key,
            parts: s.parts,
        });
    }
    for id in raw.settings.keys() {
        check_id(id).map_err(|_| invalid("settings"))?;
        if !seen.contains(id) {
            return Err(invalid("settings (for a sprout the file doesn't list)"));
        }
    }
    Ok(FieldFile {
        spec,
        sprouts,
        settings: raw.settings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3";

    fn software() -> String {
        format!(
            r#"
name = "Software"
icon = "code"
color = "blue"

[look]
skin = "material"
density = "compact"
theme = "one-dark"
keymap = "jetbrains"

[[sprouts]]
id = "srctool.tend"
download = "https://github.com/srctool/burin/releases/latest"
public_key = "{KEY}"
parts = ["editor", "terminal", "run-debug", "tests"]

[[sprouts]]
id = "srctool.graft"
download = "https://github.com/srctool/graft/releases/latest"
public_key = "{KEY}"

[settings."srctool.tend"]
fontSize = 13
"#
        )
    }

    #[test]
    fn fr_7_the_example_in_the_fields_note_parses() {
        let f = parse(&software()).expect("parse");
        assert_eq!(f.spec.name, "Software");
        assert_eq!(f.spec.look.keymap, "jetbrains");
        assert_eq!(f.sprouts.len(), 2);
        assert_eq!(f.sprouts[0].parts.as_deref().map(<[String]>::len), Some(4));
        assert_eq!(f.sprouts[1].parts, None);
        assert_eq!(
            f.settings["srctool.tend"]["fontSize"].as_integer(),
            Some(13)
        );
    }

    #[test]
    fn fr_7_a_minimal_file_gets_the_default_look() {
        let f = parse("name = \"X\"\nicon = \"folder\"\ncolor = \"gray\"\n").expect("parse");
        assert_eq!(f.spec.look, Look::default());
        assert!(f.sprouts.is_empty());
    }

    #[test]
    fn fr_7_a_field_file_carries_its_mode_and_defaults_to_project() {
        let minimal = "name = \"X\"\nicon = \"folder\"\ncolor = \"gray\"\n";
        assert_eq!(parse(minimal).expect("parse").spec.mode, "project");
        let general = format!("{minimal}mode = \"general\"\n");
        assert_eq!(parse(&general).expect("parse").spec.mode, "general");
        let bad = format!("{minimal}mode = \"remote\"\n");
        assert_eq!(
            parse(&bad).expect_err("unknown mode").code(),
            "croft-fields-import-invalid"
        );
    }

    /// One row per way a file can be wrong; each is refused with its code.
    #[test]
    fn fr_7_a_field_file_with_bad_keys_or_values_is_refused() {
        let base = software();
        let rows: Vec<(&str, String, &str)> = vec![
            (
                "not toml",
                "this is = = nope".into(),
                "croft-fields-import-parse",
            ),
            (
                "unknown top-level key",
                format!("secrets = \"x\"\n{base}"),
                "croft-fields-import-parse",
            ),
            (
                "unknown sprout key",
                base.replace("parts =", "extra = 1\nparts ="),
                "croft-fields-import-parse",
            ),
            (
                "missing name",
                base.replace("name = \"Software\"\n", ""),
                "croft-fields-import-parse",
            ),
            (
                "icon outside the set",
                base.replace("\"code\"", "\"nope\""),
                "croft-fields-import-invalid",
            ),
            (
                "color outside the set",
                base.replace("\"blue\"", "\"plaid\""),
                "croft-fields-import-invalid",
            ),
            (
                "density outside the set",
                base.replace("compact", "tiny"),
                "croft-fields-import-invalid",
            ),
            (
                "http download",
                base.replace(
                    "https://github.com/srctool/graft",
                    "http://github.com/srctool/graft",
                ),
                "croft-fields-import-invalid",
            ),
            (
                "bad key",
                base.replace(KEY, "not-a-key"),
                "croft-fields-import-invalid",
            ),
            (
                "path-like sprout id",
                base.replace("srctool.graft", "../graft"),
                "croft-fields-import-invalid",
            ),
            (
                "sprout listed twice",
                base.replace("srctool.graft", "srctool.tend"),
                "croft-fields-import-invalid",
            ),
            (
                "settings for an unlisted sprout",
                format!("{base}\n[settings.\"other.thing\"]\na = 1\n"),
                "croft-fields-import-invalid",
            ),
            (
                "empty name",
                base.replace("\"Software\"", "\"  \""),
                "croft-fields-import-invalid",
            ),
        ];
        for (what, text, code) in rows {
            let err = parse(&text).expect_err(what);
            assert_eq!(err.code(), code, "{what}: {err}");
        }
    }

    #[test]
    fn fr_7_a_huge_file_is_refused_before_parsing() {
        let err = parse(&"x".repeat(MAX_BYTES + 1)).expect_err("too big");
        assert_eq!(err.code(), "croft-fields-import-tooBig");
    }
}
