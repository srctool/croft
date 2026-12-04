// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Croft's plugin API contract: the types, schemas and JSON-RPC codec that the host,
//! the SDKs and every sprout share (plugin API v0, ADR-44).
//!
//! Spec: `docs/design/05 - Host Development/03 - Plugin API.md`. Built in L0
//! (`plans/L0.md`); nothing is implemented yet.

/// The plugin API version this crate describes.
pub const API_VERSION: &str = "0.0.0";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_version_is_pre_release() {
        assert!(API_VERSION.starts_with("0."));
    }
}
