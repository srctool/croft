// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Storage and memory numbers (FR-11, H20, H21) against a fixture tree in temp directories.

// The helpers are test code too; clippy only exempts the `#[test]` functions themselves.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;

use croft_core::paths::Paths;
use croft_core::usage::{
    BUDGET_FLOOR_MB, clamp_budget_mb, clear_sprout_cache, clear_tool_cache, default_budget_mb,
    memory, storage_report,
};

fn put(path: &Path, bytes: usize) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, vec![0; bytes]).unwrap();
}

#[test]
fn fr11_storage_numbers_match_a_fixture_tree() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::under(dir.path());
    for field in ["software", "streaming"] {
        put(&paths.field_dir(field).unwrap().join("field.toml"), 10);
    }
    put(
        &paths
            .storage_dir("software", "acme.notes")
            .unwrap()
            .join("db"),
        100,
    );
    put(
        &paths
            .sprout_cache_dir("software", "acme.notes")
            .unwrap()
            .join("a"),
        40,
    );
    put(
        &paths
            .sprout_cache_dir("streaming", "acme.notes")
            .unwrap()
            .join("b"),
        2,
    );
    put(&paths.state_dir("software").unwrap().join("p.json"), 5);
    put(&paths.tool_cache().join("rust-analyzer/bin"), 1000);

    let report = storage_report(&paths).unwrap();
    assert_eq!(report.tool_cache, 1000);
    let bytes: Vec<(&str, u64)> = report
        .fields
        .iter()
        .map(|f| (f.id.as_str(), f.bytes))
        .collect();
    assert_eq!(
        bytes,
        [("software", 10 + 100 + 40 + 5), ("streaming", 10 + 2)]
    );

    clear_sprout_cache(&paths, "acme.notes").unwrap();
    clear_tool_cache(&paths).unwrap();
    clear_tool_cache(&paths).unwrap();
    let after = storage_report(&paths).unwrap();
    assert_eq!(after.tool_cache, 0);
    // The sprout's data stays; only caches went.
    assert_eq!(after.fields[0].bytes, 10 + 100 + 5);
    assert!(clear_sprout_cache(&paths, "../x").is_err());
}

#[cfg(unix)]
#[test]
fn fr11_a_link_is_not_followed_when_counting() {
    let dir = tempfile::tempdir().unwrap();
    put(&dir.path().join("outside/big"), 500);
    put(&dir.path().join("in/small"), 3);
    std::os::unix::fs::symlink(dir.path().join("outside"), dir.path().join("in/link")).unwrap();
    // Named in full: this test, and so the use, exists only on Unix.
    assert_eq!(croft_core::usage::dir_size(&dir.path().join("in")), 3);
}

#[test]
fn fr11_the_memory_budget_defaults_and_stays_in_bounds() {
    assert_eq!(default_budget_mb(16_384), 600);
    assert_eq!(default_budget_mb(2_000), 300);
    assert_eq!(clamp_budget_mb(5, 8_000), BUDGET_FLOOR_MB);
    assert_eq!(clamp_budget_mb(99_999, 8_000), 8_000);
    assert_eq!(clamp_budget_mb(700, 8_000), 700);
}

#[test]
fn fr11_memory_is_measured_for_this_process() {
    let now = memory();
    assert!(now.total_mb > 0);
    assert!(now.croft_mb > 0 && now.croft_mb < now.total_mb);
}
