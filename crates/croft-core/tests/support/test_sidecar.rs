// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The sidecar the tests start (FR-26, FR-12). It speaks the real protocol on stdio, one message
//! at a time, and does what a method's name says so a test can see what the host did:
//!
//! | method | does |
//! |---|---|
//! | `echo` | returns its params |
//! | `env` | the names of the environment variables it was started with |
//! | `pid` | its process id |
//! | `init` | the `initialize` params it got |
//! | `crash` | exits with code 1 and no answer |
//! | `hang` | never answers; `cancelled` lists what the host cancelled |
//! | `host` | calls the host's `{ method, params }` and returns what it answered |
//! | `publish` | calls `events.publish` with `{ topic, payload }` |
//! | `progress` | sends `$/progress` with `{ token, value }` before it answers |
//! | `log` | writes its `text` param to stderr |
//! | `fail` | answers with its own error code `-32010` |
//!
//! `--exit-at-start` and `--exit-unless <file>` make it die before it speaks.

#![allow(clippy::unwrap_used, clippy::print_stderr)]

use std::collections::HashMap;
use std::io::{Read, Write};

use bytes::BytesMut;
use croft_protocol::framing::{DEFAULT_MAX_FRAME_LEN, FrameDecoder, FrameEncoder};
use croft_protocol::handshake::{CancelParams, InitializeParams, InitializeResult, methods};
use croft_protocol::{ErrorCode, Id, Message, Notification, Request, RpcError};
use serde_json::{Value, json};

struct Sidecar {
    out: std::io::Stdout,
    encoder: FrameEncoder,
    init: Option<Value>,
    cancelled: Vec<Value>,
    /// Requests to the host that are waiting, by our id: the request to answer with the result.
    waiting: HashMap<Id, Request>,
    next: i64,
}

impl Sidecar {
    fn send(&mut self, message: &Message) {
        let framed = self.encoder.frame(&message.to_vec()).unwrap();
        let mut out = self.out.lock();
        out.write_all(&framed).unwrap();
        out.flush().unwrap();
    }

    fn ask_host(&mut self, from: Request, method: &str, params: Value) {
        self.next += 1;
        let id = Id::Number(self.next);
        self.waiting.insert(id.clone(), from);
        self.send(&Message::Request(Request::new(id, method, Some(params))));
    }

    fn handle(&mut self, message: Message) -> bool {
        match message {
            Message::Request(request) => self.request(request),
            Message::Notification(notification) => {
                match notification.method.as_str() {
                    methods::CANCEL_REQUEST => {
                        let params: CancelParams = notification.params_as().unwrap();
                        self.cancelled
                            .push(serde_json::to_value(params.id).unwrap());
                    }
                    methods::EXIT => return false,
                    _ => {}
                }
                true
            }
            Message::Response(response) => {
                if let Some(request) = response.id.and_then(|id| self.waiting.remove(&id)) {
                    let answer = match response.outcome {
                        Ok(value) => request.ok(value),
                        Err(error) => request.err(error),
                    };
                    self.send(&Message::Response(answer));
                }
                true
            }
        }
    }

    fn request(&mut self, request: Request) -> bool {
        let params = request.params.clone().unwrap_or(Value::Null);
        let answer = match request.method.as_str() {
            methods::INITIALIZE => {
                let init: InitializeParams = request.params_as().unwrap();
                self.init = Some(serde_json::to_value(init).unwrap());
                Ok(serde_json::to_value(InitializeResult::default()).unwrap())
            }
            methods::SHUTDOWN => Ok(Value::Null),
            "echo" => Ok(params),
            "env" => {
                let mut names: Vec<String> = std::env::vars_os()
                    .map(|(name, _)| name.to_string_lossy().into_owned())
                    .collect();
                names.sort();
                Ok(json!(names))
            }
            "pid" => Ok(json!(std::process::id())),
            "init" => Ok(self.init.clone().unwrap_or(Value::Null)),
            "crash" => std::process::exit(1),
            "hang" => return true,
            "cancelled" => Ok(json!(self.cancelled)),
            "host" => {
                let method = params["method"].as_str().unwrap_or_default().to_owned();
                self.ask_host(request, &method, params["params"].clone());
                return true;
            }
            "publish" => {
                self.ask_host(request, "events.publish", params);
                return true;
            }
            "progress" => {
                self.send(&Message::Notification(Notification::new(
                    methods::PROGRESS,
                    Some(params),
                )));
                Ok(Value::Null)
            }
            "log" => {
                eprintln!("{}", params["text"].as_str().unwrap_or_default());
                Ok(Value::Null)
            }
            "fail" => Err(RpcError::with_message(
                ErrorCode::Sprout(-32010),
                "it failed",
            )),
            _ => Err(RpcError::new(ErrorCode::MethodNotFound)),
        };
        let response = match answer {
            Ok(value) => request.ok(value),
            Err(error) => request.err(error),
        };
        self.send(&Message::Response(response));
        true
    }
}

fn main() {
    // `--exit-at-start`: dies at once, as a sidecar with a broken install does.
    // `--exit-unless <file>`: the same until the file exists, so a test can fix it and Restart.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--exit-at-start") {
        std::process::exit(3);
    }
    if let Some(at) = args.iter().position(|arg| arg == "--exit-unless")
        && !args
            .get(at + 1)
            .is_some_and(|file| std::path::Path::new(file).exists())
    {
        std::process::exit(3);
    }
    let mut sidecar = Sidecar {
        out: std::io::stdout(),
        encoder: FrameEncoder::new(DEFAULT_MAX_FRAME_LEN),
        init: None,
        cancelled: Vec::new(),
        waiting: HashMap::new(),
        next: 0,
    };
    let mut decoder = FrameDecoder::new(DEFAULT_MAX_FRAME_LEN);
    let mut buffer = BytesMut::new();
    let mut stdin = std::io::stdin().lock();
    let mut chunk = [0_u8; 4096];
    loop {
        while let Some(body) = decoder.decode(&mut buffer).unwrap() {
            let Ok(message) = Message::decode(&body, croft_protocol::Transport::Stdio) else {
                continue;
            };
            if !sidecar.handle(message) {
                return;
            }
        }
        let read = stdin.read(&mut chunk).unwrap();
        if read == 0 {
            return;
        }
        buffer.extend_from_slice(&chunk[..read]);
    }
}
