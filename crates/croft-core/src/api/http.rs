// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The `http` namespace (L2-4d): requests the host makes for a sprout, so a view's CSP can stay
//! `connect-src 'none'` (ADR-18). The broker decides per host: a named host or `*` in the
//! manifest, or `user-approved`, which asks the user the first time (loopback needs no ask).
//!
//! A redirect is followed only when asked, and only to the same host and scheme, because the
//! approval was for one host. No system proxy is used, so the approved host is the one reached.
//! No URL appears in an error: a query string can carry a token. Cancel a request with
//! `http.cancel` and the call's id.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use tokio::sync::oneshot;

use super::{Api, CallError, Origin, fail, invalid, text};
use crate::broker::Request;

const BODY_LIMIT: usize = 32 * 1024 * 1024;
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
const LONGEST_TIMEOUT: Duration = Duration::from_secs(10 * 60);
const REDIRECTS: usize = 10;
/// The code of a request that was cancelled.
const CANCELLED: i32 = -32800;

enum Outcome {
    Done(Value),
    Failed(CallError),
}

fn bytes_of(value: &Value, key: &str) -> Result<Option<Vec<u8>>, CallError> {
    let Some(body) = value.get(key).filter(|b| !b.is_null()) else {
        return Ok(None);
    };
    let data = body
        .get("data")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("croft-http-call-invalid", "`body.data` is missing."))?;
    match body.get("encoding").and_then(Value::as_str) {
        Some("utf8") => Ok(Some(data.as_bytes().to_vec())),
        Some("base64") => STANDARD
            .decode(data)
            .map(Some)
            .map_err(|_| invalid("croft-http-call-invalid", "`body.data` isn't base64.")),
        _ => Err(invalid(
            "croft-http-call-invalid",
            "`body.encoding` is utf8 or base64.",
        )),
    }
}

async fn run(
    method: reqwest::Method,
    url: reqwest::Url,
    headers: Vec<(String, String)>,
    body: Option<Vec<u8>>,
    timeout: Duration,
    follow: bool,
) -> Result<Value, CallError> {
    let started = Instant::now();
    let home = (
        url.scheme().to_owned(),
        url.host_str().unwrap_or_default().to_owned(),
    );
    let redirect = if follow {
        reqwest::redirect::Policy::custom(move |attempt| {
            let same = attempt.url().scheme() == home.0
                && attempt.url().host_str() == Some(home.1.as_str());
            if attempt.previous().len() >= REDIRECTS || !same {
                attempt.stop()
            } else {
                attempt.follow()
            }
        })
    } else {
        reqwest::redirect::Policy::none()
    };
    let failed = |_| fail(-32004, "croft-http-request-failed", "The request failed.");
    let client = reqwest::Client::builder()
        .redirect(redirect)
        .timeout(timeout)
        .no_proxy()
        .user_agent("Croft")
        .build()
        .map_err(failed)?;
    let mut request = client.request(method, url);
    for (name, value) in headers {
        request = request.header(name, value);
    }
    if let Some(body) = body {
        request = request.body(body);
    }
    let map = |error: reqwest::Error| {
        if error.is_timeout() {
            fail(
                -32004,
                "croft-http-request-timeout",
                "The request timed out.",
            )
        } else {
            fail(-32004, "croft-http-request-failed", "The request failed.")
        }
    };
    let mut response = request.send().await.map_err(map)?;
    let status = response.status();
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in response.headers() {
        let value = String::from_utf8_lossy(value.as_bytes()).into_owned();
        headers
            .entry(name.as_str().to_owned())
            .and_modify(|joined| {
                joined.push_str(", ");
                joined.push_str(&value);
            })
            .or_insert(value);
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(map)? {
        if body.len() + chunk.len() > BODY_LIMIT {
            return Err(fail(
                -32004,
                "croft-http-request-tooLarge",
                "The response is too large.",
            ));
        }
        body.extend_from_slice(&chunk);
    }
    let body = match String::from_utf8(body) {
        Ok(text) => json!({ "data": text, "encoding": "utf8" }),
        Err(error) => json!({ "data": STANDARD.encode(error.into_bytes()), "encoding": "base64" }),
    };
    Ok(json!({
        "status": status.as_u16(),
        "statusText": status.canonical_reason().unwrap_or_default(),
        "headers": headers,
        "body": body,
        "elapsedMs": u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
    }))
}

impl Api {
    pub(super) fn http(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        method: &str,
        params: &Value,
        request_id: Option<&str>,
    ) -> Result<Value, CallError> {
        match method {
            "http.request" => self.http_request(origin, permissions, params, request_id),
            "http.cancel" => {
                let id = params
                    .get("id")
                    .map(|id| id.as_str().map_or_else(|| id.to_string(), str::to_owned))
                    .ok_or_else(|| invalid("croft-http-call-invalid", "`id` is missing."))?;
                let key = (origin.field.to_owned(), origin.sprout.to_owned(), id);
                // One that already finished is not an error.
                if let Some(cancel) = self.live().requests.remove(&key) {
                    let _ = cancel.send(());
                }
                Ok(Value::Null)
            }
            _ => Err(super::not_served(method)),
        }
    }

    fn http_request(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        params: &Value,
        request_id: Option<&str>,
    ) -> Result<Value, CallError> {
        let verb = text(params, "method")?
            .to_ascii_uppercase()
            .parse::<reqwest::Method>()
            .map_err(|_| invalid("croft-http-call-invalid", "`method` isn't an HTTP method."))?;
        let url: reqwest::Url = text(params, "url")?
            .parse()
            .map_err(|_| invalid("croft-http-call-invalid", "`url` isn't a URL."))?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err(invalid(
                "croft-http-call-invalid",
                "`url` is http or https.",
            ));
        }
        let host = url
            .host_str()
            .ok_or_else(|| invalid("croft-http-call-invalid", "`url` has no host."))?
            .to_owned();
        self.allow(origin, permissions, &Request::Network(host))?;

        let headers: Vec<(String, String)> = params
            .get("headers")
            .and_then(Value::as_object)
            .map(|map| {
                map.iter()
                    .filter_map(|(k, v)| v.as_str().map(|v| (k.clone(), v.to_owned())))
                    .collect()
            })
            .unwrap_or_default();
        let body = bytes_of(params, "body")?;
        if body.as_ref().is_some_and(|b| b.len() > BODY_LIMIT) {
            return Err(invalid("croft-http-call-invalid", "The body is too large."));
        }
        let timeout = params
            .get("timeoutMs")
            .and_then(Value::as_u64)
            .filter(|ms| *ms > 0)
            .map_or(DEFAULT_TIMEOUT, Duration::from_millis)
            .min(LONGEST_TIMEOUT);
        let follow = params.get("followRedirects").and_then(Value::as_bool) == Some(true);

        let (cancel, cancelled) = oneshot::channel();
        let key = request_id.map(|id| {
            (
                origin.field.to_owned(),
                origin.sprout.to_owned(),
                id.to_owned(),
            )
        });
        if let Some(key) = &key {
            self.live().requests.insert(key.clone(), cancel);
        }
        // Its own thread and runtime: the caller may be inside one already.
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let outcome = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Err(_) => Outcome::Failed(fail(
                    -32603,
                    "croft-http-request-failed",
                    "The request failed.",
                )),
                Ok(runtime) => runtime.block_on(async {
                    tokio::select! {
                        result = run(verb, url, headers, body, timeout, follow) => match result {
                            Ok(value) => Outcome::Done(value),
                            Err(error) => Outcome::Failed(error),
                        },
                        _ = cancelled => Outcome::Failed(fail(
                            CANCELLED,
                            "croft-http-request-cancelled",
                            "The request was cancelled.",
                        )),
                    }
                }),
            };
            let _ = send.send(outcome);
        });
        let outcome = receive.recv();
        if let Some(key) = key {
            self.live().requests.remove(&key);
        }
        match outcome {
            Ok(Outcome::Done(value)) => Ok(value),
            Ok(Outcome::Failed(error)) => Err(error),
            Err(_) => Err(fail(
                -32603,
                "croft-http-request-failed",
                "The request failed.",
            )),
        }
    }
}
