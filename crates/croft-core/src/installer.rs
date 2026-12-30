// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! What the installer shows before anything is written, and the install itself (FR-1, FR-21;
//! Container › Installing by drag and drop). A `.sprout` file is installed; a folder with a
//! `sprout.toml` is registered in dev mode. Either way the user has seen parts and permissions.

use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use serde_json::Value;
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::broker::Broker;
use crate::dock;
use crate::package::{Confirmed, Limits, Package, PackageError, PartInfo, Trust, TrustStore};
use crate::paths::Paths;
use crate::sprouts::{Sprouts, SproutsError, current_os};

#[derive(Debug, Error)]
pub enum InstallerError {
    #[error("This isn't a Croft sprout or field.")]
    NotASprout,
    #[error("the file changed after it was reviewed; look at it again")]
    Changed,
    #[error(transparent)]
    Package(#[from] PackageError),
    #[error(transparent)]
    Sprouts(#[from] SproutsError),
    #[error("couldn't read {0}: {1}")]
    Io(PathBuf, io::Error),
    #[error("{0}")]
    NoProvider(String),
    #[error("this update adds access to every file on this computer; say yes to that first")]
    ComputerNotConfirmed,
    #[error(transparent)]
    Broker(#[from] crate::broker::BrokerError),
}

impl InstallerError {
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotASprout => "croft-installer-inspect-notASprout",
            Self::Changed => "croft-installer-install-changed",
            Self::Package(e) => e.code(),
            Self::Sprouts(e) => e.code(),
            Self::Io(..) => "croft-installer-inspect-io",
            Self::NoProvider(_) => "croft-installer-install-noProvider",
            Self::ComputerNotConfirmed => "croft-installer-install-computer",
            Self::Broker(_) => "croft-installer-install-broker",
        }
    }
}

/// What a dropped or chosen path is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dropped {
    /// A `.sprout` file.
    Sprout,
    /// A `.croft-field` file.
    Field,
    /// A folder with a `sprout.toml`: a sprout in development.
    DevFolder,
    /// Any other folder: a project.
    Folder,
    Other,
}

#[must_use]
pub fn classify(path: &Path) -> Dropped {
    if path.is_dir() {
        return if path.join("sprout.toml").is_file() {
            Dropped::DevFolder
        } else {
            Dropped::Folder
        };
    }
    match path.extension().and_then(|e| e.to_str()) {
        Some("sprout") if path.is_file() => Dropped::Sprout,
        Some("croft-field") if path.is_file() => Dropped::Field,
        _ => Dropped::Other,
    }
}

/// The target triple whose sidecar this machine runs.
#[must_use]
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

/// A part's permissions in plain words (Security and Permissions).
#[must_use]
pub fn plain_permissions(permissions: &Value) -> Vec<String> {
    let list = |value: Option<&Value>| -> Vec<String> {
        value
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect()
    };
    let place = |scope: &str| match scope {
        "project" => "files in your project".to_string(),
        "storage" => "its own private files".to_string(),
        path => format!("files in {path}"),
    };
    let mut words = Vec::new();
    // "computer" is not a place but all of them: said once, and as plainly as it can be.
    let computer = |access: &str| {
        list(permissions.get("fs").and_then(|fs| fs.get(access)))
            .iter()
            .any(|scope| scope == "computer")
    };
    match (computer("read"), computer("write")) {
        (true, true) => words.push("Read and change every file on this computer".to_string()),
        (true, false) => words.push("Read every file on this computer".to_string()),
        (false, true) => words.push("Change every file on this computer".to_string()),
        (false, false) => {}
    }
    for (access, verb) in [("read", "Read"), ("write", "Change")] {
        for scope in list(permissions.get("fs").and_then(|fs| fs.get(access))) {
            if scope != "computer" {
                words.push(format!("{verb} {}", place(&scope)));
            }
        }
    }
    if !list(permissions.get("fs").and_then(|fs| fs.get("direct"))).is_empty() {
        words.push("Its helper reads this project's files directly".to_string());
    }
    if permissions
        .get("system")
        .and_then(|system| system.get("open"))
        .and_then(Value::as_bool)
        == Some(true)
    {
        words.push("Open files in your computer's default apps".to_string());
    }
    if permissions
        .get("ui")
        .and_then(|ui| ui.get("pictureInPicture"))
        .and_then(Value::as_bool)
        == Some(true)
    {
        words.push("Shows a video in a picture-in-picture window over other apps".to_string());
    }
    let mut programs = list(permissions.get("process"));
    // `storage` is not a program: it lets the sprout run what it keeps in its own files.
    if let Some(at) = programs.iter().position(|p| p == "storage") {
        programs.remove(at);
        words.push("Run programs it keeps in its own private files".to_string());
    }
    if !programs.is_empty() {
        words.push(format!("Run these programs: {}", programs.join(", ")));
    }
    let hosts = list(permissions.get("network"));
    if hosts.iter().any(|h| h == "*") {
        words.push("Connect to any server on the internet".to_string());
    } else if !hosts.is_empty() {
        words.push(format!("Connect to: {}", hosts.join(", ")));
    }
    let secrets = list(permissions.get("secrets"));
    if !secrets.is_empty() {
        words.push(format!(
            "Keep secrets in your keychain: {}",
            secrets.join(", ")
        ));
    }
    for access in list(permissions.get("clipboard")) {
        words.push(if access == "read" {
            "Read the clipboard".to_string()
        } else {
            "Write to the clipboard".to_string()
        });
    }
    if permissions.get("terminal").and_then(Value::as_bool) == Some(true) {
        words.push("Open a terminal, which can run anything you can".to_string());
    }
    words
}

/// Whether any of these permissions asks for the whole computer (`fs.read` or `fs.write` with
/// `"computer"`).
fn asks_for_computer<'a>(permissions: impl IntoIterator<Item = &'a Value>) -> bool {
    permissions.into_iter().any(|p| {
        ["read", "write"].iter().any(|access| {
            p.get("fs")
                .and_then(|fs| fs.get(*access))
                .and_then(Value::as_array)
                .is_some_and(|scopes| scopes.iter().any(|s| s.as_str() == Some("computer")))
        })
    })
}

/// Whether the sprout installed now already asks for the whole computer.
fn installed_asks_for_computer(sprouts: &Sprouts, id: &str) -> bool {
    let Some(installed) = sprouts
        .list()
        .ok()
        .and_then(|all| all.into_iter().find(|s| s.id == id && !s.dev))
    else {
        return false;
    };
    let Ok(manifest) = sprouts.manifest(&installed) else {
        return false;
    };
    let parts = manifest.get("parts").and_then(Value::as_array);
    asks_for_computer(
        parts
            .into_iter()
            .flatten()
            .filter_map(|part| part.get("permissions")),
    )
}

/// `"80MB"`, `"1.5 GB"` or `"512KB"` in megabytes, rounded up.
fn megabytes(text: &str) -> Option<u32> {
    let text = text.trim();
    let split = text.find(|c: char| c.is_ascii_alphabetic())?;
    let value: f64 = text[..split].trim().parse().ok()?;
    let mb = match &text[split..] {
        "KB" => value / 1024.0,
        "MB" => value,
        "GB" => value * 1024.0,
        _ => return None,
    };
    // Bounded first, so the conversion can't wrap.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let rounded = mb.clamp(0.0, 1_000_000.0).ceil() as u32;
    Some(rounded)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewPart {
    pub id: String,
    pub title: String,
    pub required: bool,
    pub default: bool,
    pub needs: Vec<String>,
    /// Whether the part works on this operating system.
    pub supported: bool,
    pub permissions: Vec<String>,
    /// What the manifest says its views and sidecar usually use.
    pub memory_mb: Option<u32>,
}

pub(crate) fn review_part(part: PartInfo) -> ReviewPart {
    let memory = part.memory.as_ref().map(|m| {
        ["views", "sidecar"]
            .iter()
            .filter_map(|k| m.get(k).and_then(Value::as_str).and_then(megabytes))
            .sum()
    });
    ReviewPart {
        supported: part.os.is_empty() || part.os.iter().any(|os| os == current_os()),
        permissions: part
            .permissions
            .as_ref()
            .map(plain_permissions)
            .unwrap_or_default(),
        title: part.title.unwrap_or_else(|| part.id.clone()),
        id: part.id,
        required: part.required,
        default: part.default,
        needs: part.needs,
        memory_mb: memory,
    }
}

/// How the version offered relates to what is installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    New,
    Same,
    Update { from: String },
    Downgrade { from: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    pub id: String,
    pub name: String,
    pub version: String,
    pub change: Change,
    /// `None` for a dev folder, which carries no signature.
    pub trust: Option<Trust>,
    /// The file's size; zero for a dev folder.
    pub size: u64,
    pub parts: Vec<ReviewPart>,
    pub warnings: Vec<String>,
    /// The sprout's SVG, or `None` to draw its initial.
    pub icon: Option<String>,
    /// Identifies the bytes that were reviewed; [`install`] refuses others.
    pub digest: String,
    pub dev: bool,
    /// An update of an installed sprout that adds whole-computer access, which it didn't have:
    /// it needs a yes of its own ([`Choice::computer`]).
    pub adds_computer: bool,
}

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn read_file(path: &Path) -> Result<Vec<u8>, InstallerError> {
    let io = |e| InstallerError::Io(path.to_owned(), e);
    let limit = Limits::default().max_package_bytes as u64;
    let mut bytes = Vec::new();
    // One byte past the limit is enough for the package layer to refuse it.
    fs::File::open(path)
        .map_err(io)?
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(io)?;
    Ok(bytes)
}

fn change(sprouts: &Sprouts, id: &str, version: &str) -> Result<Change, InstallerError> {
    let Some(installed) = sprouts.list()?.into_iter().find(|s| s.id == id && !s.dev) else {
        return Ok(Change::New);
    };
    let parse = |v: &str| semver::Version::parse(v).ok();
    Ok(match parse(version).cmp(&parse(&installed.version)) {
        std::cmp::Ordering::Equal => Change::Same,
        std::cmp::Ordering::Greater => Change::Update {
            from: installed.version,
        },
        std::cmp::Ordering::Less => Change::Downgrade {
            from: installed.version,
        },
    })
}

/// Whether a sprout of this id is installed (not in dev), so a package of it is an update.
fn change_is_update(sprouts: &Sprouts, id: &str) -> bool {
    sprouts
        .list()
        .is_ok_and(|all| all.iter().any(|s| s.id == id && !s.dev))
}

/// What an extension needs from the sprouts installed (FR-28); `None` for a sprout.
fn extension(
    sprouts: &Sprouts,
    manifest_toml: &str,
) -> Result<Option<crate::providers::Extends>, InstallerError> {
    let (_, parsed) = croft_protocol::manifest::validate_toml(manifest_toml);
    let Some(manifest) = parsed else {
        return Ok(None);
    };
    if manifest.get("kind").and_then(Value::as_str) != Some("extension") {
        return Ok(None);
    }
    let Some(extends) = manifest.get("extends").and_then(Value::as_str) else {
        return Ok(None);
    };
    Ok(Some(crate::providers::extension_status(sprouts, extends)?))
}

/// Reads a `.sprout` file or a dev folder and says what installing it would mean. Nothing is
/// written.
///
/// # Errors
///
/// [`InstallerError::NotASprout`] for anything else; a package that fails its checks.
pub fn inspect(paths: &Paths, path: &Path) -> Result<Review, InstallerError> {
    let sprouts = Sprouts::new(paths.clone());
    match classify(path) {
        Dropped::Sprout => {
            let bytes = read_file(path)?;
            let digest = digest(&bytes);
            let package = Package::from_bytes(bytes, &Limits::default())?;
            let store = TrustStore::load(&paths.trust_file())?;
            let mut warnings: Vec<String> =
                package.warnings.iter().map(ToString::to_string).collect();
            warnings.extend(
                extension(&sprouts, &package.manifest_toml)?.and_then(|needs| needs.message()),
            );
            Ok(Review {
                change: change(&sprouts, &package.id, &package.version)?,
                trust: Some(package.trust(&store)),
                size: package.download_size() as u64,
                parts: package.parts.iter().cloned().map(review_part).collect(),
                warnings,
                icon: package.icon(),
                digest,
                dev: false,
                adds_computer: asks_for_computer(
                    package.parts.iter().filter_map(|p| p.permissions.as_ref()),
                ) && !installed_asks_for_computer(&sprouts, &package.id)
                    && change_is_update(&sprouts, &package.id),
                id: package.id,
                name: package.name,
                version: package.version,
            })
        }
        Dropped::DevFolder => {
            let manifest = read_file(&path.join("sprout.toml"))?;
            let found = sprouts.read_dev(path)?;
            let warnings = extension(&sprouts, &String::from_utf8_lossy(&manifest))?
                .and_then(|needs| needs.message())
                .into_iter()
                .collect();
            let icon = sprouts
                .manifest(&found)
                .ok()
                .and_then(|parsed| dock::svg_of(&found, &parsed, "icon"));
            Ok(Review {
                change: change(&sprouts, &found.id, &found.version)?,
                trust: None,
                size: 0,
                parts: found.parts.into_iter().map(review_part).collect(),
                warnings,
                icon,
                digest: digest(&manifest),
                dev: true,
                adds_computer: false,
                id: found.id,
                name: found.name,
                version: found.version,
            })
        }
        _ => Err(InstallerError::NotASprout),
    }
}

/// FR-28: an extension with nothing to extend isn't installed. A version mismatch is, but it
/// doesn't start (see `sidecars::spec_for`).
fn refuse_without_provider(sprouts: &Sprouts, manifest_toml: &str) -> Result<(), InstallerError> {
    match extension(sprouts, manifest_toml)? {
        Some(needs @ crate::providers::Extends::NoProvider { .. }) => Err(
            InstallerError::NoProvider(needs.message().unwrap_or_default()),
        ),
        _ => Ok(()),
    }
}

/// What the user chose on the review screen.
#[derive(Debug, Clone, Default)]
pub struct Choice {
    pub parts: Vec<String>,
    pub confirmed: Confirmed,
    pub allow_downgrade: bool,
    /// The user said yes to an update that adds whole-computer access.
    pub computer: bool,
}

/// Installs what was reviewed (identified by `reviewed`, the review's digest), turns it on in
/// `field` with the chosen parts, and returns its id. The same version already installed is only
/// turned on.
///
/// # Errors
///
/// [`InstallerError::Changed`] if the file is no longer what was reviewed; otherwise as the
/// package and sprout layers, which refuse what the user hasn't confirmed.
pub fn install(
    paths: &Paths,
    path: &Path,
    reviewed: &str,
    field: &str,
    choice: &Choice,
) -> Result<String, InstallerError> {
    let sprouts = Sprouts::new(paths.clone());
    let id = match classify(path) {
        Dropped::Sprout => {
            let bytes = read_file(path)?;
            if digest(&bytes) != reviewed {
                return Err(InstallerError::Changed);
            }
            let package = Package::from_bytes(bytes, &Limits::default())?;
            refuse_without_provider(&sprouts, &package.manifest_toml)?;
            let wants_computer =
                asks_for_computer(package.parts.iter().filter_map(|p| p.permissions.as_ref()));
            // An update that adds whole-computer access asks once more, on its own.
            if wants_computer
                && !choice.computer
                && change_is_update(&sprouts, &package.id)
                && !installed_asks_for_computer(&sprouts, &package.id)
            {
                return Err(InstallerError::ComputerNotConfirmed);
            }
            if change(&sprouts, &package.id, &package.version)? != Change::Same {
                let mut store = TrustStore::load(&paths.trust_file())?;
                sprouts.install(
                    &package,
                    current_target(),
                    choice.confirmed,
                    choice.allow_downgrade,
                    &mut store,
                )?;
            }
            if wants_computer {
                // Pressing Install on the screen that says so is the yes; Settings can take it back.
                Broker::new(paths.clone()).allow_computer(&package.id)?;
            }
            package.id
        }
        Dropped::DevFolder => {
            let manifest = read_file(&path.join("sprout.toml"))?;
            if digest(&manifest) != reviewed {
                return Err(InstallerError::Changed);
            }
            refuse_without_provider(&sprouts, &String::from_utf8_lossy(&manifest))?;
            let found = sprouts.add_dev(path)?;
            if asks_for_computer(found.parts.iter().filter_map(|p| p.permissions.as_ref())) {
                Broker::new(paths.clone()).allow_computer(&found.id)?;
            }
            found.id
        }
        _ => return Err(InstallerError::NotASprout),
    };
    sprouts.enable(field, &id)?;
    sprouts.set_parts(field, &id, &choice.parts)?;
    Ok(id)
}
