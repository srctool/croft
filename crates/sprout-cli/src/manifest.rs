// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The part of `sprout.toml` that `sprout dev` reads. The manifest schema and
//! `sprout validate` are L0-6; this reads loosely so a draft manifest still runs, and
//! says what it couldn't find.

use std::collections::BTreeSet;
use std::path::Path;

use serde::Serialize;
use toml::{Table, Value};

#[derive(Debug, thiserror::Error)]
pub enum ManifestError {
    #[error("couldn't read {path}: {source}")]
    Read {
        path: String,
        source: std::io::Error,
    },
    #[error("{path} isn't valid TOML: {source}")]
    Toml {
        path: String,
        source: toml::de::Error,
    },
    #[error("{path} has no `{key}`")]
    Missing { path: String, key: &'static str },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct View {
    pub id: String,
    pub entry: String,
}

/// What the fake host's `FakeManifest` (TypeScript) reads, plus the sidecar command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DevManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api: Option<String>,
    pub permissions: Vec<String>,
    pub views: Vec<View>,
    pub sidecar: bool,
    /// The program and arguments that start the sidecar for this machine; not sent to the page.
    #[serde(skip)]
    pub sidecar_command: Option<Vec<String>>,
}

impl DevManifest {
    pub fn read(dir: &Path) -> Result<Self, ManifestError> {
        let path = dir.join("sprout.toml");
        let shown = path.display().to_string();
        let text = std::fs::read_to_string(&path).map_err(|source| ManifestError::Read {
            path: shown.clone(),
            source,
        })?;
        Self::parse(&text, &shown)
    }

    pub fn parse(text: &str, path: &str) -> Result<Self, ManifestError> {
        let table: Table = text.parse().map_err(|source| ManifestError::Toml {
            path: path.to_owned(),
            source,
        })?;
        let string = |key: &'static str| -> Result<String, ManifestError> {
            table
                .get(key)
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| ManifestError::Missing {
                    path: path.to_owned(),
                    key,
                })
        };

        let mut permissions = BTreeSet::new();
        if let Some(declared) = table.get("permissions") {
            collect_permissions(declared, &mut permissions);
        }
        // Parts may carry their own permissions, as `[[parts]]` entries or `[parts.<id>]` tables.
        match table.get("parts") {
            Some(Value::Array(parts)) => parts
                .iter()
                .filter_map(|part| part.get("permissions"))
                .for_each(|declared| collect_permissions(declared, &mut permissions)),
            Some(Value::Table(parts)) => parts
                .values()
                .filter_map(|part| part.get("permissions"))
                .for_each(|declared| collect_permissions(declared, &mut permissions)),
            _ => {}
        }

        let views = table
            .get("contributes")
            .and_then(|contributes| contributes.get("views"))
            .and_then(Value::as_array)
            .map(|views| {
                views
                    .iter()
                    .filter_map(|view| {
                        Some(View {
                            id: view.get("id")?.as_str()?.to_owned(),
                            entry: view.get("entry")?.as_str()?.to_owned(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();

        let sidecar_command = table
            .get("sidecar")
            .and_then(|sidecar| sidecar.get("command"))
            .and_then(sidecar_command_for_this_machine);

        Ok(Self {
            id: string("id")?,
            name: string("name")?,
            version: string("version")?,
            api: table.get("api").and_then(Value::as_str).map(str::to_owned),
            permissions: permissions.into_iter().collect(),
            views,
            sidecar: table.contains_key("sidecar"),
            sidecar_command,
        })
    }
}

/// `fs = { read = [...], write = [...] }` gives `fs.read` and `fs.write`; `process = [...]`,
/// `network = [...]`, `secrets = [...]` and `terminal = true` give their own names. Empty
/// lists and `false` declare nothing.
fn collect_permissions(declared: &Value, out: &mut BTreeSet<String>) {
    let Some(table) = declared.as_table() else {
        return;
    };
    for (name, value) in table {
        match value {
            Value::Boolean(false) => {}
            Value::Array(scopes) if scopes.is_empty() => {}
            Value::Table(scopes) if name == "fs" => {
                for (access, scope) in scopes {
                    if !matches!(scope, Value::Array(list) if list.is_empty())
                        && scope != &Value::Boolean(false)
                    {
                        out.insert(format!("fs.{access}"));
                    }
                }
            }
            _ => {
                out.insert(name.clone());
            }
        }
    }
}

/// `command = "node sidecar.mjs"`, or a table keyed by target triple.
fn sidecar_command_for_this_machine(command: &Value) -> Option<Vec<String>> {
    let line = match command {
        Value::String(line) => line.as_str(),
        Value::Table(by_target) => by_target.get(current_target())?.as_str()?,
        _ => return None,
    };
    let parts: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
    (!parts.is_empty()).then_some(parts)
}

/// The Rust target triple for this machine, as the manifest's per-target tables name it.
pub fn current_target() -> &'static str {
    match (std::env::consts::ARCH, std::env::consts::OS) {
        ("aarch64", "macos") => "aarch64-apple-darwin",
        ("x86_64", "macos") => "x86_64-apple-darwin",
        ("x86_64", "windows") => "x86_64-pc-windows-msvc",
        ("aarch64", "windows") => "aarch64-pc-windows-msvc",
        ("x86_64", "linux") => "x86_64-unknown-linux-gnu",
        ("aarch64", "linux") => "aarch64-unknown-linux-gnu",
        _ => "unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
id = "srctool.sample-notes"
name = "Notes"
version = "0.0.0"
api = "^0.0"

[permissions]
fs = { read = ["project"], write = ["project"] }
terminal = true
process = []
network = false

[sidecar]
command = "node sidecar.mjs"

[[contributes.views]]
id = "list"
entry = "views/index.html"
"#;

    #[test]
    fn us7_the_dev_manifest_reads_id_views_sidecar_and_permissions() {
        let manifest = DevManifest::parse(SAMPLE, "sprout.toml").expect("parses");
        assert_eq!(manifest.id, "srctool.sample-notes");
        assert_eq!(manifest.api.as_deref(), Some("^0.0"));
        assert_eq!(manifest.permissions, ["fs.read", "fs.write", "terminal"]);
        assert_eq!(
            manifest.views,
            [View {
                id: "list".into(),
                entry: "views/index.html".into()
            }]
        );
        assert!(manifest.sidecar);
        assert_eq!(
            manifest.sidecar_command,
            Some(vec!["node".into(), "sidecar.mjs".into()])
        );
    }

    #[test]
    fn us7_permissions_from_parts_are_merged_in_both_forms() {
        let array = "id = \"a.b\"\nname = \"B\"\nversion = \"1\"\n[[parts]]\nid = \"x\"\npermissions = { secrets = [\"token\"] }\n";
        assert_eq!(
            DevManifest::parse(array, "m").expect("parses").permissions,
            ["secrets"]
        );
        let table = "id = \"a.b\"\nname = \"B\"\nversion = \"1\"\n[parts.editor]\npermissions = { fs = { write = [\"project\"] } }\n";
        assert_eq!(
            DevManifest::parse(table, "m").expect("parses").permissions,
            ["fs.write"]
        );
    }

    #[test]
    fn us7_a_sidecar_command_can_be_a_table_per_target() {
        let text = format!(
            "id = \"a.b\"\nname = \"B\"\nversion = \"1\"\n[sidecar.command]\n\"{}\" = \"bin/side --flag\"\n",
            current_target()
        );
        let manifest = DevManifest::parse(&text, "m").expect("parses");
        assert_eq!(
            manifest.sidecar_command,
            Some(vec!["bin/side".into(), "--flag".into()])
        );
    }

    #[test]
    fn us7_a_manifest_without_an_id_says_which_key_is_missing() {
        let error = DevManifest::parse("name = \"B\"\nversion = \"1\"\n", "sprout.toml")
            .expect_err("no id");
        assert_eq!(error.to_string(), "sprout.toml has no `id`");
        assert!(DevManifest::parse("id = [", "sprout.toml").is_err());
    }

    #[test]
    fn us7_a_view_only_sprout_has_no_sidecar() {
        let manifest = DevManifest::parse("id = \"a.b\"\nname = \"B\"\nversion = \"1\"\n", "m")
            .expect("parses");
        assert!(!manifest.sidecar);
        assert_eq!(manifest.sidecar_command, None);
    }
}
