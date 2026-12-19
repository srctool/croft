// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The asset service (L2-13, ADR-63): `.croft/assets.lock` maps the id of every asset a design
//! sprout made to its path, kind and hash, and the host keeps it current when files move, even
//! while the sprout that owns a reference is frozen. A sprout resolves its references through the
//! lock when it wakes and rewrites a stale path on its next save.
//!
//! ```toml
//! version = 1
//!
//! [assets."6f1c…"]
//! path = "design/icons/loader.petal.json"
//! kind = "petal"
//! hash = "sha256:9ab2…"
//! source = "…"        # compiled from, or derived from
//! ```
//!
//! Paths are relative to the project, with `/`. Keys the file has and this module doesn't know are
//! kept when it saves (a newer sprout's, or a newer host's); a file with a newer major `version` is
//! read-only here.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The lock file, inside the project.
pub const LOCK: &str = ".croft/assets.lock";
/// The version of the file this module writes.
pub const VERSION: u32 = 1;
/// How deep a chain of `source` links may go before it counts as a cycle (Shared Assets).
pub const MAX_DEPTH: usize = 16;
/// The most project files looked through when matching by content.
const SEARCH_LIMIT: usize = 100_000;

#[derive(Debug, thiserror::Error)]
pub enum AssetsError {
    #[error("the asset lock can't be read or written: {0}")]
    Io(#[from] io::Error),
    #[error("the asset lock isn't valid: {0}")]
    Invalid(String),
    /// Written by a newer Croft: it can be read but not changed.
    #[error("the asset lock was made by a newer Croft (version {0})")]
    Newer(u32),
    #[error("that path leaves the project")]
    Outside,
    #[error("that would make an asset depend on itself")]
    Cycle,
    #[error("there is no such asset")]
    Unknown,
}

/// One asset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Asset {
    pub path: String,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
    /// What it was compiled or derived from, an asset id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Keys this module doesn't know, kept as they were.
    #[serde(flatten)]
    pub extra: BTreeMap<String, toml::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lock {
    pub version: u32,
    #[serde(default)]
    pub assets: BTreeMap<String, Asset>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, toml::Value>,
}

impl Default for Lock {
    fn default() -> Self {
        Self {
            version: VERSION,
            assets: BTreeMap::new(),
            extra: BTreeMap::new(),
        }
    }
}

/// What [`Lock::reconcile`] found.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Report {
    /// `(id, old path, new path)`: found again by content.
    pub moved: Vec<(String, String, String)>,
    /// Gone, and nothing with the same content was found.
    pub missing: Vec<String>,
}

/// `a\b` and `./a//b` as `a/b`; `None` for a path that leaves the project.
fn clean(path: &str) -> Option<String> {
    let mut parts = Vec::new();
    for part in Path::new(&path.replace('\\', "/")).components() {
        match part {
            Component::Normal(name) => parts.push(name.to_str()?.to_owned()),
            Component::CurDir => {}
            _ => return None,
        }
    }
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// The hash of a file's content, as the lock writes it.
///
/// # Errors
///
/// A file that can't be read.
pub fn hash_file(path: &Path) -> io::Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }
    let digest: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Ok(format!("sha256:{digest}"))
}

impl Lock {
    /// The lock of a project; none yet is an empty one.
    ///
    /// # Errors
    ///
    /// A file that can't be read or isn't a lock. A newer version loads (read-only: [`save`]
    /// refuses it).
    ///
    /// [`save`]: Self::save
    pub fn load(root: &Path) -> Result<Self, AssetsError> {
        match fs::read_to_string(root.join(LOCK)) {
            Ok(text) => toml::from_str(&text).map_err(|e| AssetsError::Invalid(e.to_string())),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }

    #[must_use]
    pub fn exists(root: &Path) -> bool {
        root.join(LOCK).is_file()
    }

    /// Writes it atomically.
    ///
    /// # Errors
    ///
    /// A lock made by a newer Croft, or a file that can't be written.
    pub fn save(&self, root: &Path) -> Result<(), AssetsError> {
        if self.version > VERSION {
            return Err(AssetsError::Newer(self.version));
        }
        let text = toml::to_string_pretty(self).map_err(|e| AssetsError::Invalid(e.to_string()))?;
        let path = root.join(LOCK);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        crate::atomic::write(&path, text.as_bytes())?;
        Ok(())
    }

    /// Where an asset is now.
    #[must_use]
    pub fn resolve(&self, id: &str) -> Option<&str> {
        self.assets.get(id).map(|a| a.path.as_str())
    }

    /// Adds or updates an asset, taking its hash from the file when there is one.
    ///
    /// # Errors
    ///
    /// A path outside the project, or a `source` that would make a cycle or a chain deeper than
    /// [`MAX_DEPTH`].
    pub fn register(
        &mut self,
        root: &Path,
        id: &str,
        path: &str,
        kind: &str,
        source: Option<&str>,
    ) -> Result<(), AssetsError> {
        let path = clean(path).ok_or(AssetsError::Outside)?;
        if let Some(source) = source {
            self.check_source(id, source)?;
        }
        let hash = hash_file(&root.join(&path)).ok();
        let extra = self
            .assets
            .get(id)
            .map(|a| a.extra.clone())
            .unwrap_or_default();
        self.assets.insert(
            id.to_owned(),
            Asset {
                path,
                kind: kind.to_owned(),
                hash,
                source: source.map(str::to_owned),
                extra,
            },
        );
        Ok(())
    }

    /// Following `source` from `source` must neither reach `id` nor go on past the cap.
    fn check_source(&self, id: &str, source: &str) -> Result<(), AssetsError> {
        let mut at = Some(source);
        for _ in 0..=MAX_DEPTH {
            let Some(current) = at else { return Ok(()) };
            if current == id {
                return Err(AssetsError::Cycle);
            }
            at = self.assets.get(current).and_then(|a| a.source.as_deref());
        }
        Err(AssetsError::Cycle)
    }

    /// A file or folder moved: every asset at `from`, or under it, follows. Returns how many.
    ///
    /// # Errors
    ///
    /// A path outside the project.
    pub fn rename(&mut self, from: &str, to: &str) -> Result<usize, AssetsError> {
        let from = clean(from).ok_or(AssetsError::Outside)?;
        let to = clean(to).ok_or(AssetsError::Outside)?;
        let under = format!("{from}/");
        let mut moved = 0;
        for asset in self.assets.values_mut() {
            if asset.path == from {
                asset.path.clone_from(&to);
                moved += 1;
            } else if let Some(rest) = asset.path.strip_prefix(&under) {
                asset.path = format!("{to}/{rest}");
                moved += 1;
            }
        }
        Ok(moved)
    }

    /// Points an asset at a file the user picked (Relink…).
    ///
    /// # Errors
    ///
    /// An asset that isn't in the lock, or a path outside the project.
    pub fn relink(&mut self, root: &Path, id: &str, path: &str) -> Result<(), AssetsError> {
        let path = clean(path).ok_or(AssetsError::Outside)?;
        let hash = hash_file(&root.join(&path)).ok();
        let asset = self.assets.get_mut(id).ok_or(AssetsError::Unknown)?;
        asset.path = path;
        asset.hash = hash.or_else(|| asset.hash.take());
        Ok(())
    }

    /// The files of the project with this content, for Find by content.
    ///
    /// # Errors
    ///
    /// A project that can't be read.
    pub fn find_by_content(root: &Path, hash: &str) -> Result<Vec<String>, AssetsError> {
        let files = crate::projects::list_files(root, SEARCH_LIMIT)
            .map_err(|e| AssetsError::Invalid(e.to_string()))?;
        Ok(files
            .into_iter()
            .filter(|f| !f.starts_with(".croft/") && !f.starts_with(".git/"))
            .filter(|f| hash_file(&root.join(f)).is_ok_and(|h| h == hash))
            .collect())
    }

    /// Looks at every asset: one whose file is gone is searched for by content. A file moved
    /// outside Croft (the Finder, a checkout) is found again here. Only a single match is taken;
    /// two files with the same content leave it missing, for the user to relink.
    ///
    /// # Errors
    ///
    /// A project that can't be read.
    pub fn reconcile(&mut self, root: &Path) -> Result<Report, AssetsError> {
        let gone: Vec<String> = self
            .assets
            .iter()
            .filter(|(_, a)| !root.join(&a.path).exists())
            .map(|(id, _)| id.clone())
            .collect();
        let mut report = Report::default();
        if gone.is_empty() {
            return Ok(report);
        }
        let files = crate::projects::list_files(root, SEARCH_LIMIT)
            .map_err(|e| AssetsError::Invalid(e.to_string()))?;
        let mut hashed: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for file in files {
            if file.starts_with(".croft/") || file.starts_with(".git/") {
                continue;
            }
            // Only files the lock could mean: the same extension as a missing asset.
            let wanted = gone.iter().any(|id| {
                self.assets
                    .get(id)
                    .is_some_and(|a| extension(&a.path) == extension(&file))
            });
            if wanted && let Ok(hash) = hash_file(&root.join(&file)) {
                hashed.entry(hash).or_default().push(file);
            }
        }
        for id in gone {
            let Some(asset) = self.assets.get_mut(&id) else {
                continue;
            };
            let found = asset
                .hash
                .as_ref()
                .and_then(|hash| hashed.get(hash))
                .filter(|files| files.len() == 1)
                .and_then(|files| files.first());
            match found {
                Some(new) => {
                    report.moved.push((id, asset.path.clone(), new.clone()));
                    asset.path.clone_from(new);
                }
                None => report.missing.push(id),
            }
        }
        Ok(report)
    }
}

fn extension(path: &str) -> &str {
    Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
}

/// The host moved a file or folder (`fs.rename`): the lock follows, if the project has one. A
/// project that never used assets gets no file. Failing to update never fails the rename.
#[must_use]
pub fn followed_rename(root: &Path, from: &Path, to: &Path) -> bool {
    let text = |p: &Path| p.to_str().map(str::to_owned);
    let (Some(from), Some(to)) = (text(from), text(to)) else {
        return false;
    };
    if !Lock::exists(root) {
        return false;
    }
    let Ok(mut lock) = Lock::load(root) else {
        return false;
    };
    match lock.rename(&from, &to) {
        Ok(0) | Err(_) => false,
        Ok(_) => lock.save(root).is_ok(),
    }
}

/// The path of the lock, for callers that watch it.
#[must_use]
pub fn lock_path(root: &Path) -> PathBuf {
    root.join(LOCK)
}
