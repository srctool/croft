// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Plugin API codegen (L0-3).
//!
//! The JSON Schemas in `crates/croft-protocol/schema/api/*.json` are the source of truth
//! (ADR-44, Conventions › Code). This crate:
//!
//! 1. **bundles** them into one document, `schema/api.bundle.json` (one flat set of
//!    definitions, cross-file `$ref`s made local, methods and topics merged, keys sorted);
//! 2. **generates** `crates/croft-protocol/src/generated.rs` from the bundle with typify.
//!
//! `packages/sprout/scripts/generate.mjs` reads the same bundle to write the TypeScript
//! types. Both outputs are checked in; `cargo test` and CI fail when they're stale.
//! Output is deterministic: sorted keys, no timestamps, formatted with prettyplease.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

#[derive(Debug, thiserror::Error)]
pub enum CodegenError {
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("{path}: not valid JSON: {source}")]
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("{0}")]
    Schema(String),
}

/// The files a run writes or checks.
#[derive(Debug, Clone)]
pub struct Paths {
    pub schema_dir: PathBuf,
    pub bundle: PathBuf,
    pub rust: PathBuf,
}

impl Paths {
    /// The paths inside a checkout of `srctool/croft`.
    pub fn in_repo(root: &Path) -> Self {
        let protocol = root.join("crates/croft-protocol");
        Self {
            schema_dir: protocol.join("schema/api"),
            bundle: protocol.join("schema/api.bundle.json"),
            rust: protocol.join("src/generated.rs"),
        }
    }
}

/// The generated files' contents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outputs {
    pub bundle: String,
    pub rust: String,
}

pub fn generate(paths: &Paths) -> Result<Outputs, CodegenError> {
    let bundle = bundle(&paths.schema_dir)?;
    let rust = generate_rust(&bundle)?;
    let mut text = serde_json::to_string_pretty(&bundle).map_err(|source| CodegenError::Json {
        path: paths.bundle.clone(),
        source,
    })?;
    text.push('\n');
    Ok(Outputs { bundle: text, rust })
}

/// Writes the outputs; returns the files that changed.
pub fn write(paths: &Paths) -> Result<Vec<PathBuf>, CodegenError> {
    let outputs = generate(paths)?;
    let mut changed = Vec::new();
    for (path, text) in [
        (&paths.bundle, &outputs.bundle),
        (&paths.rust, &outputs.rust),
    ] {
        if std::fs::read_to_string(path).ok().as_deref() != Some(text) {
            std::fs::write(path, text).map_err(|source| CodegenError::Io {
                path: path.clone(),
                source,
            })?;
            changed.push(path.clone());
        }
    }
    Ok(changed)
}

/// Returns the files whose checked-in content differs from what generation produces.
pub fn stale(paths: &Paths) -> Result<Vec<PathBuf>, CodegenError> {
    let outputs = generate(paths)?;
    Ok([
        (&paths.bundle, &outputs.bundle),
        (&paths.rust, &outputs.rust),
    ]
    .into_iter()
    .filter(|(path, text)| std::fs::read_to_string(path).ok().as_deref() != Some(text.as_str()))
    .map(|(path, _)| path.clone())
    .collect())
}

/// Merges every `*.json` in `schema_dir` into one bundle.
pub fn bundle(schema_dir: &Path) -> Result<Value, CodegenError> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(schema_dir)
        .map_err(|source| CodegenError::Io {
            path: schema_dir.to_owned(),
            source,
        })?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    files.sort();

    let mut definitions: BTreeMap<String, Value> = BTreeMap::new();
    let mut methods: BTreeMap<String, Value> = BTreeMap::new();
    let mut topics: BTreeMap<String, Value> = BTreeMap::new();

    for path in &files {
        let text = std::fs::read_to_string(path).map_err(|source| CodegenError::Io {
            path: path.clone(),
            source,
        })?;
        let mut document: Value =
            serde_json::from_str(&text).map_err(|source| CodegenError::Json {
                path: path.clone(),
                source,
            })?;
        let file_name = file_name(path);
        localize_refs(&mut document, &file_name);
        let Value::Object(mut object) = document else {
            return Err(CodegenError::Schema(format!(
                "{file_name}: must be a JSON object"
            )));
        };
        for (key, target) in [
            ("definitions", &mut definitions),
            ("x-methods", &mut methods),
            ("x-topics", &mut topics),
        ] {
            let Some(Value::Object(entries)) = object.remove(key) else {
                continue;
            };
            for (name, value) in entries {
                if target.insert(name.clone(), value).is_some() {
                    return Err(CodegenError::Schema(format!(
                        "{file_name}: {key} entry {name:?} is defined twice"
                    )));
                }
            }
        }
    }

    check_registry(&definitions, &methods, &topics)?;

    let mut root = Map::new();
    root.insert(
        "$schema".to_owned(),
        Value::from("http://json-schema.org/draft-07/schema#"),
    );
    root.insert("title".to_owned(), Value::from("Croft plugin API v0"));
    root.insert(
        "description".to_owned(),
        Value::from("Generated by tools/codegen from schema/api/*.json. Do not edit."),
    );
    root.insert("definitions".to_owned(), sorted(definitions));
    root.insert("x-methods".to_owned(), sorted(methods));
    root.insert("x-topics".to_owned(), sorted(topics));
    Ok(Value::Object(root))
}

fn sorted(entries: BTreeMap<String, Value>) -> Value {
    Value::Object(entries.into_iter().collect())
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// `common.json#/definitions/Uri` and `#/definitions/Uri` both become `#/definitions/Uri`.
fn localize_refs(value: &mut Value, _file: &str) {
    match value {
        Value::Object(map) => {
            for (key, child) in map.iter_mut() {
                if key == "$ref"
                    && let Value::String(target) = child
                    && let Some((_, pointer)) = target.split_once('#')
                {
                    *target = format!("#{pointer}");
                } else {
                    localize_refs(child, _file);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|item| localize_refs(item, _file)),
        _ => {}
    }
}

const METHOD_KINDS: &[&str] = &["request", "notification"];
const DIRECTIONS: &[&str] = &["sprout-to-host", "host-to-sprout", "both"];

/// Every `$ref`, method type and topic payload must name a definition.
fn check_registry(
    definitions: &BTreeMap<String, Value>,
    methods: &BTreeMap<String, Value>,
    topics: &BTreeMap<String, Value>,
) -> Result<(), CodegenError> {
    let fail = |message: String| Err(CodegenError::Schema(message));
    let mut refs = Vec::new();
    for (name, definition) in definitions {
        collect_refs(definition, &mut refs);
        for target in refs.drain(..) {
            let Some(local) = target.strip_prefix("#/definitions/") else {
                return fail(format!("definition {name}: unsupported $ref {target:?}"));
            };
            if !definitions.contains_key(local) {
                return fail(format!("definition {name}: $ref to unknown {local:?}"));
            }
        }
    }
    for (method, info) in methods {
        let field = |key: &str| info.get(key).and_then(Value::as_str);
        if !field("kind").is_some_and(|kind| METHOD_KINDS.contains(&kind)) {
            return fail(format!(
                "method {method}: kind must be one of {METHOD_KINDS:?}"
            ));
        }
        if !field("direction").is_some_and(|dir| DIRECTIONS.contains(&dir)) {
            return fail(format!(
                "method {method}: direction must be one of {DIRECTIONS:?}"
            ));
        }
        for key in ["params", "result"] {
            if let Some(name) = field(key)
                && !definitions.contains_key(name)
            {
                return fail(format!(
                    "method {method}: {key} names unknown definition {name:?}"
                ));
            }
        }
        if field("kind") == Some("notification") && info.get("result").is_some() {
            return fail(format!("method {method}: a notification has no result"));
        }
        if field("kind") == Some("request") && info.get("result").is_none() {
            return fail(format!("method {method}: a request needs a result"));
        }
    }
    for (topic, payload) in topics {
        if !payload
            .as_str()
            .is_some_and(|name| definitions.contains_key(name))
        {
            return fail(format!("topic {topic}: payload names no definition"));
        }
    }
    Ok(())
}

fn collect_refs(value: &Value, refs: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                match (key.as_str(), child) {
                    ("$ref", Value::String(target)) => refs.push(target.clone()),
                    _ => collect_refs(child, refs),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|item| collect_refs(item, refs)),
        _ => {}
    }
}

/// Rust types for every definition, plus the method and topic tables.
pub fn generate_rust(bundle: &Value) -> Result<String, CodegenError> {
    let mut root = bundle.clone();
    if let Value::Object(map) = &mut root {
        map.retain(|key, _| !key.starts_with("x-"));
    }
    let schema: schemars::schema::RootSchema =
        serde_json::from_value(root).map_err(|source| CodegenError::Json {
            path: PathBuf::from("api.bundle.json"),
            source,
        })?;
    let settings = typify::TypeSpaceSettings::default();
    let mut space = typify::TypeSpace::new(&settings);
    space
        .add_root_schema(schema)
        .map_err(|err| CodegenError::Schema(format!("typify: {err}")))?;
    let tokens = space
        .to_stream()
        .map_err(|err| CodegenError::Schema(format!("typify: {err}")))?;
    let file = syn::parse2::<syn::File>(tokens)
        .map_err(|err| CodegenError::Schema(format!("generated code didn't parse: {err}")))?;
    let types = prettyplease::unparse(&file);

    let mut out = String::new();
    out.push_str(HEADER);
    out.push_str(&types);
    out.push_str(REGISTRY_TYPES);
    out.push_str(&registry_tables(bundle));
    Ok(out)
}

const HEADER: &str = "\
// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Plugin API v0 types, generated from `schema/api/*.json` by `tools/codegen`.
//! Do not edit: run `cargo run -p croft-codegen` and commit the result. CI fails when
//! this file is stale.

#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
#![allow(unused_imports, dead_code, unreachable_pub)]

";

const REGISTRY_TYPES: &str = "
/// Whether a method expects an answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MethodKind {
    Request,
    Notification,
}

/// Who may send a method.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// A sprout (view or sidecar) calls the host.
    SproutToHost,
    /// The host calls the sprout.
    HostToSprout,
    /// Either side may send it.
    Both,
}

/// One method of the plugin API: its name and the names of its types in this module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodInfo {
    pub name: &'static str,
    pub kind: MethodKind,
    pub direction: Direction,
    /// The params type, when the method takes params.
    pub params: Option<&'static str>,
    /// The result type; `None` for a notification.
    pub result: Option<&'static str>,
}

/// A host event topic and the type of its payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TopicInfo {
    pub topic: &'static str,
    pub payload: &'static str,
}

";

fn registry_tables(bundle: &Value) -> String {
    let mut out = String::from(
        "/// Every method of plugin API v0, sorted by name.\npub const METHODS: &[MethodInfo] = &[\n",
    );
    if let Some(Value::Object(methods)) = bundle.get("x-methods") {
        for (name, info) in methods {
            let text = |key: &str| info.get(key).and_then(Value::as_str);
            let kind = match text("kind") {
                Some("notification") => "Notification",
                _ => "Request",
            };
            let direction = match text("direction") {
                Some("host-to-sprout") => "HostToSprout",
                Some("both") => "Both",
                _ => "SproutToHost",
            };
            let option = |value: Option<&str>| match value {
                Some(name) => format!("Some({name:?})"),
                None => "None".to_owned(),
            };
            let _ = writeln!(
                out,
                "    MethodInfo {{ name: {name:?}, kind: MethodKind::{kind}, direction: Direction::{direction}, params: {}, result: {} }},",
                option(text("params")),
                option(text("result")),
            );
        }
    }
    out.push_str("];\n\n/// The host's own event topics and their payload types.\npub const TOPICS: &[TopicInfo] = &[\n");
    if let Some(Value::Object(topics)) = bundle.get("x-topics") {
        for (topic, payload) in topics {
            let payload = payload.as_str().unwrap_or_default();
            let _ = writeln!(
                out,
                "    TopicInfo {{ topic: {topic:?}, payload: {payload:?} }},"
            );
        }
    }
    out.push_str("];\n");
    // Keep the tables as rustfmt would, so `cargo fmt --check` accepts the file.
    match syn::parse_file(&out) {
        Ok(file) => prettyplease::unparse(&file),
        Err(_) => out,
    }
}
