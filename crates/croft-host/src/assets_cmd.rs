// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The asset service in the app (L2-13, ADR-63). `croft_core::assets` keeps `.croft/assets.lock`;
//! `fs.rename` already updates it. This looks for files that moved outside Croft (the Finder, a
//! checkout) when a sprout is focused, so a sprout that wakes finds its references current.

use std::path::Path;

use croft_core::assets::Lock;

/// Brings the project's lock up to date with the files on disk. A project with no lock is left
/// alone; a failure is logged and never stops the sprout from opening.
pub fn reconcile(root: &Path) {
    if !Lock::exists(root) {
        return;
    }
    let result = Lock::load(root).and_then(|mut lock| {
        let report = lock.reconcile(root)?;
        if !report.moved.is_empty() {
            lock.save(root)?;
        }
        Ok(report)
    });
    match result {
        Ok(report) if !report.missing.is_empty() => {
            tracing::info!(
                "{} asset(s) can't be found in this project",
                report.missing.len()
            );
        }
        Ok(_) => {}
        Err(e) => tracing::warn!("the asset lock couldn't be brought up to date: {e}"),
    }
}
