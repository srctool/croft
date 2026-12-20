// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The image cache (#175, `fs.imageUrl`): grid and carousel versions of project images, made in
//! the background and kept on disk so an image shows sharp at once, after a sprout switch and
//! after a restart.
//!
//! ```text
//! <cache>/images/<project id>/<sprout id>/<path hash>_<size>_<version hash>.jpg|png
//! ```
//!
//! The version hash covers the path, the size and the file's modified time and length, so a file
//! that changed is a different entry; the older entries for the same path and size are removed
//! when the new one is made. One folder per sprout, so uninstalling a sprout (or closing a
//! project) removes exactly what it asked for.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard};

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageReader, Limits};
use sha2::{Digest, Sha256};

use crate::paths::{Paths, check_id};

/// The long edge of a grid version.
pub const GRID_EDGE: u32 = 320;
/// The long edge of a carousel version.
pub const CAROUSEL_EDGE: u32 = 1600;
/// The most files one project scan queues.
const SCAN_LIMIT: usize = 5_000;
/// The most memory one decode may use, so a decompression bomb fails instead of filling the disk
/// cache's machine.
const DECODE_ALLOC: u64 = 512 * 1024 * 1024;

/// What a sprout asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ImageSize {
    Grid,
    Carousel,
}

impl ImageSize {
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "grid" => Some(Self::Grid),
            "carousel" => Some(Self::Carousel),
            _ => None,
        }
    }

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::Carousel => "carousel",
        }
    }

    #[must_use]
    pub fn edge(self) -> u32 {
        match self {
            Self::Grid => GRID_EDGE,
            Self::Carousel => CAROUSEL_EDGE,
        }
    }
}

/// Whether a file is one Croft makes versions of, by its extension.
#[must_use]
pub fn is_image(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "jpg" | "jpeg" | "png" | "webp"
            )
        })
}

#[derive(Debug, thiserror::Error)]
pub enum ImageError {
    #[error("couldn't read the image: {0}")]
    Io(#[from] std::io::Error),
    #[error("couldn't decode the image: {0}")]
    Decode(#[from] image::ImageError),
    #[error("a name isn't a safe folder name")]
    BadId,
}

/// One version of one file: where it is (or will be) and what it was made from.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Version {
    pub src: PathBuf,
    pub size: ImageSize,
    /// The folder of this project and sprout.
    pub dir: PathBuf,
    /// `<path hash>_<size>_`: what every version of this path and size starts with.
    prefix: String,
    /// `prefix` and the version hash: the file name without its extension.
    stem: String,
}

impl Version {
    /// # Errors
    ///
    /// When the file can't be read, or an id isn't a safe folder name.
    pub fn of(
        paths: &Paths,
        project: &str,
        sprout: &str,
        src: &Path,
        size: ImageSize,
    ) -> Result<Self, ImageError> {
        check_id(project).map_err(|_| ImageError::BadId)?;
        check_id(sprout).map_err(|_| ImageError::BadId)?;
        // The same file through a link or a differently written root is one entry, not two.
        let src = &fs::canonicalize(src)?;
        let meta = fs::metadata(src)?;
        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_nanos());
        let path_hash = short_hash(&[src.as_os_str().as_encoded_bytes()]);
        let prefix = format!("{path_hash}_{}_", size.name());
        let version = short_hash(&[
            src.as_os_str().as_encoded_bytes(),
            size.name().as_bytes(),
            modified.to_string().as_bytes(),
            meta.len().to_string().as_bytes(),
        ]);
        Ok(Self {
            src: src.to_path_buf(),
            size,
            dir: paths.images_dir().join(project).join(sprout),
            stem: format!("{prefix}{version}"),
            prefix,
        })
    }

    /// The made file, if it is there.
    #[must_use]
    pub fn made(&self) -> Option<PathBuf> {
        ["jpg", "png"]
            .iter()
            .map(|ext| self.dir.join(format!("{}.{ext}", self.stem)))
            .find(|path| path.is_file())
    }

    /// Makes the version: decode, turn it upright, shrink to the size's long edge (never enlarge)
    /// and write it atomically. Older versions of the same path and size are removed.
    ///
    /// # Errors
    ///
    /// When the file isn't a readable JPEG, PNG or WebP, or is too large to decode, or the cache
    /// can't be written.
    pub fn render(&self) -> Result<PathBuf, ImageError> {
        let reader = ImageReader::open(&self.src)?.with_guessed_format()?;
        let mut decoder = reader.into_decoder()?;
        let mut limits = Limits::default();
        limits.max_alloc = Some(DECODE_ALLOC);
        decoder.set_limits(limits)?;
        let orientation = decoder.orientation()?;
        let mut img = DynamicImage::from_decoder(decoder)?;
        img.apply_orientation(orientation);
        let edge = self.size.edge();
        if img.width().max(img.height()) > edge {
            img = match self.size {
                // The grid shows many small ones: the cheap filter is enough.
                ImageSize::Grid => img.thumbnail(edge, edge),
                ImageSize::Carousel => img.resize(edge, edge, FilterType::Lanczos3),
            };
        }
        let (bytes, ext) = if img.color().has_alpha() {
            let mut out = Cursor::new(Vec::new());
            img.write_to(&mut out, image::ImageFormat::Png)?;
            (out.into_inner(), "png")
        } else {
            let mut out = Vec::new();
            JpegEncoder::new_with_quality(&mut out, 85).encode_image(&img.to_rgb8())?;
            (out, "jpg")
        };
        let name = format!("{}.{ext}", self.stem);
        let dest = self.dir.join(&name);
        crate::atomic::write(&dest, &bytes)?;
        // What an older save of this file made is garbage now.
        if let Ok(entries) = fs::read_dir(&self.dir) {
            for entry in entries.flatten() {
                let other = entry.file_name();
                let other = other.to_string_lossy();
                if other.starts_with(&self.prefix) && other != name {
                    let _ = fs::remove_file(entry.path());
                }
            }
        }
        Ok(dest)
    }
}

fn short_hash(parts: &[&[u8]]) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update(part);
        hash.update([0]);
    }
    hash.finalize()
        .iter()
        .take(8)
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Removes everything cached for a project (it was closed).
pub fn clear_project(paths: &Paths, project: &str) {
    if check_id(project).is_ok() {
        let _ = fs::remove_dir_all(paths.images_dir().join(project));
    }
}

/// Removes everything cached for a sprout, in every project (it was uninstalled).
pub fn clear_sprout(paths: &Paths, sprout: &str) {
    if check_id(sprout).is_err() {
        return;
    }
    for project in fs::read_dir(paths.images_dir())
        .into_iter()
        .flatten()
        .flatten()
    {
        let _ = fs::remove_dir_all(project.path().join(sprout));
    }
}

/// The sprouts that have a cache in a project: the ones that asked for images there before.
#[must_use]
pub fn sprouts_with_cache(paths: &Paths, project: &str) -> Vec<String> {
    if check_id(project).is_err() {
        return Vec::new();
    }
    fs::read_dir(paths.images_dir().join(project))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().to_str().map(str::to_owned))
        .collect()
}

/// The images of a project, for the scan on open (hidden and tool folders skipped, and a bound
/// on how many).
#[must_use]
pub fn scan(root: &Path) -> Vec<PathBuf> {
    let walk = ignore::WalkBuilder::new(root)
        .max_depth(Some(12))
        .filter_entry(|entry| {
            !matches!(
                entry.file_name().to_str(),
                Some("node_modules" | "target" | ".git" | ".croft")
            )
        })
        .build();
    walk.flatten()
        .filter(|entry| entry.file_type().is_some_and(|t| t.is_file()) && is_image(entry.path()))
        .map(ignore::DirEntry::into_path)
        .take(SCAN_LIMIT)
        .collect()
}

/// The images next to `src` in its folder, in name order: the one before it and the one after.
#[must_use]
pub fn neighbours(src: &Path) -> Vec<PathBuf> {
    let Some(dir) = src.parent() else {
        return Vec::new();
    };
    let mut siblings: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && is_image(path))
        .collect();
    siblings.sort_by_key(|path| path.file_name().map(|name| name.to_ascii_lowercase_lossy()));
    let Some(at) = siblings.iter().position(|path| path == src) else {
        return Vec::new();
    };
    let mut near = Vec::new();
    if at > 0 {
        near.push(siblings[at - 1].clone());
    }
    if let Some(next) = siblings.get(at + 1) {
        near.push(next.clone());
    }
    near
}

trait LowerLossy {
    fn to_ascii_lowercase_lossy(&self) -> String;
}

impl LowerLossy for std::ffi::OsStr {
    fn to_ascii_lowercase_lossy(&self) -> String {
        self.to_string_lossy().to_ascii_lowercase()
    }
}

/// Who gets `fs.imageReady` when a version is made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiter {
    pub field: String,
    pub sprout: String,
    pub uri: String,
}

/// How urgent a job is: what a sprout asked for, then the neighbours of the one on show, then the
/// scan of the whole project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    Asked = 0,
    Ahead = 1,
    Scan = 2,
}

/// Which jobs a worker may take. One worker of the pool only makes what a sprout asked for or
/// what the carousel needs next, so the scan of a big project never holds every worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lane {
    /// Asked and Ahead jobs only.
    Visible,
    /// Anything, the most urgent first.
    Any,
}

/// How many workers make versions: the cores but one, at least two (one of them is
/// [`Lane::Visible`]) and at most eight, however many images are waiting.
#[must_use]
pub fn pool_size() -> usize {
    std::thread::available_parallelism()
        .map_or(2, std::num::NonZeroUsize::get)
        .saturating_sub(1)
        .clamp(2, 8)
}

#[derive(Default)]
struct Inner {
    queues: [VecDeque<Version>; 3],
    /// Versions queued or being made, so an ask for one that's coming adds only a waiter.
    queued: HashSet<PathBuf>,
    waiters: HashMap<PathBuf, Vec<Waiter>>,
    /// Versions that couldn't be made (by stem; a changed file has another stem).
    failed: HashSet<PathBuf>,
    /// `(project, sprout)` pairs whose project was scanned in this run.
    scanned: HashSet<(String, String)>,
    stop: bool,
}

/// The queue the background thread works through.
#[derive(Default)]
pub struct Queue {
    inner: Mutex<Inner>,
    wake: Condvar,
}

/// What a version is right now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Ready(PathBuf),
    Pending,
    Failed,
}

impl Queue {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn key(version: &Version) -> PathBuf {
        version.dir.join(&version.stem)
    }

    /// Where a version stands. A version that isn't made or on its way is queued at `priority`;
    /// a `waiter` is told through `fs.imageReady` when it is made.
    pub fn ask(&self, version: &Version, priority: Priority, waiter: Option<Waiter>) -> State {
        if let Some(made) = version.made() {
            return State::Ready(made);
        }
        let key = Self::key(version);
        let mut inner = self.lock();
        if inner.failed.contains(&key) {
            return State::Failed;
        }
        if let Some(waiter) = waiter {
            let waiting = inner.waiters.entry(key.clone()).or_default();
            if !waiting.contains(&waiter) {
                waiting.push(waiter);
            }
        }
        if inner.queued.insert(key) {
            inner.queues[priority as usize].push_back(version.clone());
        } else {
            // Asked for again while waiting in a slower line: it moves up to this one.
            let line = priority as usize;
            for slower in line + 1..inner.queues.len() {
                if let Some(at) = inner.queues[slower].iter().position(|v| v == version) {
                    if let Some(job) = inner.queues[slower].remove(at) {
                        inner.queues[line].push_back(job);
                    }
                    break;
                }
            }
        }
        drop(inner);
        // All of them: a worker that may not take this job must not eat the wake-up.
        self.wake.notify_all();
        State::Pending
    }

    /// Whether this `(project, sprout)` was already scanned in this run; marks it scanned.
    pub fn first_scan(&self, project: &str, sprout: &str) -> bool {
        self.lock()
            .scanned
            .insert((project.to_owned(), sprout.to_owned()))
    }

    /// Forgets what is queued for a project and what was scanned (it was closed).
    pub fn forget_project(&self, project: &str, dir: &Path) {
        let mut inner = self.lock();
        let belongs = |v: &Version| v.dir.starts_with(dir);
        for queue in &mut inner.queues {
            queue.retain(|v| !belongs(v));
        }
        inner.queued.retain(|key| !key.starts_with(dir));
        inner.waiters.retain(|key, _| !key.starts_with(dir));
        inner.failed.retain(|key| !key.starts_with(dir));
        inner.scanned.retain(|(p, _)| p != project);
    }

    /// Forgets what is queued for a sprout (it was uninstalled).
    pub fn forget_sprout(&self, sprout: &str) {
        let mut inner = self.lock();
        let mine = |dir: &Path| dir.file_name().is_some_and(|name| name == sprout);
        for queue in &mut inner.queues {
            queue.retain(|v| !mine(&v.dir));
        }
        inner.queued.retain(|key| !key.parent().is_some_and(mine));
        inner
            .waiters
            .retain(|key, _| !key.parent().is_some_and(mine));
        inner.failed.retain(|key| !key.parent().is_some_and(mine));
        inner.scanned.retain(|(_, s)| s != sprout);
    }

    /// Stops the thread that is waiting on this queue.
    pub fn stop(&self) {
        self.lock().stop = true;
        self.wake.notify_all();
    }

    /// The next version a worker of this `lane` makes, waiting up to `wait` for one; `None` on
    /// timeout or stop. The most urgent line goes first: Asked, then Ahead, then Scan.
    pub fn next(&self, wait: std::time::Duration, lane: Lane) -> Option<Version> {
        let reach = match lane {
            Lane::Visible => 2,
            Lane::Any => 3,
        };
        let mut inner = self.lock();
        loop {
            if inner.stop {
                return None;
            }
            if let Some(job) = inner.queues[..reach]
                .iter_mut()
                .find_map(VecDeque::pop_front)
            {
                return Some(job);
            }
            let (guard, timeout) = self
                .wake
                .wait_timeout(inner, wait)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            inner = guard;
            if timeout.timed_out() && inner.queues[..reach].iter().all(VecDeque::is_empty) {
                return None;
            }
        }
    }

    /// Records the outcome of making `version`: who was waiting for it, and whether it failed.
    pub fn done(&self, version: &Version, made: bool) -> Vec<Waiter> {
        let key = Self::key(version);
        let mut inner = self.lock();
        inner.queued.remove(&key);
        if !made {
            inner.failed.insert(key.clone());
        }
        inner.waiters.remove(&key).unwrap_or_default()
    }
}
