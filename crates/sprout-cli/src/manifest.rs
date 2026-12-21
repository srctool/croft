// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The part of `sprout.toml` that `sprout dev` runs from. The manifest is validated first with
//! the same checks as `sprout validate` (croft-protocol's `manifest` module), so a manifest
//! that wouldn't install doesn't run either.

use std::collections::BTreeSet;
use std::path::Path;

use croft_protocol::manifest::{self, Diagnostic};
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, thiserror::Error)]
pub enum ManifestError {
    #[error("couldn't read {path}: {source}")]
    Read {
        path: String,
        source: std::io::Error,
    },
    #[error("{path} isn't a valid manifest; run `sprout validate` for the list:\n{}", .errors.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n"))]
    Invalid {
        path: String,
        errors: Vec<Diagnostic>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct View {
    pub id: String,
    pub entry: String,
    /// `side`, `main` or `bottom`, when the manifest says (the fake host's `workbench.setSide`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Command {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Layout {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Opener {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<String>,
}

/// What the fake host's `FakeManifest` (TypeScript) reads, plus the sidecar command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DevManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api: Option<String>,
    /// Flat names, like `fs.read`: the union over every part (`sprout dev` runs them all on).
    pub permissions: Vec<String>,
    pub views: Vec<View>,
    /// `[[contributes.commands]]`, which a host registers for the sprout.
    pub commands: Vec<Command>,
    pub sidecar: bool,
    /// `[[contributes.workbench.layouts]]` (ADR-68).
    pub layouts: Vec<Layout>,
    /// `[[contributes.openers]]` (ADR-67); `--open` hands a resource to the first.
    pub openers: Vec<Opener>,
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
        let (report, value) = manifest::validate_toml(text);
        let Some(value) = value.filter(|_| report.is_valid()) else {
            return Err(ManifestError::Invalid {
                path: path.to_owned(),
                errors: report.errors().cloned().collect(),
            });
        };
        let string = |key: &str| {
            value
                .get(key)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };

        let mut permissions = BTreeSet::new();
        for part in value
            .get("parts")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Some(declared) = part.get("permissions") {
                collect_permissions(declared, &mut permissions);
            }
        }
        let views = value
            .get("contributes")
            .and_then(|contributes| contributes.get("views"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|view| {
                Some(View {
                    id: view.get("id")?.as_str()?.to_owned(),
                    entry: view.get("entry")?.as_str()?.to_owned(),
                    area: view.get("area").and_then(Value::as_str).map(str::to_owned),
                })
            })
            .collect();
        let commands = value
            .get("contributes")
            .and_then(|contributes| contributes.get("commands"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|command| {
                Some(Command {
                    id: command.get("id")?.as_str()?.to_owned(),
                    title: command.get("title")?.as_str()?.to_owned(),
                })
            })
            .collect();
        let contributed = |path: &[&str]| -> Vec<Value> {
            let mut node = value.get("contributes");
            for key in path {
                node = node.and_then(|n| n.get(*key));
            }
            node.and_then(Value::as_array).cloned().unwrap_or_default()
        };
        let layouts = contributed(&["workbench", "layouts"])
            .iter()
            .filter_map(|layout| {
                Some(Layout {
                    id: layout.get("id")?.as_str()?.to_owned(),
                    title: layout.get("title")?.as_str()?.to_owned(),
                })
            })
            .collect();
        let openers = contributed(&["openers"])
            .iter()
            .map(|opener| {
                let text = |key: &str| opener.get(key).and_then(Value::as_str).map(str::to_owned);
                Opener {
                    id: text("id"),
                    view: text("view"),
                }
            })
            .collect();
        let sidecar = value.get("sidecar");
        Ok(Self {
            id: string("id"),
            name: string("name"),
            version: string("version"),
            api: value.get("api").and_then(Value::as_str).map(str::to_owned),
            permissions: permissions.into_iter().collect(),
            views,
            commands,
            sidecar: sidecar.is_some(),
            layouts,
            openers,
            sidecar_command: sidecar
                .and_then(|sidecar| sidecar.get("command"))
                .and_then(sidecar_command_for_this_machine),
        })
    }
}

/// `fs = { read = [...], write = [...], direct = [...] }` gives `fs.read`, `fs.write` and `fs.direct`; `system = { open = true }` gives `system.open`; `ui = { pictureInPicture = true }` gives `ui.pictureInPicture`; `process`, `network`,
/// `secrets` and `terminal` give their own names; `clipboard = ["read", "write"]` gives
/// `clipboard.read` and `clipboard.write`. Empty lists and `false`
/// declare nothing.
fn collect_permissions(declared: &Value, out: &mut BTreeSet<String>) {
    let Some(table) = declared.as_object() else {
        return;
    };
    for (name, value) in table {
        match value {
            Value::Bool(false) => {}
            Value::Array(scopes) if scopes.is_empty() => {}
            // `clipboard = ["read", "write"]` gives `clipboard.read` and `clipboard.write`, so a
            // sprout that declared one can't use the other.
            Value::Array(accesses) if name == "clipboard" => {
                for access in accesses.iter().filter_map(Value::as_str) {
                    out.insert(format!("clipboard.{access}"));
                }
            }
            // `process = ["storage"]` also lets the sprout run a program from its own storage.
            Value::Array(programs)
                if name == "process" && programs.iter().any(|p| p.as_str() == Some("storage")) =>
            {
                out.insert(name.clone());
                out.insert("process.storage".to_owned());
            }
            Value::Object(scopes) if name == "fs" || name == "system" || name == "ui" => {
                for (access, scope) in scopes {
                    let declared = match scope {
                        Value::Array(list) => !list.is_empty(),
                        Value::Bool(on) => *on,
                        _ => false,
                    };
                    if declared {
                        out.insert(format!("{name}.{access}"));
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
pub(crate) fn sidecar_command_for_this_machine(command: &Value) -> Option<Vec<String>> {
    let line = match command {
        Value::String(line) => line.as_str(),
        Value::Object(by_target) => by_target.get(current_target())?.as_str()?,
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
api = "^0.7"
license = "MIT"

[sidecar]
command = "node sidecar.mjs"

[[parts]]
id = "list"
permissions = { fs = { read = ["project"], write = ["project"] }, terminal = true, process = [] }

[[contributes.views]]
id = "list"
part = "list"
entry = "views/index.html"
"#;

    #[test]
    fn us7_the_dev_manifest_reads_id_views_sidecar_and_permissions() {
        let manifest = DevManifest::parse(SAMPLE, "sprout.toml").expect("parses");
        assert_eq!(manifest.id, "srctool.sample-notes");
        assert_eq!(manifest.api.as_deref(), Some("^0.7"));
        assert_eq!(manifest.permissions, ["fs.read", "fs.write", "terminal"]);
        assert_eq!(
            manifest.views,
            [View {
                id: "list".into(),
                entry: "views/index.html".into(),
                area: None,
            }]
        );
        assert!(manifest.sidecar);
        assert_eq!(
            manifest.sidecar_command,
            Some(vec!["node".into(), "sidecar.mjs".into()])
        );
    }

    #[test]
    fn us7_permissions_are_the_union_over_the_parts() {
        let text = "id = \"a.b\"\nname = \"B\"\nversion = \"1.0.0\"\napi = \"^0.7\"\nlicense = \"MIT\"\n[[parts]]\nid = \"x\"\npermissions = { secrets = [\"token\"] }\n[[parts]]\nid = \"y\"\npermissions = { fs = { write = [\"project\"] } }\n";
        assert_eq!(
            DevManifest::parse(text, "m").expect("parses").permissions,
            ["fs.write", "secrets"]
        );
    }

    #[test]
    fn us7_clipboard_read_and_write_are_separate_permissions() {
        let text = "id = \"a.b\"\nname = \"B\"\nversion = \"1.0.0\"\napi = \"^0.7\"\nlicense = \"MIT\"\n[[parts]]\nid = \"x\"\npermissions = { clipboard = [\"read\"] }\n[[parts]]\nid = \"y\"\npermissions = { clipboard = [\"write\"] }\n";
        assert_eq!(
            DevManifest::parse(text, "m").expect("parses").permissions,
            ["clipboard.read", "clipboard.write"]
        );
    }

    #[test]
    fn us7_process_storage_is_its_own_permission_beside_process() {
        let text = "id = \"a.b\"\nname = \"B\"\nversion = \"1.0.0\"\napi = \"^0.7\"\nlicense = \"MIT\"\n[[parts]]\nid = \"x\"\npermissions = { process = [\"git\"] }\n[[parts]]\nid = \"y\"\npermissions = { process = [\"storage\"] }\n";
        assert_eq!(
            DevManifest::parse(text, "m").expect("parses").permissions,
            ["process", "process.storage"]
        );
    }

    #[test]
    fn us7_a_sidecar_command_can_be_a_table_per_target() {
        let text = format!(
            "id = \"a.b\"\nname = \"B\"\nversion = \"1.0.0\"\napi = \"^0.7\"\nlicense = \"MIT\"\n[sidecar.command]\n\"{}\" = \"bin/side --flag\"\n",
            current_target()
        );
        let manifest = DevManifest::parse(&text, "m").expect("parses");
        assert_eq!(
            manifest.sidecar_command,
            Some(vec!["bin/side".into(), "--flag".into()])
        );
    }

    #[test]
    fn us7_an_invalid_manifest_doesnt_run_and_lists_what_is_wrong() {
        let error = DevManifest::parse("name = \"B\"\nversion = \"1\"\n", "sprout.toml")
            .expect_err("no id");
        let message = error.to_string();
        assert!(
            message.contains("sprout.toml isn't a valid manifest"),
            "{message}"
        );
        assert!(message.contains("missing required key `id`"), "{message}");
        assert!(DevManifest::parse("id = [", "sprout.toml").is_err());
    }

    #[test]
    fn us7_a_view_only_sprout_has_no_sidecar() {
        let text =
            "id = \"a.b\"\nname = \"B\"\nversion = \"1.0.0\"\napi = \"^0.7\"\nlicense = \"MIT\"\n";
        let manifest = DevManifest::parse(text, "m").expect("parses");
        assert!(!manifest.sidecar);
        assert_eq!(manifest.sidecar_command, None);
    }
}
