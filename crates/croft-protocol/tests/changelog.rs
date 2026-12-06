// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! ADR-44: a change to the plugin API gets a changelog entry, with a version bump, before
//! anything uses it.

#[test]
fn fr40_every_api_version_has_a_changelog_entry() {
    let changelog = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/CHANGELOG.md"))
        .expect("CHANGELOG.md");
    let heading = format!("## [{}]", croft_protocol::API_VERSION);
    assert!(
        changelog.contains(&heading),
        "CHANGELOG.md has no `{heading}` entry for API_VERSION"
    );
}

#[test]
fn fr40_the_crate_version_and_the_api_version_are_published_together() {
    // v0 is published as one tag, so the crates and the API move together (L0-7).
    assert_eq!(env!("CARGO_PKG_VERSION"), croft_protocol::API_VERSION);
}
