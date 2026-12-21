// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The handshake and the protocol-level notifications.
//!
//! Spec: Plugin API › Handshake and Transport.
//!
//! | Step | |
//! |---|---|
//! | `initialize` | host → sidecar, or the view's first call: [`InitializeParams`] → [`InitializeResult`] |
//! | `initialized` | notification; the sprout may now call the API |
//! | `shutdown` / `exit` | host → sidecar before stopping it |
//!
//! Any request can be cancelled with `$/cancelRequest`, and long ones report `$/progress`.
//! The params types here are written by hand; L0-3 generates the namespaces' types from
//! the JSON Schemas and checks these against them.

use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::{ErrorCode, RpcError};
use crate::message::{Id, Notification, Request};

/// Method names of the handshake and the protocol notifications.
pub mod methods {
    pub const INITIALIZE: &str = "initialize";
    pub const INITIALIZED: &str = "initialized";
    pub const SHUTDOWN: &str = "shutdown";
    pub const EXIT: &str = "exit";
    pub const CANCEL_REQUEST: &str = "$/cancelRequest";
    pub const PROGRESS: &str = "$/progress";
}

/// `{ id, version }` of the sprout being started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SproutInfo {
    pub id: String,
    pub version: String,
}

/// An object named by its id (`field`, `device`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdRef {
    pub id: String,
}

/// `initialize` params: `{ apiVersion, sprout: { id, version }, field: { id }, device: { id }, locale, theme }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitializeParams {
    /// The plugin API version the host serves.
    pub api_version: Version,
    pub sprout: SproutInfo,
    pub field: IdRef,
    /// The device the sprout runs for; local unless a remote project (ADR-58).
    pub device: IdRef,
    /// BCP 47, for example `en` or `id-ID`.
    pub locale: String,
    /// The field's theme tokens (`--camo-*` names to values); typed in L0-3.
    pub theme: Value,
}

/// `initialize` result: what the sprout offers. Free-form in v0 until L0-3's schemas.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InitializeResult {
    #[serde(default)]
    pub capabilities: Map<String, Value>,
}

/// `$/cancelRequest` params.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CancelParams {
    pub id: Id,
}

/// A `$/progress` token: an integer or a string, like a request id.
pub type ProgressToken = Id;

/// `$/progress` params: `{ token, value }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProgressParams {
    pub token: ProgressToken,
    pub value: Value,
}

impl InitializeParams {
    pub fn into_request(self, id: impl Into<Id>) -> Request {
        Request::new(id, methods::INITIALIZE, Some(to_params(&self)))
    }
}

impl CancelParams {
    pub fn into_notification(self) -> Notification {
        Notification::new(methods::CANCEL_REQUEST, Some(to_params(&self)))
    }
}

impl ProgressParams {
    pub fn into_notification(self) -> Notification {
        Notification::new(methods::PROGRESS, Some(to_params(&self)))
    }
}

/// `initialized`, `exit`: notifications without params.
pub fn initialized() -> Notification {
    Notification::new(methods::INITIALIZED, None)
}

pub fn exit() -> Notification {
    Notification::new(methods::EXIT, None)
}

/// `shutdown`: a request without params; the sidecar answers `null` and waits for `exit`.
pub fn shutdown(id: impl Into<Id>) -> Request {
    Request::new(id, methods::SHUTDOWN, None)
}

fn to_params<T: Serialize>(params: &T) -> Value {
    // These structs hold only strings, numbers and JSON values, which always serialize.
    serde_json::to_value(params).unwrap_or(Value::Null)
}

/// The oldest minor of the 0.x plugin API this host still serves.
///
/// Under 1.0 a minor bump normally counts as breaking, so `^0.6` would stop matching at 0.7. Every
/// minor since 0.6 only added to the API, so a host serves the sprouts written for any minor from
/// here up to its own. Raise this in the same change that makes a breaking change, and say so in the
/// changelog; from 1.0 plain semver does the job and this no longer applies.
pub const OLDEST_SERVED_MINOR: u64 = 6;

/// Whether a host serving `served` can run a sprout that declared `requirement`.
///
/// That is plain semver, plus: under 1.0 the host also serves ranges written for an older minor,
/// back to [`OLDEST_SERVED_MINOR`] (a `^0.6` sprout runs on a 0.7 host).
pub fn serves(requirement: &VersionReq, served: &Version) -> bool {
    if requirement.matches(served) {
        return true;
    }
    if served.major != 0 {
        return false;
    }
    // A range for an older minor matches that minor's newest patch, so `^0.6.2` and `0.6.*` pass.
    (OLDEST_SERVED_MINOR..served.minor)
        .any(|minor| requirement.matches(&Version::new(0, minor, u64::MAX)))
}

/// Checks a sprout's `api` range (from its manifest) against the version the host serves.
///
/// The host refuses a sprout whose range it can't serve: `initialize` fails with `-32005`,
/// `data.code` `croft-protocol-handshake-apiRange` and `data.served` the host's version
/// (ruling in `plans/progress.md`). A range that doesn't parse is `-32602`.
pub fn check_api_range(range: &str, served: &Version) -> Result<(), RpcError> {
    let requirement = VersionReq::parse(range).map_err(|err| {
        RpcError::with_message(
            ErrorCode::InvalidParams,
            format!("The sprout's api range {range:?} isn't a version range."),
        )
        .with_data_code(
            "croft-protocol-handshake-apiRangeInvalid",
            Some(err.to_string()),
        )
    })?;
    if serves(&requirement, served) {
        return Ok(());
    }
    let mut error = RpcError::with_message(
        ErrorCode::ApiVersionTooOld,
        format!("This sprout needs plugin API {range}; Croft serves {served}."),
    );
    error.data = Some(serde_json::json!({ "served": served.to_string() }));
    Err(error.with_data_code("croft-protocol-handshake-apiRange", None))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::{Message, Transport};
    use serde_json::json;

    fn params() -> InitializeParams {
        InitializeParams {
            api_version: Version::new(0, 1, 0),
            sprout: SproutInfo {
                id: "srctool.bloom".to_owned(),
                version: "0.1.0".to_owned(),
            },
            field: IdRef {
                id: "software".to_owned(),
            },
            device: IdRef {
                id: "local".to_owned(),
            },
            locale: "en".to_owned(),
            theme: json!({ "--camo-color-primary": "#61afef" }),
        }
    }

    #[test]
    fn fr40_initialize_has_the_documented_shape() {
        let request = params().into_request(1);
        assert_eq!(request.method, "initialize");
        assert_eq!(
            request.params,
            Some(json!({
                "apiVersion": "0.1.0",
                "sprout": { "id": "srctool.bloom", "version": "0.1.0" },
                "field": { "id": "software" },
                "device": { "id": "local" },
                "locale": "en",
                "theme": { "--camo-color-primary": "#61afef" }
            }))
        );
        let back: InitializeParams = request.params_as().expect("reads back");
        assert_eq!(back, params());
    }

    #[test]
    fn fr40_initialize_result_carries_capabilities() {
        let request = params().into_request(1);
        let response = request.ok(json!({ "capabilities": { "mcpTools": true } }));
        let bytes = Message::from(response).to_vec();
        let Message::Response(response) =
            Message::decode(&bytes, Transport::Stdio).expect("decodes")
        else {
            panic!("expected a response");
        };
        let result: InitializeResult =
            serde_json::from_value(response.outcome.expect("ok")).expect("shape");
        assert_eq!(result.capabilities.get("mcpTools"), Some(&json!(true)));

        let empty: InitializeResult = serde_json::from_value(json!({})).expect("defaults");
        assert!(empty.capabilities.is_empty());
    }

    #[test]
    fn fr40_initialize_with_missing_fields_is_invalid_params() {
        let request = Request::new(
            1,
            methods::INITIALIZE,
            Some(json!({ "apiVersion": "0.1.0" })),
        );
        let error = request
            .params_as::<InitializeParams>()
            .expect_err("incomplete");
        assert_eq!(error.code, ErrorCode::InvalidParams);
    }

    #[test]
    fn fr40_handshake_notifications_and_shutdown() {
        assert_eq!(
            Message::from(initialized()).to_value(),
            json!({ "jsonrpc": "2.0", "method": "initialized" })
        );
        assert_eq!(
            Message::from(exit()).to_value(),
            json!({ "jsonrpc": "2.0", "method": "exit" })
        );
        assert_eq!(
            Message::from(shutdown(9)).to_value(),
            json!({ "jsonrpc": "2.0", "id": 9, "method": "shutdown" })
        );
    }

    #[test]
    fn fr40_cancel_request_names_the_request_id() {
        for id in [Id::Number(4), Id::from("req-4")] {
            let notification = CancelParams { id: id.clone() }.into_notification();
            assert_eq!(notification.method, "$/cancelRequest");
            let back: CancelParams = notification.params_as().expect("reads back");
            assert_eq!(back.id, id);
        }
    }

    #[test]
    fn fr40_progress_carries_a_token_and_a_value() {
        let notification = ProgressParams {
            token: Id::from("thumbs"),
            value: json!({ "done": 3, "total": 10 }),
        }
        .into_notification();
        assert_eq!(
            Message::from(notification.clone()).to_value(),
            json!({
                "jsonrpc": "2.0",
                "method": "$/progress",
                "params": { "token": "thumbs", "value": { "done": 3, "total": 10 } }
            })
        );
        let back: ProgressParams = notification.params_as().expect("reads back");
        assert_eq!(back.token, Id::from("thumbs"));
    }

    #[test]
    fn fr40_the_host_serves_matching_api_ranges() {
        let served = Version::new(0, 1, 2);
        for range in ["^0.1", "0.1.2", ">=0.1, <0.2", "~0.1.0", "*"] {
            assert!(check_api_range(range, &served).is_ok(), "{range}");
        }
    }

    #[test]
    fn fr40_the_host_refuses_a_range_it_cant_serve_with_32005() {
        let served = Version::new(0, 1, 2);
        for range in ["^1.0", "^0.2", ">=0.1.3", "=0.1.1"] {
            let error = check_api_range(range, &served).expect_err(range);
            assert_eq!(error.code, ErrorCode::ApiVersionTooOld, "{range}");
            let data = error.data.clone().expect("data");
            assert_eq!(data["served"], json!("0.1.2"));
            assert_eq!(data["code"], json!("croft-protocol-handshake-apiRange"));
        }
    }

    #[test]
    fn fr40_a_host_serves_the_ranges_of_the_minors_since_the_oldest_it_still_serves() {
        // The host is 0.7.0 and still serves 0.6 sprouts: nothing since 0.6 broke them.
        let served = Version::new(0, OLDEST_SERVED_MINOR + 1, 0);
        for range in ["^0.6", "^0.6.2", "~0.6.0", "^0.7", ">=0.6, <0.8", "0.6.*"] {
            assert!(check_api_range(range, &served).is_ok(), "{range}");
        }
        // Older than the oldest served minor, newer than the host, or another major: refused.
        for range in ["^0.5", "^0.8", "^1.0", "=0.5.9", ">=0.7.1"] {
            let error = check_api_range(range, &served).expect_err(range);
            assert_eq!(error.code, ErrorCode::ApiVersionTooOld, "{range}");
        }
    }

    #[test]
    fn fr40_a_range_after_one_point_oh_is_plain_semver() {
        // From 1.0 a minor is additive by rule, so `^1.0` already serves 1.x and the oldest-minor
        // rule above stops applying.
        let served = Version::new(1, 3, 0);
        assert!(check_api_range("^1.0", &served).is_ok());
        assert!(check_api_range("^0.6", &served).is_err());
    }

    #[test]
    fn fr40_an_unreadable_api_range_is_invalid_params() {
        let error =
            check_api_range("one point oh", &Version::new(0, 1, 0)).expect_err("not a range");
        assert_eq!(error.code, ErrorCode::InvalidParams);
        assert_eq!(
            error.error_data().and_then(|data| data.code).as_deref(),
            Some("croft-protocol-handshake-apiRangeInvalid")
        );
    }
}
