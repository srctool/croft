// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! US-7, end to end: the sample sidecar runs as a real process and answers `initialize`
//! over its stdio, as the host will start it (FR-26).

use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use croft_protocol::codec::MessageCodec;
use croft_protocol::handshake::{self, IdRef, InitializeParams, SproutInfo};
use croft_protocol::{Message, Request};
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::process::Command;
use tokio_util::codec::{FramedRead, FramedWrite};

/// `cargo test` builds the examples into `target/<profile>/examples`; where the test binary
/// sits relative to that depends on cargo's build-dir layout, so look in every ancestor.
fn sample_sidecar() -> PathBuf {
    let name = format!("sample_sidecar{}", std::env::consts::EXE_SUFFIX);
    let exe = std::env::current_exe().expect("test binary path");
    exe.ancestors()
        .map(|dir| dir.join("examples").join(&name))
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| {
            panic!(
                "build the example first (`cargo test --workspace`); looked above {}",
                exe.display()
            )
        })
}

async fn send(
    output: &mut FramedWrite<tokio::process::ChildStdin, MessageCodec>,
    message: impl Into<Message>,
) {
    output.send(message.into()).await.expect("send");
}

#[tokio::test]
async fn us7_a_sample_sidecar_answers_initialize_over_stdio_and_exits_cleanly() {
    let mut child = Command::new(sample_sidecar())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .kill_on_drop(true)
        .spawn()
        .expect("starts");
    let stdin = child.stdin.take().expect("stdin");
    let stdout = child.stdout.take().expect("stdout");
    let mut output = FramedWrite::new(stdin, MessageCodec::default());
    let mut input = FramedRead::new(stdout, MessageCodec::default());

    async fn next(input: &mut FramedRead<tokio::process::ChildStdout, MessageCodec>) -> Message {
        tokio::time::timeout(Duration::from_secs(10), input.next())
            .await
            .expect("answers in time")
            .expect("open")
            .expect("framing")
            .expect("message")
    }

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
        locale: "id-ID".into(),
        theme: json!({}),
    };
    send(&mut output, params.into_request(1)).await;
    let Message::Response(response) = next(&mut input).await else {
        panic!("response")
    };
    assert_eq!(
        response.outcome,
        Ok(json!({ "capabilities": { "notes": true } }))
    );
    send(&mut output, handshake::initialized()).await;

    send(&mut output, Request::new(2, "notes.count", None)).await;
    let Message::Response(response) = next(&mut input).await else {
        panic!("response")
    };
    assert_eq!(response.outcome, Ok(json!({ "count": 3 })));

    send(&mut output, Request::new(3, "notes.echoLocale", None)).await;
    let Message::Response(response) = next(&mut input).await else {
        panic!("response")
    };
    assert_eq!(response.outcome, Ok(json!({ "locale": "id-ID" })));

    // A note read goes through the host: the sidecar asks, we answer.
    let params = json!({ "uri": "croft://local/p/note.md" });
    send(
        &mut output,
        Request::new(4, "notes.read", Some(params.clone())),
    )
    .await;
    let Message::Request(ask) = next(&mut input).await else {
        panic!("fs.read from the sidecar")
    };
    assert_eq!(
        (ask.method.as_str(), ask.params.clone()),
        ("fs.read", Some(params))
    );
    let content: Value = json!({ "content": "# Note", "encoding": "utf8" });
    send(&mut output, ask.ok(content.clone())).await;
    let Message::Response(response) = next(&mut input).await else {
        panic!("response")
    };
    assert_eq!(response.outcome, Ok(content));

    send(&mut output, handshake::shutdown(5)).await;
    let Message::Response(response) = next(&mut input).await else {
        panic!("response")
    };
    assert_eq!(response.outcome, Ok(Value::Null));
    send(&mut output, handshake::exit()).await;
    let status = tokio::time::timeout(Duration::from_secs(10), child.wait())
        .await
        .expect("exits in time")
        .expect("status");
    assert_eq!(status.code(), Some(0));
}
