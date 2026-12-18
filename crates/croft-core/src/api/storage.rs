// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `storage`: a sprout's private data and cache folders, per field. The paths are OS paths on
//! the sprout's own device and belong to its sidecar (`fs.direct`-like trust, ADR-64); a view
//! gets none (ADR-58) and reads files with `fs` and addresses. The cache stays under a cap:
//! past it, the oldest files go first.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::{Value, json};

use super::{Api, Endpoint, Origin, denied, fail};
use crate::standin::CallError;
use crate::usage::dir_size;

fn io() -> CallError {
    fail(
        -32603,
        "croft-api-storage-io",
        "Croft couldn't prepare that folder.",
    )
}

/// Removes the oldest files under `dir` until it holds at most `cap` bytes.
pub(super) fn evict(dir: &Path, cap: u64) {
    let mut files = Vec::new();
    collect(dir, &mut files);
    let mut total: u64 = files.iter().map(|(_, _, size)| size).sum();
    if total <= cap {
        return;
    }
    files.sort_by_key(|(modified, path, _)| (*modified, path.clone()));
    for (_, path, size) in files {
        if total <= cap {
            break;
        }
        if fs::remove_file(&path).is_ok() {
            total -= size;
        }
    }
}

fn collect(dir: &Path, out: &mut Vec<(SystemTime, PathBuf, u64)>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if kind.is_dir() {
            collect(&path, out);
        } else if kind.is_file()
            && let Ok(meta) = entry.metadata()
        {
            out.push((
                meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                path,
                meta.len(),
            ));
        }
    }
}

impl Api {
    pub(super) fn storage(&self, origin: &Origin<'_>, method: &str) -> Result<Value, CallError> {
        let paths = |_| io();
        let data = self
            .paths
            .storage_dir(origin.field, origin.sprout)
            .map_err(paths)?;
        let cache = self
            .paths
            .sprout_cache_dir(origin.field, origin.sprout)
            .map_err(paths)?;
        match method {
            "storage.usage" => {
                evict(&cache, self.cache_cap);
                Ok(json!({ "dataBytes": dir_size(&data), "cacheBytes": dir_size(&cache) }))
            }
            _ => {
                if origin.endpoint != Endpoint::Sidecar {
                    return Err(denied(
                        "croft-api-storage-path-view",
                        "Only a sprout's sidecar gets a path; a view reads files by address.",
                    ));
                }
                let folder = if method == "storage.path" {
                    data
                } else {
                    // Asking for the cache is the moment to keep it under its cap.
                    evict(&cache, self.cache_cap);
                    cache
                };
                fs::create_dir_all(&folder).map_err(|_| io())?;
                let path = folder.to_str().ok_or_else(io)?;
                Ok(json!({ "path": path }))
            }
        }
    }
}
