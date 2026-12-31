// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `sprout validate`: the manifest's schema and cross-key checks (croft-protocol), plus the
//! checks that need the sprout's folder: the files it names must exist (FR-60).

use std::path::{Component, Path};

use croft_protocol::manifest::{Report, Severity, validate_toml};
use serde_json::Value;

use crate::manifest::sidecar_command_for_this_machine;

/// What validating a sprout's folder found.
#[derive(Debug)]
pub struct Validated {
    pub report: Report,
    /// `id version`, when the manifest could be read far enough to name it.
    pub name: Option<String>,
}

/// Validates the sprout in `dir`: `sprout.toml`, then the files it points at.
pub fn validate_dir(dir: &Path) -> Validated {
    let path = dir.join("sprout.toml");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => {
            let mut report = Report::default();
            report.push(
                Severity::Error,
                "manifest",
                format!("couldn't read {}: {error}", path.display()),
            );
            return Validated { report, name: None };
        }
    };
    let (mut report, value) = validate_toml(&text);
    let name = value.as_ref().and_then(|value| {
        Some(format!(
            "{} {}",
            value.get("id")?.as_str()?,
            value.get("version")?.as_str()?
        ))
    });
    if let Some(value) = value.as_ref().filter(|_| report.is_valid()) {
        check_files(dir, value, &mut report);
    }
    report
        .diagnostics
        .sort_by(|a, b| (a.severity, &a.path, &a.message).cmp(&(b.severity, &b.path, &b.message)));
    Validated { report, name }
}

/// A path inside the sprout: relative, and never climbing out of it.
fn inside(dir: &Path, relative: &str) -> Result<std::path::PathBuf, &'static str> {
    let path = Path::new(relative);
    // `/etc/x` has a root but no drive letter, so Windows doesn't call it absolute: refuse roots too.
    if path.is_absolute()
        || path.has_root()
        || path.components().any(|part| {
            matches!(
                part,
                Component::ParentDir | Component::Prefix(_) | Component::RootDir
            )
        })
    {
        return Err("must be a path inside the sprout's folder, without `..`");
    }
    Ok(dir.join(path))
}

fn check_files(dir: &Path, manifest: &Value, report: &mut Report) {
    let mut require = |at: String, relative: &str| match inside(dir, relative) {
        Err(why) => report.push(Severity::Error, at, format!("`{relative}` {why}")),
        Ok(path) if !path.is_file() => report.push(
            Severity::Error,
            at,
            format!(
                "`{relative}` doesn't exist (paths are relative to the folder with sprout.toml)"
            ),
        ),
        Ok(_) => {}
    };

    if let Some(icon) = manifest.get("icon").and_then(Value::as_str) {
        require("icon".to_owned(), icon);
    }
    if let Some(art) = manifest.get("icon_art").and_then(Value::as_str) {
        require("icon_art".to_owned(), art);
    }
    let contributes = manifest.get("contributes");
    for (index, view) in contributes
        .and_then(|c| c.get("views"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        if let Some(entry) = view.get("entry").and_then(Value::as_str) {
            require(format!("contributes.views[{index}].entry"), entry);
        }
    }
    for (index, companion) in contributes
        .and_then(|c| c.get("companions"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        if let Some(icon) = companion.get("icon").and_then(Value::as_str) {
            require(format!("contributes.companions[{index}].icon"), icon);
        }
    }
    for (index, tool) in contributes
        .and_then(|c| c.get("mcpTools"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        if let Some(input) = tool.get("input").and_then(Value::as_str) {
            require(format!("contributes.mcpTools[{index}].input"), input);
        }
    }

    // A sidecar that's a file in the sprout may not be built yet: a warning, not an error.
    if let Some(command) = manifest
        .get("sidecar")
        .and_then(|sidecar| sidecar.get("command"))
        .and_then(sidecar_command_for_this_machine)
        && let Some(program) = command.first()
        && (program.contains('/') || program.contains('\\'))
        && let Ok(path) = inside(dir, program)
        && !path.exists()
    {
        report.push(
            Severity::Warning,
            "sidecar.command",
            format!("`{program}` doesn't exist yet: build the sidecar before `sprout dev` or `sprout pack`"),
        );
    }
}
