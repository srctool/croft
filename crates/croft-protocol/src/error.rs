// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Error codes and ranges shared by the host, the SDKs and every sprout.
//!
//! Spec: Plugin API › Errors. Every RPC error carries a numeric `code` from the shared
//! ranges, and `data.code` with a stable string code in the `module-layer-function-type`
//! form (Sprout Development › Conventions › Errors). `data.detail` is for logs only.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A JSON-RPC `error.code` from the shared ranges.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    /// `-32700`: the bytes weren't valid JSON.
    ParseError,
    /// `-32600`: valid JSON, but not a valid request.
    InvalidRequest,
    /// `-32601`: no such method.
    MethodNotFound,
    /// `-32602`: the params don't match the method.
    InvalidParams,
    /// `-32603`: a fault inside the receiver.
    InternalError,
    /// `-32000`: denied by the permission broker.
    PermissionDenied,
    /// `-32001`: the request was cancelled.
    Cancelled,
    /// `-32002`: the file, project or entry doesn't exist.
    NotFound,
    /// `-32003`: already exists, or changed meanwhile.
    Conflict,
    /// `-32004`: an interface without a provider, or a part that's off.
    NotAvailable,
    /// `-32005`: the API version is too old for this method (also: `initialize` with an
    /// `api` range the host can't serve).
    ApiVersionTooOld,
    /// `-32010…-32099`: the sprout's own, documented in its `03 - Protocol`.
    Sprout(i64),
    /// Any other code: a JSON-RPC code this contract doesn't name, a reserved code in the
    /// host's range, or an application code outside the reserved block. Kept as is so a
    /// newer peer's codes survive a round trip.
    Other(i64),
}

/// Which shared range a code falls in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorRange {
    /// `-32700…-32600`: JSON-RPC's own.
    JsonRpc,
    /// `-32000…-32009`: the host's codes (permission, cancelled, not found…).
    Host,
    /// `-32010…-32099`: the sprout's own.
    Sprout,
    /// The rest of JSON-RPC's reserved block `-32768…-32000` that this contract doesn't use.
    Reserved,
    /// Outside the reserved block.
    Application,
}

impl ErrorCode {
    /// The first code of the sprouts' own range (`-32010`).
    pub const SPROUT_FIRST: i64 = -32010;
    /// The last code of the sprouts' own range (`-32099`).
    pub const SPROUT_LAST: i64 = -32099;

    /// A sprout's own code, or `None` when `code` is outside `-32010…-32099`.
    pub fn sprout(code: i64) -> Option<Self> {
        (Self::SPROUT_LAST..=Self::SPROUT_FIRST)
            .contains(&code)
            .then_some(Self::Sprout(code))
    }

    /// The numeric code sent on the wire.
    pub fn code(self) -> i64 {
        match self {
            Self::ParseError => -32700,
            Self::InvalidRequest => -32600,
            Self::MethodNotFound => -32601,
            Self::InvalidParams => -32602,
            Self::InternalError => -32603,
            Self::PermissionDenied => -32000,
            Self::Cancelled => -32001,
            Self::NotFound => -32002,
            Self::Conflict => -32003,
            Self::NotAvailable => -32004,
            Self::ApiVersionTooOld => -32005,
            Self::Sprout(code) | Self::Other(code) => code,
        }
    }

    /// Maps a numeric code back; never fails, unknown codes become [`ErrorCode::Other`].
    pub fn from_code(code: i64) -> Self {
        match code {
            -32700 => Self::ParseError,
            -32600 => Self::InvalidRequest,
            -32601 => Self::MethodNotFound,
            -32602 => Self::InvalidParams,
            -32603 => Self::InternalError,
            -32000 => Self::PermissionDenied,
            -32001 => Self::Cancelled,
            -32002 => Self::NotFound,
            -32003 => Self::Conflict,
            -32004 => Self::NotAvailable,
            -32005 => Self::ApiVersionTooOld,
            _ => Self::sprout(code).unwrap_or(Self::Other(code)),
        }
    }

    /// The shared range this code belongs to.
    pub fn range(self) -> ErrorRange {
        match self.code() {
            -32700..=-32600 => ErrorRange::JsonRpc,
            -32009..=-32000 => ErrorRange::Host,
            Self::SPROUT_LAST..=Self::SPROUT_FIRST => ErrorRange::Sprout,
            -32768..=-32000 => ErrorRange::Reserved,
            _ => ErrorRange::Application,
        }
    }

    /// The standard message for codes this contract names.
    pub fn default_message(self) -> &'static str {
        match self {
            Self::ParseError => "Parse error",
            Self::InvalidRequest => "Invalid request",
            Self::MethodNotFound => "Method not found",
            Self::InvalidParams => "Invalid params",
            Self::InternalError => "Internal error",
            Self::PermissionDenied => "Permission denied",
            Self::Cancelled => "Cancelled",
            Self::NotFound => "Not found",
            Self::Conflict => "Conflict",
            Self::NotAvailable => "Not available",
            Self::ApiVersionTooOld => "API version too old",
            Self::Sprout(_) | Self::Other(_) => "Error",
        }
    }
}

impl Serialize for ErrorCode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i64(self.code())
    }
}

impl<'de> Deserialize<'de> for ErrorCode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        i64::deserialize(deserializer).map(Self::from_code)
    }
}

/// The JSON-RPC `error` object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RpcError {
    pub code: ErrorCode,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

/// The conventional shape of `error.data`: a stable string code plus a log-only detail.
/// Other fields may sit beside them (`served` on a refused `initialize`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ErrorData {
    /// `module-layer-function-type`, for example `croft-protocol-handshake-apiRange`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// For logs only; never shown to the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl RpcError {
    /// An error with the code's default message and no data.
    pub fn new(code: ErrorCode) -> Self {
        Self {
            code,
            message: code.default_message().to_owned(),
            data: None,
        }
    }

    /// An error with a message of its own.
    pub fn with_message(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            data: None,
        }
    }

    /// Sets `data.code` (and `data.detail`, when given), keeping other `data` fields.
    pub fn with_data_code(mut self, code: impl Into<String>, detail: Option<String>) -> Self {
        let mut data = match self.data.take() {
            Some(Value::Object(map)) => map,
            _ => serde_json::Map::new(),
        };
        data.insert("code".to_owned(), Value::String(code.into()));
        if let Some(detail) = detail {
            data.insert("detail".to_owned(), Value::String(detail));
        }
        self.data = Some(Value::Object(data));
        self
    }

    /// `data` read as [`ErrorData`], if it has that shape.
    pub fn error_data(&self) -> Option<ErrorData> {
        self.data
            .as_ref()
            .and_then(|data| serde_json::from_value(data.clone()).ok())
    }
}

impl std::fmt::Display for RpcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.message, self.code.code())
    }
}

impl std::error::Error for RpcError {}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every code in Plugin API › Errors, with its range.
    const NAMED: &[(ErrorCode, i64, ErrorRange)] = &[
        (ErrorCode::ParseError, -32700, ErrorRange::JsonRpc),
        (ErrorCode::InvalidRequest, -32600, ErrorRange::JsonRpc),
        (ErrorCode::MethodNotFound, -32601, ErrorRange::JsonRpc),
        (ErrorCode::InvalidParams, -32602, ErrorRange::JsonRpc),
        (ErrorCode::InternalError, -32603, ErrorRange::JsonRpc),
        (ErrorCode::PermissionDenied, -32000, ErrorRange::Host),
        (ErrorCode::Cancelled, -32001, ErrorRange::Host),
        (ErrorCode::NotFound, -32002, ErrorRange::Host),
        (ErrorCode::Conflict, -32003, ErrorRange::Host),
        (ErrorCode::NotAvailable, -32004, ErrorRange::Host),
        (ErrorCode::ApiVersionTooOld, -32005, ErrorRange::Host),
    ];

    #[test]
    fn fr40_every_named_error_code_maps_both_ways() {
        for &(code, number, range) in NAMED {
            assert_eq!(code.code(), number, "{code:?}");
            assert_eq!(ErrorCode::from_code(number), code, "{number}");
            assert_eq!(code.range(), range, "{code:?}");
            assert_ne!(code.default_message(), "Error", "{code:?}");
        }
    }

    #[test]
    fn fr40_the_sprout_range_is_minus_32010_to_minus_32099() {
        for number in -32099..=-32010 {
            let code = ErrorCode::from_code(number);
            assert_eq!(code, ErrorCode::Sprout(number));
            assert_eq!(code.range(), ErrorRange::Sprout);
            assert_eq!(code.code(), number);
        }
        assert_eq!(ErrorCode::sprout(-32009), None);
        assert_eq!(ErrorCode::sprout(-32100), None);
        assert_eq!(ErrorCode::sprout(-32050), Some(ErrorCode::Sprout(-32050)));
    }

    #[test]
    fn fr40_unnamed_codes_are_kept_with_their_range() {
        let cases = [
            (-32650, ErrorRange::JsonRpc),
            (-32006, ErrorRange::Host),
            (-32009, ErrorRange::Host),
            (-32100, ErrorRange::Reserved),
            (-32768, ErrorRange::Reserved),
            (-31999, ErrorRange::Application),
            (1, ErrorRange::Application),
        ];
        for (number, range) in cases {
            let code = ErrorCode::from_code(number);
            assert_eq!(code, ErrorCode::Other(number));
            assert_eq!(code.range(), range, "{number}");
            assert_eq!(code.code(), number);
        }
    }

    #[test]
    fn fr40_errors_round_trip_with_data_code_and_detail() {
        let error = RpcError::new(ErrorCode::PermissionDenied).with_data_code(
            "croft-broker-check-denied",
            Some("fs.write outside the project".to_owned()),
        );
        let json = serde_json::to_value(&error).expect("serializes");
        assert_eq!(
            json,
            serde_json::json!({
                "code": -32000,
                "message": "Permission denied",
                "data": { "code": "croft-broker-check-denied", "detail": "fs.write outside the project" }
            })
        );
        let back: RpcError = serde_json::from_value(json).expect("deserializes");
        assert_eq!(back, error);
        let data = back.error_data().expect("has data");
        assert_eq!(data.code.as_deref(), Some("croft-broker-check-denied"));
    }

    #[test]
    fn fr40_data_code_keeps_other_data_fields() {
        let mut error = RpcError::new(ErrorCode::ApiVersionTooOld);
        error.data = Some(serde_json::json!({ "served": "0.1.0" }));
        let error = error.with_data_code("croft-protocol-handshake-apiRange", None);
        assert_eq!(
            error.data,
            Some(
                serde_json::json!({ "served": "0.1.0", "code": "croft-protocol-handshake-apiRange" })
            )
        );
    }
}
