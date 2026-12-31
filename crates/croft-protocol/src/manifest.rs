// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Reading and validating `sprout.toml` (FR-60): the schema in `schema/manifest.json`,
//! then the checks a schema can't express (references between parts, views and commands,
//! SemVer, duplicates). Used by `sprout validate`, by `sprout dev`, and by the host's
//! installer (L1-5).
//!
//! Every problem is a [`Diagnostic`] with the path of the key it's about, a message that says
//! what to change, and a severity: errors stop an install, warnings (a wide permission, an
//! `api` range this tooling doesn't serve) don't.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use jsonschema::error::ValidationErrorKind;
use serde_json::Value;

/// The manifest's JSON Schema.
pub const SCHEMA: &str = include_str!("../schema/manifest.json");

/// The part a sprout without `[[parts]]` implicitly has.
pub const IMPLICIT_PART: &str = "main";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    /// The key the problem is about, like `parts[1].permissions.fs`; `manifest` for the whole file.
    pub path: String,
    pub message: String,
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let level = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        write!(f, "{level}: {}: {}", self.path, self.message)
    }
}

/// What validating a manifest found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub diagnostics: Vec<Diagnostic>,
}

impl Report {
    pub fn errors(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
    }

    pub fn warnings(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Warning)
    }

    pub fn is_valid(&self) -> bool {
        self.errors().next().is_none()
    }

    pub fn push(
        &mut self,
        severity: Severity,
        path: impl Into<String>,
        message: impl Into<String>,
    ) {
        self.diagnostics.push(Diagnostic {
            severity,
            path: path.into(),
            message: message.into(),
        });
    }

    fn error(&mut self, path: impl Into<String>, message: impl Into<String>) {
        self.push(Severity::Error, path, message);
    }

    fn warning(&mut self, path: impl Into<String>, message: impl Into<String>) {
        self.push(Severity::Warning, path, message);
    }

    /// Errors first, then warnings, each in key order, so output is stable.
    fn sort(&mut self) {
        self.diagnostics.sort_by(|a, b| {
            (a.severity, &a.path, &a.message).cmp(&(b.severity, &b.path, &b.message))
        });
        self.diagnostics.dedup();
    }
}

/// Parses `sprout.toml` text and validates it. The value is `None` when it isn't TOML.
pub fn validate_toml(text: &str) -> (Report, Option<Value>) {
    match toml::from_str::<Value>(text) {
        Ok(value) => (validate(&value), Some(value)),
        Err(error) => {
            let mut report = Report::default();
            report.error("manifest", format!("not valid TOML: {}", error.message()));
            (report, None)
        }
    }
}

/// Validates a manifest already read into JSON.
pub fn validate(manifest: &Value) -> Report {
    let mut report = Report::default();
    // ADR-71: Croft draws no file tree, so `[workbench] fileTree` is gone from the schema. A
    // sprout that still sets it keeps installing: the key is dropped before the schema sees it
    // and a warning says it is ignored.
    let mut stripped;
    let mut manifest = manifest;
    if manifest.pointer("/workbench/fileTree").is_some() {
        stripped = manifest.clone();
        if let Some(bench) = stripped.get_mut("workbench").and_then(Value::as_object_mut) {
            bench.remove("fileTree");
        }
        report.warning(
            "workbench.fileTree",
            "ignored: Croft draws no file tree (ADR-71), so this key does nothing; a sprout that wants a tree draws its own. Remove it",
        );
        manifest = &stripped;
    }
    // The schema is part of this crate; a failure to read it is a bug, reported as such.
    let Ok(schema) = serde_json::from_str::<Value>(SCHEMA) else {
        report.error(
            "manifest",
            "the built-in manifest schema is broken (a bug in croft-protocol)",
        );
        return report;
    };
    let validator = match jsonschema::validator_for(&schema) {
        Ok(validator) => validator,
        Err(error) => {
            report.error(
                "manifest",
                format!("the built-in manifest schema doesn't compile: {error}"),
            );
            return report;
        }
    };
    for error in validator.iter_errors(manifest) {
        let segments: Vec<String> = error
            .instance_path()
            .as_str()
            .split('/')
            .skip(1)
            .map(unescape)
            .collect();
        schema_diagnostic(
            &mut report,
            &schema,
            manifest,
            &segments,
            error.kind(),
            &error.to_string(),
        );
    }
    // Checks across keys only make sense on a manifest that has the right shape.
    if report.is_valid() {
        semantic_checks(&mut report, manifest);
    }
    report.sort();
    report
}

fn unescape(segment: &str) -> String {
    segment.replace("~1", "/").replace("~0", "~")
}

/// `["parts", "0", "permissions"]` as `parts[0].permissions`.
fn join_path(segments: &[String]) -> String {
    if segments.is_empty() {
        return "manifest".to_owned();
    }
    let mut out = String::new();
    for segment in segments {
        if segment.bytes().all(|b| b.is_ascii_digit()) {
            out.push_str(&format!("[{segment}]"));
        } else {
            if !out.is_empty() {
                out.push('.');
            }
            out.push_str(segment);
        }
    }
    out
}

/// The schema node for an instance path, following `$ref`s.
fn schema_at<'a>(root: &'a Value, segments: &[String]) -> Option<&'a Value> {
    let mut node = resolve(root, root)?;
    for segment in segments {
        node = if segment.bytes().all(|b| b.is_ascii_digit()) {
            resolve(root, node.get("items")?)?
        } else if let Some(property) = node.get("properties").and_then(|p| p.get(segment)) {
            resolve(root, property)?
        } else {
            resolve(root, node.get("additionalProperties")?)?
        };
    }
    Some(node)
}

fn resolve<'a>(root: &'a Value, node: &'a Value) -> Option<&'a Value> {
    match node.get("$ref").and_then(Value::as_str) {
        Some(reference) => root.pointer(reference.strip_prefix('#')?),
        None => Some(node),
    }
}

fn known_keys(schema: &Value, segments: &[String]) -> Vec<String> {
    schema_at(schema, segments)
        .and_then(|node| node.get("properties"))
        .and_then(Value::as_object)
        .map(|properties| properties.keys().cloned().collect())
        .unwrap_or_default()
}

fn json_type(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "a boolean",
        Value::Number(_) => "a number",
        Value::String(_) => "a string",
        Value::Array(_) => "an array",
        Value::Object(_) => "a table",
    }
}

fn schema_diagnostic(
    report: &mut Report,
    schema: &Value,
    manifest: &Value,
    segments: &[String],
    kind: &ValidationErrorKind,
    library_message: &str,
) {
    let path = join_path(segments);
    let describe = || {
        schema_at(schema, segments)
            .and_then(|node| node.get("description"))
            .and_then(Value::as_str)
            .map(|text| format!(" ({text})"))
            .unwrap_or_default()
    };
    let instance = segments
        .iter()
        .try_fold(manifest, |value, segment| match value {
            Value::Array(items) => segment
                .parse::<usize>()
                .ok()
                .and_then(|index| items.get(index)),
            other => other.get(segment),
        });
    match kind {
        ValidationErrorKind::Required { property } => {
            let key = property.as_str().unwrap_or("?");
            report.error(
                &path,
                format!(
                    "missing required key `{key}`{}",
                    describe_key(schema, segments, key)
                ),
            );
        }
        ValidationErrorKind::AdditionalProperties { unexpected } => {
            for key in unexpected {
                let at = join_path(&[segments, std::slice::from_ref(key)].concat());
                report.error(&at, unknown_key_message(schema, segments, key));
            }
        }
        ValidationErrorKind::Enum { options } => {
            let options: Vec<String> = options
                .as_array()
                .map(|list| {
                    list.iter()
                        .map(|option| {
                            option
                                .as_str()
                                .map_or_else(|| option.to_string(), |s| format!("`{s}`"))
                        })
                        .collect()
                })
                .unwrap_or_default();
            let got = instance
                .map(|value| {
                    format!(
                        ", not `{}`",
                        value
                            .as_str()
                            .map_or_else(|| value.to_string(), str::to_owned)
                    )
                })
                .unwrap_or_default();
            report.error(&path, format!("must be one of {}{got}", options.join(", ")));
        }
        ValidationErrorKind::Type { .. } => {
            let found = instance.map(json_type).unwrap_or("something else");
            let hint = if segments == ["parts"] && instance.is_some_and(Value::is_object) {
                " Write one `[[parts]]` entry per part, each with an `id`."
            } else {
                ""
            };
            report.error(
                &path,
                format!(
                    "has the wrong type: found {found}{}.{hint}",
                    expected_type(schema, segments)
                ),
            );
        }
        ValidationErrorKind::MinLength { .. } => {
            report.error(&path, format!("must not be empty{}", describe()))
        }
        ValidationErrorKind::Pattern { .. } => {
            let value = instance.and_then(Value::as_str).unwrap_or("");
            report.error(
                &path,
                format!("`{value}` isn't in the expected form{}", describe()),
            );
        }
        ValidationErrorKind::OneOfNotValid { .. }
        | ValidationErrorKind::OneOfMultipleValid { .. } => {
            report.error(&path, format!("isn't in the expected form{}", describe()));
        }
        _ => report.error(&path, library_message.to_owned()),
    }
}

fn describe_key(schema: &Value, segments: &[String], key: &str) -> String {
    let mut at = segments.to_vec();
    at.push(key.to_owned());
    schema_at(schema, &at)
        .and_then(|node| node.get("description"))
        .and_then(Value::as_str)
        .map(|text| format!(" ({text})"))
        .unwrap_or_default()
}

fn expected_type(schema: &Value, segments: &[String]) -> String {
    match schema_at(schema, segments)
        .and_then(|node| node.get("type"))
        .and_then(Value::as_str)
    {
        Some("string") => ", expected a string".to_owned(),
        Some("array") => ", expected an array".to_owned(),
        Some("object") => ", expected a table".to_owned(),
        Some("boolean") => ", expected true or false".to_owned(),
        Some("integer") => ", expected a whole number".to_owned(),
        _ => String::new(),
    }
}

fn unknown_key_message(schema: &Value, segments: &[String], key: &str) -> String {
    // The most common mistake gets its own answer: permissions belong to a part.
    if segments.is_empty() && key == "permissions" {
        return "unknown key `permissions`: permissions belong to a part. Write `permissions = { ... }` on a `[[parts]]` entry, so turning the part off drops them".to_owned();
    }
    let known = known_keys(schema, segments);
    match suggest(key, known.iter().map(String::as_str)) {
        Some(close) => format!("unknown key `{key}`. Did you mean `{close}`?"),
        None if known.is_empty() => format!("unknown key `{key}`"),
        None => format!(
            "unknown key `{key}`. Known keys: {}",
            known
                .iter()
                .map(|k| format!("`{k}`"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// The candidate closest to `word`, if it's close enough to be a typo.
fn suggest<'a>(word: &str, candidates: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let limit = (word.chars().count() / 3).clamp(1, 3);
    candidates
        .into_iter()
        .map(|candidate| {
            (
                edit_distance(&word.to_lowercase(), &candidate.to_lowercase()),
                candidate,
            )
        })
        .filter(|(distance, _)| *distance <= limit)
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, candidate)| candidate)
}

fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut previous = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let current = row[j + 1];
            row[j + 1] = (previous + usize::from(ca != cb))
                .min(row[j] + 1)
                .min(current + 1);
            previous = current;
        }
    }
    row[b.len()]
}

// ---- Checks across keys --------------------------------------------------------------------

fn strings(value: Option<&Value>) -> impl Iterator<Item = &str> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

fn semantic_checks(report: &mut Report, manifest: &Value) {
    let text = |key: &str| {
        manifest
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
    };

    if let Err(error) = semver::Version::parse(text("version")) {
        report.error(
            "version",
            format!(
                "`{}` isn't a SemVer version like 0.1.0: {error}",
                text("version")
            ),
        );
    }
    let extension = text("kind") == "extension";
    if extension && text("extends").is_empty() {
        report.error(
            "extends",
            "an extension says which interface it extends, for example `extends = \"srctool.tend/language@1\"`",
        );
    }
    if !extension && manifest.get("extends").is_some() {
        report.error(
            "extends",
            "only `kind = \"extension\"` can extend an interface",
        );
    }
    match semver::VersionReq::parse(text("api")) {
        Err(error) => report.error(
            "api",
            format!("`{}` isn't a SemVer range like ^0.6: {error}", text("api")),
        ),
        Ok(range) => {
            // A 0.6 to 0.8 host refuses the whole manifest over a key it doesn't know.
            let older =
                (6..=8).any(|minor| range.matches(&semver::Version::new(0, minor, u64::MAX)));
            if older && manifest.get("icon_art").is_some() {
                report.warning(
                    "api",
                    "icon_art needs api = \"^0.9\": older hosts refuse a manifest that has it",
                );
            }
            // A host before 0.12 refuses a companion that has an `icon` key.
            let before_glyphs =
                (6..=11).any(|minor| range.matches(&semver::Version::new(0, minor, u64::MAX)));
            if before_glyphs
                && manifest
                    .pointer("/contributes/companions")
                    .and_then(Value::as_array)
                    .is_some_and(|list| list.iter().any(|c| c.get("icon").is_some()))
            {
                report.warning(
                    "api",
                    "a companion's icon needs api = \"^0.12\": older hosts refuse a manifest that has it",
                );
            }
            if before_glyphs
                && manifest
                    .pointer("/contributes/windows")
                    .and_then(Value::as_array)
                    .is_some_and(|list| !list.is_empty())
            {
                report.warning(
                    "api",
                    "a tool window needs api = \"^0.12\": older hosts refuse a manifest that has it",
                );
            }
            let served = crate::api_version();
            if !crate::handshake::serves(&range, &served) {
                report.warning("api", format!("`{}` doesn't match plugin API {served}, the version these tools serve, so a host that serves it would refuse this sprout", text("api")));
            }
        }
    }
    if manifest.get("forked_from").and_then(Value::as_str) == Some(text("id")) {
        report.error(
            "forked_from",
            "a sprout can't be a fork of itself: give the fork its own `id` (ADR-20)",
        );
    }

    // Parts.
    let parts: Vec<&Value> = manifest
        .get("parts")
        .and_then(Value::as_array)
        .map(|p| p.iter().collect())
        .unwrap_or_default();
    let mut part_ids: Vec<&str> = Vec::new();
    for (index, part) in parts.iter().enumerate() {
        let id = part.get("id").and_then(Value::as_str).unwrap_or_default();
        if part_ids.contains(&id) {
            report.error(
                format!("parts[{index}].id"),
                format!("there are two parts called `{id}`"),
            );
        }
        part_ids.push(id);
    }
    if part_ids.is_empty() {
        part_ids.push(IMPLICIT_PART);
    }
    for (index, part) in parts.iter().enumerate() {
        let id = part.get("id").and_then(Value::as_str).unwrap_or_default();
        for (n, needed) in strings(part.get("needs")).enumerate() {
            let at = format!("parts[{index}].needs[{n}]");
            if needed == id {
                report.error(at, format!("part `{id}` can't need itself"));
            } else if !part_ids.contains(&needed) {
                report.error(&at, unknown_reference("part", needed, &part_ids));
            }
        }
        wide_permissions(
            report,
            &format!("parts[{index}].permissions"),
            part.get("permissions"),
        );
    }
    if let Some(cycle) = needs_cycle(&parts) {
        report.error(
            "parts",
            format!("parts need each other in a circle: {}", cycle.join(" -> ")),
        );
    }

    // Contributions.
    let contributes = manifest.get("contributes").and_then(Value::as_object);
    let mut seen: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (point, items) in contributes.into_iter().flatten() {
        let Some(items) = items.as_array() else {
            continue;
        };
        for (index, item) in items.iter().enumerate() {
            let at = format!("contributes.{point}[{index}]");
            if let Some(part) = item.get("part").and_then(Value::as_str)
                && !part_ids.contains(&part)
            {
                report.error(
                    format!("{at}.part"),
                    unknown_reference("part", part, &part_ids),
                );
            }
            let identity_key = match point.as_str() {
                "mcpTools" => "name",
                _ => "id",
            };
            if matches!(
                point.as_str(),
                "views" | "commands" | "switchers" | "mcpTools" | "systemActions"
            ) && let Some(id) = item.get(identity_key).and_then(Value::as_str)
            {
                let used = seen
                    .entry(match point.as_str() {
                        "views" => "views",
                        "commands" => "commands",
                        "switchers" => "switchers",
                        "mcpTools" => "mcpTools",
                        _ => "systemActions",
                    })
                    .or_default();
                if used.contains(&id) {
                    report.error(
                        format!("{at}.{identity_key}"),
                        format!("there are two {point} called `{id}`"),
                    );
                }
                used.push(id);
            }
        }
    }
    let ids = |point: &str, key: &str| -> Vec<&str> {
        contributes
            .and_then(|c| c.get(point))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|item| item.get(key).and_then(Value::as_str))
            .collect()
    };
    let views = ids("views", "id");
    let switchers = ids("switchers", "id");
    for (n, window) in contributes
        .and_then(|c| c.get("windows"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        if let Some(view) = window.get("view").and_then(Value::as_str)
            && !views.contains(&view)
        {
            report.error(
                format!("contributes.windows[{n}].view"),
                unknown_reference("view", view, &views),
            );
        }
    }

    for (n, entry) in strings(manifest.get("workbench").and_then(|w| w.get("layout"))).enumerate() {
        let view = entry.split_once(':').map_or(entry, |(_, view)| view);
        if !views.contains(&view) {
            report.error(
                format!("workbench.layout[{n}]"),
                unknown_reference("view", view, &views),
            );
        }
    }
    let layouts = contributes
        .and_then(|c| c.get("workbench"))
        .and_then(|w| w.get("layouts"))
        .and_then(Value::as_array);
    for (n, layout) in layouts.into_iter().flatten().enumerate() {
        for key in ["views", "compact"] {
            for (m, entry) in strings(layout.get(key)).enumerate() {
                let view = entry.split_once(':').map_or(entry, |(_, view)| view);
                if !views.contains(&view) {
                    report.error(
                        format!("contributes.workbench.layouts[{n}].{key}[{m}]"),
                        unknown_reference("view", view, &views),
                    );
                }
            }
        }
    }
    let commands = ids("commands", "id");
    for (index, entry) in contributes
        .and_then(|c| c.get("settings"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        let kind = entry.get("kind").and_then(Value::as_str);
        if let Some(kind) = kind.filter(|k| SETTING_KINDS.contains(k)) {
            check_setting(report, index, kind, entry);
            continue;
        }
        if kind != Some("button") {
            continue;
        }
        if let Some(command) = entry.get("command").and_then(Value::as_str)
            && !commands.contains(&command)
        {
            report.error(
                format!("contributes.settings[{index}].command"),
                unknown_reference("command", command, &commands),
            );
        }
    }
    for (index, item) in contributes
        .and_then(|c| c.get("statusItems"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        if let Some(command) = item.get("command").and_then(Value::as_str)
            && !commands.contains(&command)
        {
            report.error(
                format!("contributes.statusItems[{index}].command"),
                unknown_reference("command", command, &commands),
            );
        }
    }
    // The sidecar is one per sprout, so "a part with a sidecar" means the sprout has the table.
    if manifest.get("sidecar").is_none() {
        for point in ["startActions", "statusItems"] {
            for (index, item) in contributes
                .and_then(|c| c.get(point))
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .enumerate()
            {
                if item.get("kind").and_then(Value::as_str) == Some("sidecar") {
                    report.error(
                        format!("contributes.{point}[{index}]"),
                        "`kind = \"sidecar\"` needs a `[sidecar]` table: this sprout has none",
                    );
                }
            }
        }
    }
    for (index, menu) in contributes
        .and_then(|c| c.get("menus"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        let at = format!("contributes.menus[{index}]");
        match (
            menu.get("command").is_some(),
            menu.get("switcher").and_then(Value::as_str),
        ) {
            (true, Some(_)) | (false, None) => report.error(
                &at,
                "a menu item has either a `command` or a `switcher`, not both and not neither",
            ),
            (false, Some(switcher)) if !switchers.contains(&switcher) => {
                report.error(
                    format!("{at}.switcher"),
                    unknown_reference("switcher", switcher, &switchers),
                );
            }
            _ => {}
        }
    }
}

fn unknown_reference(what: &str, name: &str, known: &[&str]) -> String {
    match suggest(name, known.iter().copied()) {
        Some(close) => format!("there is no {what} `{name}`. Did you mean `{close}`?"),
        None if known.is_empty() => format!("there is no {what} `{name}`: none is declared"),
        None => format!(
            "there is no {what} `{name}`. Declared: {}",
            known
                .iter()
                .map(|k| format!("`{k}`"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// A circle in the `needs` graph, as the names along it.
fn needs_cycle<'a>(parts: &[&'a Value]) -> Option<Vec<&'a str>> {
    let graph: BTreeMap<&str, Vec<&str>> = parts
        .iter()
        .filter_map(|part| {
            Some((
                part.get("id")?.as_str()?,
                strings(part.get("needs")).collect(),
            ))
        })
        .collect();
    fn visit<'a>(
        node: &'a str,
        graph: &BTreeMap<&'a str, Vec<&'a str>>,
        path: &mut Vec<&'a str>,
        done: &mut BTreeSet<&'a str>,
    ) -> Option<Vec<&'a str>> {
        if let Some(at) = path.iter().position(|seen| *seen == node) {
            let mut cycle = path[at..].to_vec();
            cycle.push(node);
            return Some(cycle);
        }
        if done.contains(node) {
            return None;
        }
        path.push(node);
        for next in graph.get(node).into_iter().flatten() {
            if *next != node
                && let Some(cycle) = visit(next, graph, path, done)
            {
                return Some(cycle);
            }
        }
        path.pop();
        done.insert(node);
        None
    }
    let mut done = BTreeSet::new();
    graph
        .keys()
        .find_map(|start| visit(start, &graph, &mut Vec::new(), &mut done))
}

const SHELLS_AND_INTERPRETERS: &[&str] = &[
    "sh",
    "bash",
    "zsh",
    "fish",
    "dash",
    "ksh",
    "csh",
    "tcsh",
    "cmd",
    "powershell",
    "pwsh",
    "python",
    "python3",
    "node",
    "deno",
    "bun",
    "ruby",
    "perl",
    "php",
    "lua",
];

/// Whether a program, named or by path, can run anything it is handed.
#[must_use]
pub fn is_shell_or_interpreter(program: &str) -> bool {
    let name = program.rsplit(['/', '\\']).next().unwrap_or(program);
    let name = name.to_ascii_lowercase();
    SHELLS_AND_INTERPRETERS.contains(&name.trim_end_matches(".exe"))
}

/// Wide permissions are flagged at install (Security and Permissions); `sprout validate` says so first.
fn wide_permissions(report: &mut Report, at: &str, permissions: Option<&Value>) {
    let Some(permissions) = permissions else {
        return;
    };
    for access in ["read", "write"] {
        for scope in strings(permissions.get("fs").and_then(|fs| fs.get(access))) {
            if scope != "project" && scope != "storage" {
                report.warning(format!("{at}.fs.{access}"), format!("`{scope}` is outside the project and the sprout's own storage: the installer flags it as a wide permission"));
            }
        }
    }
    if permissions
        .get("system")
        .and_then(|system| system.get("open"))
        .and_then(Value::as_bool)
        == Some(true)
    {
        report.warning(
            format!("{at}.system.open"),
            "opens files in the OS's default apps: the installer flags it as a wide permission",
        );
    }
    for program in strings(permissions.get("process")) {
        if is_shell_or_interpreter(program) {
            report.warning(format!("{at}.process"), format!("`{program}` is a shell or interpreter: the installer flags it, because it can run anything"));
        }
    }
    if strings(permissions.get("network")).any(|host| host == "*") {
        report.warning(
            format!("{at}.network"),
            "`*` allows every host: the installer flags it; name the hosts instead",
        );
    }
}

/// The kinds of setting that hold a value (srctool/croft#252), beside the `button`.
const SETTING_KINDS: [&str; 5] = ["number", "text", "path", "choice", "switch"];

/// What the schema can't say: the default is of the kind's type, a number's range holds together
/// and its default is in it, a choice's default is one of its options.
fn check_setting(report: &mut Report, index: usize, kind: &str, entry: &Value) {
    let at = |field: &str| format!("contributes.settings[{index}].{field}");
    let Some(default) = entry.get("default") else {
        return; // the schema already reports a missing default
    };
    let wrong = |report: &mut Report, what: &str| {
        report.error(
            at("default"),
            format!("the default of a `{kind}` must be {what}"),
        );
    };
    match kind {
        "number" => {
            let Some(value) = default.as_f64() else {
                return wrong(report, "a number");
            };
            let min = entry.get("min").and_then(Value::as_f64);
            let max = entry.get("max").and_then(Value::as_f64);
            if let (Some(min), Some(max)) = (min, max)
                && min > max
            {
                report.error(at("min"), "`min` is larger than `max`");
            }
            if min.is_some_and(|min| value < min) || max.is_some_and(|max| value > max) {
                report.error(at("default"), "the default is outside `min` and `max`");
            }
        }
        "switch" => {
            if !default.is_boolean() {
                wrong(report, "true or false");
            }
        }
        "choice" => {
            let Some(value) = default.as_str() else {
                return wrong(report, "one of the option values");
            };
            let options = entry.get("options").and_then(Value::as_array);
            let listed = options.is_some_and(|options| {
                options
                    .iter()
                    .any(|o| o.get("value").and_then(Value::as_str) == Some(value))
            });
            if !listed {
                report.error(
                    at("default"),
                    "the default must be one of the option values",
                );
            }
        }
        _ => {
            if !default.is_string() {
                wrong(report, "text");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fr60_the_schema_is_valid_json_and_compiles() {
        let schema: Value = serde_json::from_str(SCHEMA).expect("JSON");
        assert!(jsonschema::validator_for(&schema).is_ok());
    }

    #[test]
    fn fr60_edit_distance_and_suggestions_find_typos() {
        assert_eq!(edit_distance("kitten", "sitting"), 3);
        assert_eq!(suggest("licence", ["license", "name"]), Some("license"));
        assert_eq!(suggest("parts", ["part", "parts"]), Some("parts"));
        assert_eq!(suggest("zzz", ["license", "name"]), None);
    }

    #[test]
    fn fr60_paths_are_written_like_toml_keys() {
        let path = ["parts", "1", "permissions", "fs"].map(String::from);
        assert_eq!(join_path(&path), "parts[1].permissions.fs");
        assert_eq!(join_path(&[]), "manifest");
    }
}
