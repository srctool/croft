// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! A host and a sidecar talking over an in-memory pipe with the `tokio` codec: the
//! handshake, a call, a cancellation, progress, a bad message answered, and shutdown.

use croft_protocol::codec::MessageCodec;
use croft_protocol::framing::FrameError;
use croft_protocol::handshake::{
    self, CancelParams, IdRef, InitializeParams, InitializeResult, ProgressParams, SproutInfo,
    methods,
};
use croft_protocol::{ErrorCode, Id, Message, Request, RpcError};
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use tokio::io::{AsyncWriteExt, duplex};
use tokio_util::codec::{FramedRead, FramedWrite};

/// A tiny sidecar: answers `initialize`, `notes.count`, a slow call it reports progress
/// on until cancelled, and `shutdown`; stops on `exit`.
async fn sidecar(io: tokio::io::DuplexStream) {
    let (read, write) = tokio::io::split(io);
    let mut input = FramedRead::new(read, MessageCodec::default());
    let mut output = FramedWrite::new(write, MessageCodec::default());
    let mut slow: Option<Request> = None;
    while let Some(item) = input.next().await {
        let message = match item.expect("framing stays valid") {
            Ok(message) => message,
            Err(bad) => {
                output
                    .send(Message::from(bad.into_response()))
                    .await
                    .expect("send");
                continue;
            }
        };
        match message {
            Message::Request(request) => match request.method.as_str() {
                methods::INITIALIZE => {
                    let params: InitializeParams = request.params_as().expect("params");
                    assert_eq!(params.sprout.id, "srctool.sample-notes");
                    let result = json!({ "capabilities": { "notes": true } });
                    output
                        .send(Message::from(request.ok(result)))
                        .await
                        .expect("send");
                }
                "notes.count" => {
                    output
                        .send(Message::from(request.ok(json!(3))))
                        .await
                        .expect("send");
                }
                "notes.slow" => {
                    let progress = ProgressParams {
                        token: request.id.clone(),
                        value: json!(50),
                    };
                    output
                        .send(Message::from(progress.into_notification()))
                        .await
                        .expect("send");
                    slow = Some(request);
                }
                methods::SHUTDOWN => {
                    output
                        .send(Message::from(request.ok(json!(null))))
                        .await
                        .expect("send");
                }
                _ => {
                    let error = RpcError::new(ErrorCode::MethodNotFound);
                    output
                        .send(Message::from(request.err(error)))
                        .await
                        .expect("send");
                }
            },
            Message::Notification(notification) => match notification.method.as_str() {
                methods::CANCEL_REQUEST => {
                    let cancel: CancelParams = notification.params_as().expect("params");
                    if let Some(request) = slow.take().filter(|request| request.id == cancel.id) {
                        let error = RpcError::new(ErrorCode::Cancelled);
                        output
                            .send(Message::from(request.err(error)))
                            .await
                            .expect("send");
                    }
                }
                methods::EXIT => return,
                _ => {}
            },
            Message::Response(_) => {}
        }
    }
}

async fn next(
    input: &mut FramedRead<tokio::io::ReadHalf<tokio::io::DuplexStream>, MessageCodec>,
) -> Message {
    input
        .next()
        .await
        .expect("open")
        .expect("framing")
        .expect("message")
}

#[tokio::test(flavor = "current_thread")]
async fn fr26_fr40_a_sidecar_session_over_stdio_framing() {
    let (host_io, sidecar_io) = duplex(64);
    let task = tokio::spawn(sidecar(sidecar_io));
    let (read, write) = tokio::io::split(host_io);
    let mut input = FramedRead::new(read, MessageCodec::default());
    let mut output = FramedWrite::new(write, MessageCodec::default());

    // Handshake.
    let params = InitializeParams {
        api_version: croft_protocol::api_version(),
        sprout: SproutInfo {
            id: "srctool.sample-notes".into(),
            version: "0.1.0".into(),
        },
        field: IdRef {
            id: "software".into(),
        },
        device: IdRef { id: "local".into() },
        locale: "en".into(),
        theme: json!({}),
    };
    output
        .send(Message::from(params.into_request(1)))
        .await
        .expect("send");
    let Message::Response(response) = next(&mut input).await else {
        panic!("response")
    };
    assert_eq!(response.id, Some(Id::Number(1)));
    let result: InitializeResult =
        serde_json::from_value(response.outcome.expect("ok")).expect("shape");
    assert_eq!(result.capabilities["notes"], json!(true));
    output
        .send(Message::from(handshake::initialized()))
        .await
        .expect("send");

    // A call, and an unknown method.
    output
        .send(Message::from(Request::new(2, "notes.count", None)))
        .await
        .expect("send");
    let Message::Response(response) = next(&mut input).await else {
        panic!("response")
    };
    assert_eq!(response.outcome, Ok(json!(3)));
    output
        .send(Message::from(Request::new(3, "notes.nope", None)))
        .await
        .expect("send");
    let Message::Response(response) = next(&mut input).await else {
        panic!("response")
    };
    assert_eq!(
        response.outcome.expect_err("unknown").code,
        ErrorCode::MethodNotFound
    );

    // Progress, then cancellation.
    output
        .send(Message::from(Request::new("slow-1", "notes.slow", None)))
        .await
        .expect("send");
    let Message::Notification(progress) = next(&mut input).await else {
        panic!("progress")
    };
    assert_eq!(progress.method, methods::PROGRESS);
    output
        .send(Message::from(
            CancelParams {
                id: Id::from("slow-1"),
            }
            .into_notification(),
        ))
        .await
        .expect("send");
    let Message::Response(response) = next(&mut input).await else {
        panic!("response")
    };
    assert_eq!(response.id, Some(Id::from("slow-1")));
    assert_eq!(
        response.outcome.expect_err("cancelled").code,
        ErrorCode::Cancelled
    );

    // A frame whose body isn't JSON is answered with -32700 and the session goes on.
    let mut raw = output.into_inner();
    raw.write_all(b"Content-Length: 5\r\n\r\nnope!")
        .await
        .expect("write");
    let mut output = FramedWrite::new(raw, MessageCodec::default());
    let Message::Response(response) = next(&mut input).await else {
        panic!("response")
    };
    assert_eq!(response.id, None);
    assert_eq!(
        response.outcome.expect_err("parse").code,
        ErrorCode::ParseError
    );

    // Shutdown and exit.
    output
        .send(Message::from(handshake::shutdown(4)))
        .await
        .expect("send");
    let Message::Response(response) = next(&mut input).await else {
        panic!("response")
    };
    assert_eq!(response.outcome, Ok(json!(null)));
    output
        .send(Message::from(handshake::exit()))
        .await
        .expect("send");
    task.await.expect("sidecar stops on exit");
}

#[tokio::test(flavor = "current_thread")]
async fn fr26_an_oversized_frame_ends_the_stream() {
    let (mut writer, reader) = duplex(256);
    let mut input = FramedRead::new(reader, MessageCodec::new(8));
    writer
        .write_all(b"Content-Length: 9\r\n\r\n123456789")
        .await
        .expect("write");
    let error = input.next().await.expect("an item").expect_err("too large");
    assert!(matches!(
        error,
        FrameError::FrameTooLarge { len: 9, max: 8 }
    ));
}

#[tokio::test(flavor = "current_thread")]
async fn fr26_the_codec_refuses_to_send_an_oversized_message() {
    let (writer, _reader) = duplex(256);
    let mut output = FramedWrite::new(writer, MessageCodec::new(8));
    let error = output
        .send(Message::from(Request::new(1, "a.long.method.name", None)))
        .await
        .expect_err("too large");
    assert!(matches!(error, FrameError::FrameTooLarge { .. }));
}
