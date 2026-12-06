// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! JSON-RPC 2.0 messages: requests, notifications and responses.
//!
//! Spec: Plugin API › Transport. Views and sidecars use the same messages; on the view
//! transport (`postMessage`) the `"jsonrpc"` member may be left out, on stdio it's required
//! (ruling in `plans/progress.md`). Unknown members are ignored so a newer peer can add
//! fields. Batches aren't part of the plugin API.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::{ErrorCode, RpcError};

/// The only `"jsonrpc"` value accepted and written.
pub const JSONRPC_VERSION: &str = "2.0";

/// Where a message travels; decides whether `"jsonrpc"` may be missing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    /// A sidecar over stdio with `Content-Length` framing: `"jsonrpc": "2.0"` is required.
    Stdio,
    /// A view over `postMessage` through the shell bridge: `"jsonrpc"` may be left out.
    View,
}

/// A request id: an integer or a string.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Id {
    Number(i64),
    String(String),
}

impl From<i64> for Id {
    fn from(id: i64) -> Self {
        Self::Number(id)
    }
}

impl From<&str> for Id {
    fn from(id: &str) -> Self {
        Self::String(id.to_owned())
    }
}

impl From<String> for Id {
    fn from(id: String) -> Self {
        Self::String(id)
    }
}

impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Number(id) => write!(f, "{id}"),
            Self::String(id) => write!(f, "{id:?}"),
        }
    }
}

/// A call that expects a response.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub id: Id,
    pub method: String,
    /// An object or an array when present.
    pub params: Option<Value>,
}

/// A call without an id; nothing answers it.
#[derive(Debug, Clone, PartialEq)]
pub struct Notification {
    pub method: String,
    /// An object or an array when present.
    pub params: Option<Value>,
}

/// The answer to a request.
#[derive(Debug, Clone, PartialEq)]
pub struct Response {
    /// `None` only for an error whose request id couldn't be read (a parse error).
    pub id: Option<Id>,
    pub outcome: Result<Value, RpcError>,
}

/// Any message on either transport.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    Request(Request),
    Notification(Notification),
    Response(Response),
}

/// A message that couldn't be decoded, with the error to answer it with.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("couldn't decode a message: {error}")]
pub struct DecodeError {
    /// The request's id when it could be read, so the answer can name it.
    pub id: Option<Id>,
    /// `-32700` for bad JSON, `-32600` for a message that isn't a valid request.
    pub error: RpcError,
}

impl DecodeError {
    fn parse(detail: String) -> Self {
        Self {
            id: None,
            error: RpcError::new(ErrorCode::ParseError)
                .with_data_code("croft-protocol-decode-parse", Some(detail)),
        }
    }

    fn invalid(id: Option<Id>, kind: &str, detail: impl Into<String>) -> Self {
        Self {
            id,
            error: RpcError::new(ErrorCode::InvalidRequest)
                .with_data_code(format!("croft-protocol-decode-{kind}"), Some(detail.into())),
        }
    }

    /// The error response to send back. JSON-RPC answers a message that couldn't be read
    /// even when it may have been a notification, since its kind isn't known.
    pub fn into_response(self) -> Response {
        Response {
            id: self.id,
            outcome: Err(self.error),
        }
    }
}

impl Request {
    pub fn new(id: impl Into<Id>, method: impl Into<String>, params: Option<Value>) -> Self {
        Self {
            id: id.into(),
            method: method.into(),
            params,
        }
    }

    /// Reads the params as `T`; a mismatch is `-32602` (invalid params).
    pub fn params_as<T: DeserializeOwned>(&self) -> Result<T, RpcError> {
        params_as(self.params.as_ref())
    }

    /// A success response to this request.
    pub fn ok(&self, result: Value) -> Response {
        Response {
            id: Some(self.id.clone()),
            outcome: Ok(result),
        }
    }

    /// An error response to this request.
    pub fn err(&self, error: RpcError) -> Response {
        Response {
            id: Some(self.id.clone()),
            outcome: Err(error),
        }
    }
}

impl Notification {
    pub fn new(method: impl Into<String>, params: Option<Value>) -> Self {
        Self {
            method: method.into(),
            params,
        }
    }

    /// Reads the params as `T`; a mismatch is `-32602` (invalid params).
    pub fn params_as<T: DeserializeOwned>(&self) -> Result<T, RpcError> {
        params_as(self.params.as_ref())
    }
}

fn params_as<T: DeserializeOwned>(params: Option<&Value>) -> Result<T, RpcError> {
    let params = params.cloned().unwrap_or(Value::Null);
    serde_json::from_value(params).map_err(|err| {
        RpcError::new(ErrorCode::InvalidParams)
            .with_data_code("croft-protocol-decode-params", Some(err.to_string()))
    })
}

impl Message {
    /// Decodes one message from JSON bytes (a frame body, or a `postMessage` payload
    /// serialized by the bridge).
    pub fn decode(bytes: &[u8], transport: Transport) -> Result<Self, DecodeError> {
        let value: Value =
            serde_json::from_slice(bytes).map_err(|err| DecodeError::parse(err.to_string()))?;
        Self::from_value(value, transport)
    }

    /// Decodes one message from a JSON value (a `postMessage` payload).
    pub fn from_value(value: Value, transport: Transport) -> Result<Self, DecodeError> {
        let Value::Object(mut object) = value else {
            let what = if value.is_array() {
                "batches aren't part of the plugin API"
            } else {
                "a message must be a JSON object"
            };
            return Err(DecodeError::invalid(None, "notObject", what));
        };

        // Read the id first so every later error can name it.
        let id = match object.remove("id") {
            None => None,
            Some(value) => Some(read_id(value)?),
        };

        match (object.remove("jsonrpc"), transport) {
            (Some(Value::String(version)), _) if version == JSONRPC_VERSION => {}
            (None, Transport::View) => {}
            (None, Transport::Stdio) => {
                return Err(DecodeError::invalid(
                    id.flatten(),
                    "version",
                    "`jsonrpc` must be \"2.0\" on stdio",
                ));
            }
            (Some(other), _) => {
                return Err(DecodeError::invalid(
                    id.flatten(),
                    "version",
                    format!("unsupported `jsonrpc` {other}"),
                ));
            }
        }

        if let Some(method) = object.remove("method") {
            return read_call(id, method, object.remove("params"));
        }
        read_response(id, object)
    }

    /// The message as a JSON value, always with `"jsonrpc": "2.0"`.
    pub fn to_value(&self) -> Value {
        let mut object = Map::new();
        object.insert("jsonrpc".to_owned(), Value::from(JSONRPC_VERSION));
        match self {
            Self::Request(request) => {
                object.insert("id".to_owned(), id_value(Some(&request.id)));
                object.insert("method".to_owned(), Value::from(request.method.as_str()));
                if let Some(params) = &request.params {
                    object.insert("params".to_owned(), params.clone());
                }
            }
            Self::Notification(notification) => {
                object.insert(
                    "method".to_owned(),
                    Value::from(notification.method.as_str()),
                );
                if let Some(params) = &notification.params {
                    object.insert("params".to_owned(), params.clone());
                }
            }
            Self::Response(response) => {
                object.insert("id".to_owned(), id_value(response.id.as_ref()));
                match &response.outcome {
                    Ok(result) => {
                        object.insert("result".to_owned(), result.clone());
                    }
                    Err(error) => {
                        // Serializing these plain fields can't fail.
                        let error = serde_json::to_value(error).unwrap_or(Value::Null);
                        object.insert("error".to_owned(), error);
                    }
                }
            }
        }
        Value::Object(object)
    }

    /// The message as compact JSON bytes, ready to be framed.
    pub fn to_vec(&self) -> Vec<u8> {
        // A `Value` always serializes.
        serde_json::to_vec(&self.to_value()).unwrap_or_default()
    }
}

impl From<Request> for Message {
    fn from(request: Request) -> Self {
        Self::Request(request)
    }
}

impl From<Notification> for Message {
    fn from(notification: Notification) -> Self {
        Self::Notification(notification)
    }
}

impl From<Response> for Message {
    fn from(response: Response) -> Self {
        Self::Response(response)
    }
}

fn id_value(id: Option<&Id>) -> Value {
    match id {
        None => Value::Null,
        Some(Id::Number(id)) => Value::from(*id),
        Some(Id::String(id)) => Value::from(id.as_str()),
    }
}

/// `Some(None)` is an explicit `"id": null`.
fn read_id(value: Value) -> Result<Option<Id>, DecodeError> {
    match value {
        Value::Null => Ok(None),
        Value::String(id) => Ok(Some(Id::String(id))),
        Value::Number(number) => number
            .as_i64()
            .map(|id| Some(Id::Number(id)))
            .ok_or_else(|| DecodeError::invalid(None, "id", "a numeric id must be an integer")),
        _ => Err(DecodeError::invalid(
            None,
            "id",
            "an id must be an integer or a string",
        )),
    }
}

fn read_call(
    id: Option<Option<Id>>,
    method: Value,
    params: Option<Value>,
) -> Result<Message, DecodeError> {
    let request_id = id.clone().flatten();
    let Value::String(method) = method else {
        return Err(DecodeError::invalid(
            request_id,
            "method",
            "`method` must be a string",
        ));
    };
    if let Some(params) = &params
        && !(params.is_object() || params.is_array())
    {
        return Err(DecodeError::invalid(
            request_id,
            "params",
            "`params` must be an object or an array",
        ));
    }
    match id {
        None => Ok(Message::Notification(Notification { method, params })),
        Some(Some(id)) => Ok(Message::Request(Request { id, method, params })),
        Some(None) => Err(DecodeError::invalid(
            None,
            "id",
            "a request id can't be null",
        )),
    }
}

fn read_response(
    id: Option<Option<Id>>,
    mut object: Map<String, Value>,
) -> Result<Message, DecodeError> {
    let result = object.remove("result");
    let error = object.remove("error");
    let Some(id) = id else {
        return Err(DecodeError::invalid(
            None,
            "shape",
            "a message needs `method`, or `id` with `result` or `error`",
        ));
    };
    let outcome = match (result, error) {
        (Some(result), None) => Ok(result),
        (None, Some(error)) => Err(serde_json::from_value::<RpcError>(error)
            .map_err(|err| DecodeError::invalid(id.clone(), "error", err.to_string()))?),
        (Some(_), Some(_)) => {
            return Err(DecodeError::invalid(
                id,
                "shape",
                "a response can't have both `result` and `error`",
            ));
        }
        (None, None) => {
            return Err(DecodeError::invalid(
                id,
                "shape",
                "a response needs `result` or `error`",
            ));
        }
    };
    if id.is_none() && outcome.is_ok() {
        return Err(DecodeError::invalid(
            None,
            "id",
            "a successful response needs an id",
        ));
    }
    Ok(Message::Response(Response { id, outcome }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn decode(value: Value, transport: Transport) -> Result<Message, DecodeError> {
        Message::from_value(value, transport)
    }

    fn round_trip(message: Message) {
        for transport in [Transport::Stdio, Transport::View] {
            let back = Message::decode(&message.to_vec(), transport).expect("decodes");
            assert_eq!(back, message);
        }
    }

    #[test]
    fn fr40_requests_notifications_and_responses_round_trip() {
        round_trip(
            Request::new(
                1,
                "fs.read",
                Some(json!({ "uri": "croft://local/p/a.txt" })),
            )
            .into(),
        );
        round_trip(Request::new("a-1", "projects.list", None).into());
        round_trip(Request::new(-7, "commands.execute", Some(json!(["id", 1]))).into());
        round_trip(Notification::new("initialized", Some(json!({}))).into());
        round_trip(Notification::new("exit", None).into());
        round_trip(Request::new(2, "x", None).ok(json!({ "ok": true })).into());
        round_trip(Request::new(3, "x", None).ok(Value::Null).into());
        round_trip(
            Request::new(4, "x", None)
                .err(RpcError::new(ErrorCode::NotFound))
                .into(),
        );
        round_trip(
            Response {
                id: None,
                outcome: Err(RpcError::new(ErrorCode::ParseError)),
            }
            .into(),
        );
    }

    #[test]
    fn fr40_written_messages_always_carry_jsonrpc_2_0() {
        let value = Message::from(Notification::new("exit", None)).to_value();
        assert_eq!(value, json!({ "jsonrpc": "2.0", "method": "exit" }));
        let value = Message::from(Request::new(5, "x", None).ok(Value::Null)).to_value();
        assert_eq!(value, json!({ "jsonrpc": "2.0", "id": 5, "result": null }));
    }

    #[test]
    fn fr40_views_may_leave_out_jsonrpc_but_stdio_may_not() {
        let view = json!({ "id": 1, "method": "projects.active", "params": {} });
        assert!(matches!(
            decode(view.clone(), Transport::View),
            Ok(Message::Request(_))
        ));
        let error = decode(view, Transport::Stdio).expect_err("stdio needs jsonrpc");
        assert_eq!(error.error.code, ErrorCode::InvalidRequest);
        assert_eq!(error.id, Some(Id::Number(1)));

        let wrong = json!({ "jsonrpc": "1.0", "method": "exit" });
        for transport in [Transport::Stdio, Transport::View] {
            let error = decode(wrong.clone(), transport).expect_err("only 2.0");
            assert_eq!(error.error.code, ErrorCode::InvalidRequest);
        }
    }

    #[test]
    fn fr40_unknown_members_are_ignored() {
        let value =
            json!({ "jsonrpc": "2.0", "id": 1, "method": "x", "extra": [1, 2], "meta": {} });
        assert_eq!(
            decode(value, Transport::Stdio).expect("decodes"),
            Message::Request(Request::new(1, "x", None))
        );
        let value = json!({ "jsonrpc": "2.0", "id": 1, "result": 3, "later": true });
        assert!(matches!(
            decode(value, Transport::Stdio),
            Ok(Message::Response(_))
        ));
    }

    #[test]
    fn fr40_bad_json_is_a_parse_error_without_an_id() {
        let error = Message::decode(b"{\"jsonrpc\": \"2.0\", \"id\": 1", Transport::Stdio)
            .expect_err("truncated");
        assert_eq!(error.error.code, ErrorCode::ParseError);
        assert_eq!(error.id, None);
        let response = Message::from(error.into_response()).to_value();
        assert_eq!(response["id"], Value::Null);
        assert_eq!(response["error"]["code"], json!(-32700));
        assert_eq!(
            response["error"]["data"]["code"],
            json!("croft-protocol-decode-parse")
        );
    }

    #[test]
    fn fr40_invalid_messages_are_invalid_requests() {
        let cases = [
            json!([{ "jsonrpc": "2.0", "method": "x" }]),
            json!("x"),
            json!({ "jsonrpc": "2.0" }),
            json!({ "jsonrpc": "2.0", "id": 1 }),
            json!({ "jsonrpc": "2.0", "id": 1, "method": 3 }),
            json!({ "jsonrpc": "2.0", "id": 1, "method": "x", "params": 3 }),
            json!({ "jsonrpc": "2.0", "id": 1.5, "method": "x" }),
            json!({ "jsonrpc": "2.0", "id": true, "method": "x" }),
            json!({ "jsonrpc": "2.0", "id": null, "method": "x" }),
            json!({ "jsonrpc": "2.0", "id": 1, "result": 1, "error": { "code": 1, "message": "" } }),
            json!({ "jsonrpc": "2.0", "id": null, "result": 1 }),
            json!({ "jsonrpc": "2.0", "id": 1, "error": { "message": "no code" } }),
        ];
        for case in cases {
            let error = decode(case.clone(), Transport::Stdio).expect_err(&case.to_string());
            assert_eq!(error.error.code, ErrorCode::InvalidRequest, "{case}");
        }
    }

    #[test]
    fn fr40_an_invalid_request_is_answered_with_its_id() {
        let error = decode(
            json!({ "jsonrpc": "2.0", "id": "r7", "method": "x", "params": 1 }),
            Transport::Stdio,
        )
        .expect_err("params must be structured");
        assert_eq!(error.into_response().id, Some(Id::from("r7")));
    }

    #[test]
    fn fr40_params_that_dont_match_are_invalid_params() {
        #[derive(Debug, Deserialize)]
        struct Read {
            #[allow(dead_code)]
            uri: String,
        }
        let request = Request::new(1, "fs.read", Some(json!({ "path": "x" })));
        let error = request.params_as::<Read>().expect_err("uri missing");
        assert_eq!(error.code, ErrorCode::InvalidParams);
        let request = Request::new(1, "fs.read", Some(json!({ "uri": "x" })));
        assert!(request.params_as::<Read>().is_ok());
    }

    #[test]
    fn fr40_an_error_response_keeps_unknown_codes() {
        let value = json!({ "jsonrpc": "2.0", "id": 1, "error": { "code": -32042, "message": "Bloom: no thumbnail" } });
        let Message::Response(response) = decode(value, Transport::Stdio).expect("decodes") else {
            panic!("expected a response");
        };
        let error = response.outcome.expect_err("an error");
        assert_eq!(error.code, ErrorCode::Sprout(-32042));
    }
}
