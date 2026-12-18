// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The `streams` namespace (L2-4c, ADR-70): bytes from a sidecar, or from a file, to a view,
//! pulled over RPC on every OS.
//!
//! A sidecar opens a stream and writes base64 chunks; a view reads them with `streams.read`,
//! which waits for data. The host keeps at most [`BUFFER`] bytes per stream, and a write waits
//! while it is full, so a fast sidecar slows down instead of filling memory. A stream opened on
//! a file is filled by reading the file as the view asks, from the offset it was opened at.

use std::collections::VecDeque;
use std::fs::File;
use std::io::Read;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::{Api, CallError, Endpoint, Origin, b64, denied, fail, invalid, text};

/// What a stream holds at most.
pub const BUFFER: usize = 1024 * 1024;
/// What one read returns when it doesn't say.
const DEFAULT_READ: usize = 64 * 1024;
/// How long a read waits for data before it answers empty.
const READ_WAIT: Duration = Duration::from_secs(2);
/// How long a write waits for a view to read before it gives up.
const WRITE_WAIT: Duration = Duration::from_secs(30);
/// Streams one sprout may hold open.
const PER_SPROUT: usize = 64;

pub(crate) enum Source {
    /// Written by the sprout's helper.
    Pushed { buffer: VecDeque<u8>, closed: bool },
    /// Read from a file as the view asks.
    File(File),
}

pub(crate) struct Stream {
    field: String,
    sprout: String,
    source: Source,
}

impl Stream {
    pub(crate) fn is(&self, field: &str, sprout: &str) -> bool {
        self.field == field && self.sprout == sprout
    }
}

fn not_a_stream() -> CallError {
    invalid(
        "croft-streams-call-notAStream",
        "`streamId` is not a stream.",
    )
}

impl Api {
    pub(super) fn streams(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        method: &str,
        params: &Value,
    ) -> Result<Value, CallError> {
        match method {
            "streams.open" => self.stream_open(origin, permissions, params),
            "streams.write" => self.stream_write(origin, params),
            "streams.close" => self.stream_close(origin, params),
            "streams.read" => self.stream_read(origin, params),
            _ => Err(super::not_served(method)),
        }
    }

    fn stream_open(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        params: &Value,
    ) -> Result<Value, CallError> {
        text(params, "kind")?;
        let source = if params.get("uri").is_some() {
            Source::File(self.open_file(origin, permissions, params)?)
        } else {
            Source::Pushed {
                buffer: VecDeque::new(),
                closed: false,
            }
        };
        let mut state = self.lock();
        let open = state
            .streams
            .values()
            .filter(|s| s.field == origin.field && s.sprout == origin.sprout)
            .count();
        if open >= PER_SPROUT {
            return Err(fail(
                -32003,
                "croft-streams-open-tooMany",
                "This sprout has too many streams open; close some.",
            ));
        }
        state.next_stream += 1;
        let id = format!("st{}", state.next_stream);
        state.streams.insert(
            id.clone(),
            Stream {
                field: origin.field.to_owned(),
                sprout: origin.sprout.to_owned(),
                source,
            },
        );
        Ok(json!({ "streamId": id }))
    }

    fn stream_write(&self, origin: &Origin<'_>, params: &Value) -> Result<Value, CallError> {
        if origin.endpoint != Endpoint::Sidecar {
            return Err(denied(
                "croft-streams-write-sidecarOnly",
                "Only a sprout's helper writes to a stream; a view reads.",
            ));
        }
        let id = text(params, "streamId")?;
        let chunk = b64::decode(text(params, "data")?)
            .ok_or_else(|| invalid("croft-streams-call-invalid", "`data` must be base64."))?;
        let deadline = Instant::now() + WRITE_WAIT;
        let mut state = self.lock();
        loop {
            let stream = state
                .streams
                .get_mut(id)
                .filter(|s| s.field == origin.field && s.sprout == origin.sprout)
                .ok_or_else(not_a_stream)?;
            let Source::Pushed { buffer, closed } = &mut stream.source else {
                return Err(invalid(
                    "croft-streams-write-fileStream",
                    "A stream opened on a file can't be written to.",
                ));
            };
            if *closed {
                return Err(invalid(
                    "croft-streams-write-closed",
                    "`streamId` is not an open stream.",
                ));
            }
            // A chunk larger than the buffer still goes in once the buffer is empty.
            if buffer.is_empty() || buffer.len() + chunk.len() <= BUFFER {
                buffer.extend(chunk);
                self.streams_changed.notify_all();
                return Ok(Value::Null);
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(fail(
                    -32004,
                    "croft-streams-write-timeout",
                    "Nothing is reading this stream.",
                ));
            }
            state = self
                .streams_changed
                .wait_timeout(state, left)
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .0;
        }
    }

    fn stream_close(&self, origin: &Origin<'_>, params: &Value) -> Result<Value, CallError> {
        let id = text(params, "streamId")?;
        let mut state = self.lock();
        let stream = state
            .streams
            .get_mut(id)
            .filter(|s| s.field == origin.field && s.sprout == origin.sprout)
            .ok_or_else(not_a_stream)?;
        match &mut stream.source {
            // The reader drains what is left, then the stream goes.
            Source::Pushed { closed, .. } => {
                if *closed {
                    return Err(invalid(
                        "croft-streams-write-closed",
                        "`streamId` is not an open stream.",
                    ));
                }
                *closed = true;
            }
            Source::File(_) => {
                state.streams.remove(id);
            }
        }
        self.streams_changed.notify_all();
        Ok(Value::Null)
    }

    fn stream_read(&self, origin: &Origin<'_>, params: &Value) -> Result<Value, CallError> {
        let id = text(params, "streamId")?;
        let max = match params.get("maxBytes") {
            None | Some(Value::Null) => DEFAULT_READ,
            Some(value) => value
                .as_u64()
                .filter(|n| *n >= 1)
                .and_then(|n| usize::try_from(n).ok())
                .ok_or_else(|| {
                    invalid(
                        "croft-streams-call-invalid",
                        "`maxBytes` must be 1 or more.",
                    )
                })?
                .min(BUFFER),
        };
        let deadline = Instant::now() + READ_WAIT;
        let mut state = self.lock();
        loop {
            let stream = state
                .streams
                .get_mut(id)
                .filter(|s| s.field == origin.field && s.sprout == origin.sprout)
                .ok_or_else(not_a_stream)?;
            match &mut stream.source {
                Source::File(file) => {
                    let mut bytes = vec![0u8; max];
                    let n = file.read(&mut bytes).map_err(|_| {
                        fail(-32603, "croft-streams-read-io", "The file can't be read.")
                    })?;
                    bytes.truncate(n);
                    let done = n == 0;
                    if done {
                        state.streams.remove(id);
                    }
                    return Ok(json!({ "data": b64::encode(&bytes), "done": done }));
                }
                Source::Pushed { buffer, closed } => {
                    if !buffer.is_empty() || *closed {
                        let n = buffer.len().min(max);
                        let bytes: Vec<u8> = buffer.drain(..n).collect();
                        let done = *closed && buffer.is_empty();
                        if done {
                            state.streams.remove(id);
                        }
                        // A write may be waiting for room.
                        self.streams_changed.notify_all();
                        return Ok(json!({ "data": b64::encode(&bytes), "done": done }));
                    }
                }
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(json!({ "data": "", "done": false }));
            }
            state = self
                .streams_changed
                .wait_timeout(state, left)
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .0;
        }
    }
}
