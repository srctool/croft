// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Atomic file writes: write a temp file next to the target, then rename it over the target, so a
//! crash or a full disk leaves the old file whole (ADR-63).

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Writes `bytes` to `path` atomically, creating missing parent folders.
///
/// # Errors
///
/// Returns the I/O error of the step that failed; the target is then unchanged.
pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    write_with(path, bytes, || Ok(()))
}

/// Like [`write`], with a hook that runs after the temp file is complete and before the rename.
/// Tests use it to stand in for a crash at the worst moment.
///
/// # Errors
///
/// Returns the I/O error of the step that failed, or the hook's; the target is then unchanged and
/// the temp file is removed.
pub fn write_with(
    path: &Path,
    bytes: &[u8],
    before_rename: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no parent"))?;
    fs::create_dir_all(parent)?;
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no file name"))?
        .to_string_lossy();
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let temp = parent.join(format!(".{name}.tmp-{}-{n}", std::process::id()));
    let result = (|| {
        let mut file = File::create(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        before_rename()?;
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        // Best effort: the temp file is ours, and the target was never touched.
        let _ = fs::remove_file(&temp);
    }
    result
}
