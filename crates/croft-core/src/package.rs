// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Reading, verifying and unpacking a `.sprout` (FR-20, NFR-6).
//!
//! A `.sprout` is a zip. Its **signature is checked before anything is written** to disk:
//!
//! | Entry | Holds |
//! |---|---|
//! | `sprout.toml` | the manifest |
//! | `CHECKSUMS` | `<sha256 hex>  <path>` for every other entry, sorted by path |
//! | `SIGNATURE` | a minisign signature of `CHECKSUMS` |
//! | `PUBLIC_KEY` | the author's minisign public key |
//! | everything else | views, the icon, `sidecar/<target triple>/…` |
//!
//! [`Package::from_bytes`] reads the package from memory (so the bytes that were checked are the
//! bytes that are unpacked), refuses unsafe entries, verifies the signature and every entry's
//! hash, and validates the manifest. [`Package::unpack`] then writes only this machine's
//! sidecar target, and only for a [`Trust`] the user has confirmed. A key is pinned per sprout id
//! on the first install and compared on every later one (`trust.toml`).
//!
//! Errors carry stable codes in the `croft-package-<function>-<type>` form.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read};
use std::path::{Component, Path, PathBuf};
use std::str::FromStr;

use croft_protocol::manifest::{self, Diagnostic};
use serde_json::Value;
use sha2::{Digest, Sha256};
use toml_edit::{DocumentMut, Item, Table, value};

use crate::atomic;

/// Entries that belong to the signature, not to the sprout.
const SIGNATURE_ENTRIES: [&str; 3] = ["CHECKSUMS", "SIGNATURE", "PUBLIC_KEY"];
const MANIFEST_ENTRY: &str = "sprout.toml";

/// What a package may hold; a hostile package can't make the installer use unbounded memory or disk.
#[derive(Debug, Clone)]
pub struct Limits {
    pub max_package_bytes: usize,
    pub max_entries: usize,
    pub max_entry_bytes: u64,
    pub max_unpacked_bytes: u64,
    pub max_manifest_bytes: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_package_bytes: 256 * 1024 * 1024,
            max_entries: 5_000,
            max_entry_bytes: 512 * 1024 * 1024,
            max_unpacked_bytes: 1024 * 1024 * 1024,
            max_manifest_bytes: 1024 * 1024,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum PackageError {
    #[error("this isn't a .sprout file: {0}")]
    NotAZip(String),
    #[error("the package is {size} bytes, over the limit of {max}")]
    PackageTooLarge { size: usize, max: usize },
    #[error("the package has {count} entries, over the limit of {max}")]
    TooManyEntries { count: usize, max: usize },
    #[error("`{name}` is {size} bytes unpacked, over the limit")]
    EntryTooLarge { name: String, size: u64 },
    #[error("the package unpacks to more than {max} bytes")]
    UnpackedTooLarge { max: u64 },
    #[error("`{0}` would be written outside the sprout's folder")]
    PathTraversal(String),
    #[error("`{0}` is a link; packages hold files only")]
    Link(String),
    #[error("the package has no sprout.toml")]
    MissingManifest,
    #[error("the package is signed but has no `{0}`")]
    MissingSignatureEntry(&'static str),
    #[error("the signature doesn't match: {0}")]
    BadSignature(String),
    #[error("`{0}` doesn't match CHECKSUMS")]
    BadChecksum(String),
    #[error("CHECKSUMS lists `{0}`, which isn't in the package, or misses an entry that is")]
    ChecksumList(String),
    #[error("sprout.toml isn't valid: {}", summarize(.0))]
    InvalidManifest(Vec<Diagnostic>),
    #[error("this sprout needs plugin API `{needs}`; this Croft serves {served}")]
    ApiNotServed { needs: String, served: String },
    #[error("an unsigned sprout needs the user's confirmation")]
    UnsignedNotConfirmed,
    #[error("a sprout from a new author needs the user's confirmation")]
    UnknownKeyNotConfirmed,
    #[error(
        "the signing key differs from the one pinned for `{0}`; the user must confirm the change"
    )]
    KeyChangeNotConfirmed(String),
    #[error("{0} is already installed")]
    AlreadyInstalled(String),
    #[error("the sprout has a sidecar, but none for {0}")]
    NoTargetForThisMachine(String),
    #[error("couldn't read or write {path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("trust.toml isn't valid TOML: {0}")]
    TrustFile(String),
}

fn summarize(diagnostics: &[Diagnostic]) -> String {
    diagnostics
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("; ")
}

impl PackageError {
    /// The stable code, `croft-package-<function>-<type>`.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotAZip(_) => "croft-package-read-notAZip",
            Self::PackageTooLarge { .. } => "croft-package-read-packageTooLarge",
            Self::TooManyEntries { .. } => "croft-package-read-tooManyEntries",
            Self::EntryTooLarge { .. } => "croft-package-read-entryTooLarge",
            Self::UnpackedTooLarge { .. } => "croft-package-read-unpackedTooLarge",
            Self::PathTraversal(_) => "croft-package-read-pathTraversal",
            Self::Link(_) => "croft-package-read-link",
            Self::MissingManifest => "croft-package-read-missingManifest",
            Self::MissingSignatureEntry(_) => "croft-package-verify-missingEntry",
            Self::BadSignature(_) => "croft-package-verify-badSignature",
            Self::BadChecksum(_) => "croft-package-verify-badChecksum",
            Self::ChecksumList(_) => "croft-package-verify-checksumList",
            Self::InvalidManifest(_) => "croft-package-manifest-invalid",
            Self::ApiNotServed { .. } => "croft-package-manifest-apiNotServed",
            Self::UnsignedNotConfirmed => "croft-package-install-unsignedNotConfirmed",
            Self::UnknownKeyNotConfirmed => "croft-package-install-unknownKeyNotConfirmed",
            Self::KeyChangeNotConfirmed(_) => "croft-package-install-keyChangeNotConfirmed",
            Self::AlreadyInstalled(_) => "croft-package-install-alreadyInstalled",
            Self::NoTargetForThisMachine(_) => "croft-package-install-noTargetForThisMachine",
            Self::Io { .. } => "croft-package-install-io",
            Self::TrustFile(_) => "croft-package-trust-invalid",
        }
    }
}

fn io(path: &Path) -> impl FnOnce(std::io::Error) -> PackageError + '_ {
    move |source| PackageError::Io {
        path: path.to_owned(),
        source,
    }
}

/// How far the signature can be trusted, decided against the pinned keys (`trust.toml`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trust {
    /// No signature. Allowed, with a clear warning.
    Unsigned,
    /// Signed by the key already pinned for this sprout id.
    Pinned { key: String },
    /// Signed, and no key is pinned yet: the first install, which the user confirms.
    NewKey { key: String },
    /// Signed by a key other than the pinned one: refused unless the user confirms the change.
    KeyChanged { pinned: String, offered: String },
}

/// What the user has agreed to in the installer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Confirmed {
    pub unsigned: bool,
    pub new_key: bool,
    pub key_change: bool,
}

/// One part, as the installer lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct PartInfo {
    pub id: String,
    pub title: Option<String>,
    pub required: bool,
    pub default: bool,
    pub needs: Vec<String>,
    /// Operating systems the part works on (`macos`, `windows`, `linux`); empty means all.
    pub os: Vec<String>,
    /// The part's `memory` and `permissions` tables as written.
    pub memory: Option<Value>,
    pub permissions: Option<Value>,
}

/// The pinned keys, one per sprout id, in the `[pinned_keys]` table of `trust.toml`.
/// Other tables of the file (grants, L2) are kept as they are.
#[derive(Debug)]
pub struct TrustStore {
    path: PathBuf,
    doc: DocumentMut,
}

impl TrustStore {
    /// Loads `trust.toml`; a missing file is an empty store.
    pub fn load(path: &Path) -> Result<Self, PackageError> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(io(path)(error)),
        };
        let doc = text
            .parse::<DocumentMut>()
            .map_err(|error| PackageError::TrustFile(error.to_string()))?;
        Ok(Self {
            path: path.to_owned(),
            doc,
        })
    }

    pub fn pinned(&self, sprout_id: &str) -> Option<String> {
        self.doc
            .get("pinned_keys")?
            .as_table()?
            .get(sprout_id)?
            .as_str()
            .map(str::to_owned)
    }

    /// Pins (or re-pins) a key and writes the file.
    pub fn pin(&mut self, sprout_id: &str, key: &str) -> Result<(), PackageError> {
        let table = self
            .doc
            .entry("pinned_keys")
            .or_insert_with(|| Item::Table(Table::new()))
            .as_table_mut()
            .ok_or_else(|| PackageError::TrustFile("`pinned_keys` isn't a table".to_owned()))?;
        table.insert(sprout_id, value(key));
        atomic::write(&self.path, self.doc.to_string().as_bytes()).map_err(io(&self.path))
    }
}

/// The parts of a validated manifest, in the order they are written.
pub fn parts_of(manifest: &Value) -> Vec<PartInfo> {
    let strings = |part: &Value, key: &str| -> Vec<String> {
        part.get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|item| item.as_str().map(str::to_owned))
            .collect()
    };
    manifest
        .get("parts")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|part| PartInfo {
            id: part
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            title: part.get("title").and_then(Value::as_str).map(str::to_owned),
            required: part
                .get("required")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            default: part
                .get("default")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            needs: strings(part, "needs"),
            os: strings(part, "os"),
            memory: part.get("memory").cloned(),
            permissions: part.get("permissions").cloned(),
        })
        .collect()
}

/// A verified package, held in memory.
#[derive(Debug)]
pub struct Package {
    bytes: Vec<u8>,
    limits: Limits,
    /// `sprout.toml`, as written (checked against the signature).
    pub manifest_toml: String,
    pub id: String,
    pub name: String,
    pub version: String,
    pub parts: Vec<PartInfo>,
    /// Manifest warnings (wide permissions and so on); errors refuse the package.
    pub warnings: Vec<Diagnostic>,
    /// The signing key (the base64 line of the minisign public key), when signed.
    pub signing_key: Option<String>,
    /// Target triples with a sidecar in the package.
    pub targets: BTreeSet<String>,
    /// Whether the manifest declares a sidecar.
    pub has_sidecar: bool,
}

impl Package {
    /// Reads and verifies a package. Nothing is written.
    pub fn from_bytes(bytes: Vec<u8>, limits: &Limits) -> Result<Self, PackageError> {
        if bytes.len() > limits.max_package_bytes {
            return Err(PackageError::PackageTooLarge {
                size: bytes.len(),
                max: limits.max_package_bytes,
            });
        }
        let mut archive = zip::ZipArchive::new(Cursor::new(&bytes[..]))
            .map_err(|error| PackageError::NotAZip(error.to_string()))?;
        if archive.len() > limits.max_entries {
            return Err(PackageError::TooManyEntries {
                count: archive.len(),
                max: limits.max_entries,
            });
        }

        // Every entry's name and size is checked before anything is read.
        let mut names = Vec::new();
        let mut total = 0u64;
        for index in 0..archive.len() {
            let file = archive
                .by_index(index)
                .map_err(|error| PackageError::NotAZip(error.to_string()))?;
            let name = entry_name(&file)?;
            if is_link(&file) {
                return Err(PackageError::Link(name));
            }
            check_entry_name(&name)?;
            if file.is_dir() {
                continue;
            }
            if file.size() > limits.max_entry_bytes {
                return Err(PackageError::EntryTooLarge {
                    name,
                    size: file.size(),
                });
            }
            total = total.saturating_add(file.size());
            if total > limits.max_unpacked_bytes {
                return Err(PackageError::UnpackedTooLarge {
                    max: limits.max_unpacked_bytes,
                });
            }
            names.push(name);
        }

        let manifest_bytes = read_entry(&mut archive, MANIFEST_ENTRY, limits.max_manifest_bytes)?
            .ok_or(PackageError::MissingManifest)?;

        // The signature, before the manifest or anything else is trusted.
        let signing_key = verify_signature(&mut archive, &names, limits)?;

        let manifest_toml = String::from_utf8(manifest_bytes).map_err(|_| {
            PackageError::InvalidManifest(vec![Diagnostic {
                severity: manifest::Severity::Error,
                path: "manifest".to_owned(),
                message: "sprout.toml isn't UTF-8".to_owned(),
            }])
        })?;
        let (report, parsed) = manifest::validate_toml(&manifest_toml);
        let parsed = match parsed {
            Some(parsed) if report.is_valid() => parsed,
            _ => {
                return Err(PackageError::InvalidManifest(
                    report.errors().cloned().collect(),
                ));
            }
        };
        check_api(&parsed)?;

        let text = |key: &str| {
            parsed
                .get(key)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        let targets: BTreeSet<String> = names
            .iter()
            .filter_map(|name| {
                name.strip_prefix("sidecar/")?
                    .split('/')
                    .next()
                    .map(str::to_owned)
            })
            .collect();
        let parts = parts_of(&parsed);
        Ok(Self {
            id: text("id"),
            name: text("name"),
            version: text("version"),
            parts,
            warnings: report.warnings().cloned().collect(),
            signing_key,
            targets,
            has_sidecar: parsed.get("sidecar").is_some(),
            manifest_toml,
            bytes,
            limits: limits.clone(),
        })
    }

    /// The manifest's `icon`, if it is an SVG of reasonable size in the package.
    #[must_use]
    pub fn icon(&self) -> Option<String> {
        let name = toml_edit::DocumentMut::from_str(&self.manifest_toml)
            .ok()?
            .get("icon")?
            .as_str()?
            .to_owned();
        if !name.ends_with(".svg") {
            return None;
        }
        let mut archive = zip::ZipArchive::new(Cursor::new(&self.bytes[..])).ok()?;
        let bytes = read_entry(&mut archive, &name, crate::dock::ICON_LIMIT).ok()??;
        String::from_utf8(bytes).ok()
    }

    /// The size of the `.sprout` as downloaded.
    pub fn download_size(&self) -> usize {
        self.bytes.len()
    }

    /// Bytes this machine would unpack: everything but the other targets' sidecars.
    pub fn unpacked_size(&self, target: &str) -> u64 {
        let Ok(mut archive) = zip::ZipArchive::new(Cursor::new(&self.bytes[..])) else {
            return 0;
        };
        let mut total = 0;
        for index in 0..archive.len() {
            let Ok(file) = archive.by_index(index) else {
                continue;
            };
            if !file.is_dir() && entry_name(&file).is_ok_and(|name| wanted(&name, target)) {
                total += file.size();
            }
        }
        total
    }

    /// How far the signature can be trusted, against the pinned keys.
    pub fn trust(&self, store: &TrustStore) -> Trust {
        match (&self.signing_key, store.pinned(&self.id)) {
            (None, _) => Trust::Unsigned,
            (Some(key), None) => Trust::NewKey { key: key.clone() },
            (Some(key), Some(pinned)) if *key == pinned => Trust::Pinned { key: pinned },
            (Some(key), Some(pinned)) => Trust::KeyChanged {
                pinned,
                offered: key.clone(),
            },
        }
    }

    /// Writes the sprout to `sprouts_dir/<id>/<version>/`, only this `target`'s sidecar, and only
    /// if the trust has been confirmed. The key is pinned (or re-pinned) on success. Nothing is
    /// visible in the final folder until all of it is written.
    pub fn unpack(
        &self,
        sprouts_dir: &Path,
        target: &str,
        confirmed: Confirmed,
        store: &mut TrustStore,
    ) -> Result<PathBuf, PackageError> {
        let trust = self.trust(store);
        match &trust {
            Trust::Unsigned if !confirmed.unsigned => {
                return Err(PackageError::UnsignedNotConfirmed);
            }
            Trust::NewKey { .. } if !confirmed.new_key => {
                return Err(PackageError::UnknownKeyNotConfirmed);
            }
            Trust::KeyChanged { .. } if !confirmed.key_change => {
                return Err(PackageError::KeyChangeNotConfirmed(self.id.clone()));
            }
            _ => {}
        }
        if self.has_sidecar && !self.targets.contains(target) {
            return Err(PackageError::NoTargetForThisMachine(target.to_owned()));
        }
        let parent = sprouts_dir.join(&self.id);
        let final_dir = parent.join(&self.version);
        if final_dir.exists() {
            return Err(PackageError::AlreadyInstalled(format!(
                "{} {}",
                self.id, self.version
            )));
        }
        std::fs::create_dir_all(&parent).map_err(io(&parent))?;
        let staging = parent.join(format!(".{}.partial", self.version));
        if staging.exists() {
            std::fs::remove_dir_all(&staging).map_err(io(&staging))?;
        }
        std::fs::create_dir_all(&staging).map_err(io(&staging))?;
        if let Err(error) = self.write_entries(&staging, target) {
            let _ = std::fs::remove_dir_all(&staging);
            return Err(error);
        }
        if let Err(error) = std::fs::rename(&staging, &final_dir) {
            let _ = std::fs::remove_dir_all(&staging);
            return Err(io(&final_dir)(error));
        }
        if let Some(key) = &self.signing_key {
            store.pin(&self.id, key)?;
        }
        Ok(final_dir)
    }

    fn write_entries(&self, into: &Path, target: &str) -> Result<(), PackageError> {
        let mut archive = zip::ZipArchive::new(Cursor::new(&self.bytes[..]))
            .map_err(|error| PackageError::NotAZip(error.to_string()))?;
        let mut written = 0u64;
        for index in 0..archive.len() {
            let mut file = archive
                .by_index(index)
                .map_err(|error| PackageError::NotAZip(error.to_string()))?;
            let name = entry_name(&file)?;
            if file.is_dir() || !wanted(&name, target) {
                continue;
            }
            check_entry_name(&name)?;
            let path = into.join(&name);
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir).map_err(io(dir))?;
            }
            let mut out = std::fs::File::create(&path).map_err(io(&path))?;
            // `take` stops a lying size header from writing past the limit.
            let copied = std::io::copy(
                &mut (&mut file).take(self.limits.max_entry_bytes + 1),
                &mut out,
            )
            .map_err(io(&path))?;
            written += copied;
            if copied > self.limits.max_entry_bytes || written > self.limits.max_unpacked_bytes {
                return Err(PackageError::UnpackedTooLarge {
                    max: self.limits.max_unpacked_bytes,
                });
            }
            drop(out);
            set_mode(&path, name.starts_with("sidecar/"));
        }
        Ok(())
    }
}

/// Everything unpacks, except sidecars for other targets.
fn wanted(name: &str, target: &str) -> bool {
    match name.strip_prefix("sidecar/") {
        Some(rest) => rest.split('/').next() == Some(target),
        None => true,
    }
}

#[cfg(unix)]
fn set_mode(path: &Path, executable: bool) {
    use std::os::unix::fs::PermissionsExt;
    let mode = if executable { 0o755 } else { 0o644 };
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode));
}

#[cfg(not(unix))]
fn set_mode(_path: &Path, _executable: bool) {}

/// The entry's name as UTF-8; a name that isn't is not a package this installer reads.
fn entry_name(file: &zip::read::ZipFile<'_, Cursor<&[u8]>>) -> Result<String, PackageError> {
    file.name()
        .map(|name| name.into_owned())
        .map_err(|error| PackageError::NotAZip(error.to_string()))
}

fn is_link(file: &zip::read::ZipFile<'_, Cursor<&[u8]>>) -> bool {
    // A unix symlink is an entry whose mode says so.
    file.unix_mode()
        .is_some_and(|mode| mode & 0o170_000 == 0o120_000)
}

/// Relative, `/`-separated, no `..`, no drive or root, no empty or dot parts.
fn check_entry_name(name: &str) -> Result<(), PackageError> {
    let bad = || PackageError::PathTraversal(name.to_owned());
    if name.is_empty() || name.contains('\\') || name.contains('\0') || name.starts_with('/') {
        return Err(bad());
    }
    for component in Path::new(name.trim_end_matches('/')).components() {
        match component {
            Component::Normal(part) if part != "." => {}
            _ => return Err(bad()),
        }
    }
    Ok(())
}

/// The bytes of an entry, or `None` if it's missing; refuses one over `max`.
fn read_entry(
    archive: &mut zip::ZipArchive<Cursor<&[u8]>>,
    name: &str,
    max: u64,
) -> Result<Option<Vec<u8>>, PackageError> {
    let mut file = match archive.by_name(name) {
        Ok(file) => file,
        Err(zip::result::ZipError::FileNotFound) => return Ok(None),
        Err(error) => return Err(PackageError::NotAZip(error.to_string())),
    };
    if file.size() > max {
        return Err(PackageError::EntryTooLarge {
            name: name.to_owned(),
            size: file.size(),
        });
    }
    let mut out = Vec::new();
    (&mut file)
        .take(max + 1)
        .read_to_end(&mut out)
        .map_err(|error| PackageError::NotAZip(error.to_string()))?;
    if out.len() as u64 > max {
        return Err(PackageError::EntryTooLarge {
            name: name.to_owned(),
            size: out.len() as u64,
        });
    }
    Ok(Some(out))
}

/// Verifies SIGNATURE over CHECKSUMS, then every entry against CHECKSUMS. `None` for an unsigned package.
fn verify_signature(
    archive: &mut zip::ZipArchive<Cursor<&[u8]>>,
    names: &[String],
    limits: &Limits,
) -> Result<Option<String>, PackageError> {
    let small = limits.max_manifest_bytes;
    let signature = read_entry(archive, "SIGNATURE", small)?;
    let Some(signature) = signature else {
        // No signature: the other signature entries have no business being here either.
        for entry in ["CHECKSUMS", "PUBLIC_KEY"] {
            if names.iter().any(|name| name == entry) {
                return Err(PackageError::MissingSignatureEntry("SIGNATURE"));
            }
        }
        return Ok(None);
    };
    let checksums = read_entry(archive, "CHECKSUMS", small)?
        .ok_or(PackageError::MissingSignatureEntry("CHECKSUMS"))?;
    let public_key = read_entry(archive, "PUBLIC_KEY", small)?
        .ok_or(PackageError::MissingSignatureEntry("PUBLIC_KEY"))?;

    let text = |bytes: Vec<u8>| {
        String::from_utf8(bytes)
            .map_err(|_| PackageError::BadSignature("not UTF-8 text".to_owned()))
    };
    let (signature, public_key_text) = (text(signature)?, text(public_key)?);
    let signature = minisign_verify::Signature::decode(&signature)
        .map_err(|error| PackageError::BadSignature(error.to_string()))?;
    let public_key = minisign_verify::PublicKey::decode(&public_key_text)
        .map_err(|error| PackageError::BadSignature(error.to_string()))?;
    public_key
        .verify(&checksums, &signature, false)
        .map_err(|error| PackageError::BadSignature(error.to_string()))?;

    // The signed list must name exactly the entries, with the hashes they have.
    let listed = parse_checksums(&checksums)?;
    let present: BTreeSet<&str> = names
        .iter()
        .map(String::as_str)
        .filter(|name| !SIGNATURE_ENTRIES.contains(name))
        .collect();
    for name in &present {
        if !listed.contains_key(*name) {
            return Err(PackageError::ChecksumList((*name).to_owned()));
        }
    }
    for name in listed.keys() {
        if !present.contains(name.as_str()) {
            return Err(PackageError::ChecksumList(name.clone()));
        }
    }
    for (name, expected) in &listed {
        let mut file = archive
            .by_name(name)
            .map_err(|error| PackageError::NotAZip(error.to_string()))?;
        let mut hasher = Sha256::new();
        let mut buffer = [0u8; 64 * 1024];
        let mut seen = 0u64;
        loop {
            let read = file
                .read(&mut buffer)
                .map_err(|error| PackageError::NotAZip(error.to_string()))?;
            if read == 0 {
                break;
            }
            seen += read as u64;
            if seen > limits.max_entry_bytes {
                return Err(PackageError::EntryTooLarge {
                    name: name.clone(),
                    size: seen,
                });
            }
            hasher.update(&buffer[..read]);
        }
        if hex(&hasher.finalize()) != *expected {
            return Err(PackageError::BadChecksum(name.clone()));
        }
    }

    // The key as pinned: the base64 line of the public key file.
    let key = public_key_text
        .lines()
        .nth(1)
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .ok_or_else(|| PackageError::BadSignature("the public key has no key line".to_owned()))?;
    Ok(Some(key.to_owned()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn parse_checksums(bytes: &[u8]) -> Result<BTreeMap<String, String>, PackageError> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| PackageError::ChecksumList("CHECKSUMS isn't UTF-8".to_owned()))?;
    let mut out = BTreeMap::new();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let (hash, name) = line
            .split_once("  ")
            .filter(|(hash, _)| hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
            .ok_or_else(|| PackageError::ChecksumList(format!("bad CHECKSUMS line {line:?}")))?;
        out.insert(name.to_owned(), hash.to_ascii_lowercase());
    }
    Ok(out)
}

/// The host refuses a sprout whose `api` range it can't serve.
fn check_api(parsed: &Value) -> Result<(), PackageError> {
    let needs = parsed
        .get("api")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let served = croft_protocol::api_version();
    let range = semver::VersionReq::parse(needs).map_err(|_| PackageError::ApiNotServed {
        needs: needs.to_owned(),
        served: served.to_string(),
    })?;
    if croft_protocol::handshake::serves(&range, &served) {
        Ok(())
    } else {
        Err(PackageError::ApiNotServed {
            needs: needs.to_owned(),
            served: served.to_string(),
        })
    }
}
