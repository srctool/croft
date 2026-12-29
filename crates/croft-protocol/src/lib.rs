// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Croft's plugin API contract: the types, schemas and JSON-RPC codec that the host,
//! the SDKs and every sprout share (plugin API v0, ADR-44).
//!
//! Spec: `docs/design/05 - Host Development/03 - Plugin API.md`.
//!
//! - [`message`]: JSON-RPC 2.0 requests, notifications and responses, for both transports.
//! - [`framing`]: `Content-Length` framing for sidecars over stdio (sans-IO).
//! - [`handshake`]: `initialize`, `initialized`, `shutdown`, `exit`, `$/cancelRequest`,
//!   `$/progress`, and the `api` range check.
//! - [`error`]: the shared error codes and ranges.
//! - [`generated`]: the API's request, result and event types, from `schema/api/*.json`.
//! - `codec` (feature `tokio`): a `tokio_util::codec` over the framing.
//! - `manifest` (feature `manifest`): reading and validating `sprout.toml`.

pub mod error;
pub mod framing;
#[rustfmt::skip]
pub mod generated;
pub mod handshake;
pub mod message;

#[cfg(feature = "tokio")]
pub mod codec;
#[cfg(feature = "manifest")]
pub mod manifest;

pub use error::{ErrorCode, ErrorData, ErrorRange, RpcError};
pub use message::{DecodeError, Id, Message, Notification, Request, Response, Transport};

/// The plugin API version this crate describes.
pub const API_VERSION: &str = "0.10.1";

/// [`API_VERSION`] parsed, for [`handshake::check_api_range`].
pub fn api_version() -> semver::Version {
    // A constant checked by the test below, so parsing can't fail at run time.
    semver::Version::parse(API_VERSION).unwrap_or_else(|_| semver::Version::new(0, 0, 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_version_is_pre_release_semver() {
        assert!(semver::Version::parse(API_VERSION).is_ok());
        assert_eq!(api_version().major, 0);
    }
}
