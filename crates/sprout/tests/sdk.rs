// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! US-7: a sprout author writes a sidecar against the SDK and tests it without Croft.
//! These tests play the host over an in-memory pipe.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use croft_protocol::codec::MessageCodec;
use croft_protocol::generated::{FsReadParams, FsReadResult};
use croft_protocol::handshake::{self, CancelParams, IdRef, InitializeParams, SproutInfo};
use croft_protocol::{ErrorCode, Id, Message, Notification, Request, Response, RpcError};
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use srctool_sprout::{Context, Exit, Sprout, SproutError};
use tokio::io::{AsyncWriteExt, DuplexStream, ReadHalf, WriteHalf, duplex, split};
use tokio::task::JoinHandle;
use tokio_util::codec::{FramedRead, FramedWrite};

/// The host's end of the pipe.
struct Host {
    input: FramedRead<ReadHalf<DuplexStream>, MessageCodec>,
    output: FramedWrite<WriteHalf<DuplexStream>, MessageCodec>,
    next_id: i64,
}

impl Host {
    async fn send(&mut self, message: impl Into<Message>) {
        self.output.send(message.into()).await.expect("send");
    }

    async fn recv(&mut self) -> Message {
        let next = tokio::time::timeout(Duration::from_secs(5), self.input.next())
            .await
            .expect("the sidecar answers in time");
        next.expect("open").expect("framing").expect("message")
    }

    async fn request(&mut self, method: &str, params: Option<Value>) -> Response {
        self.next_id += 1;
        self.send(Request::new(self.next_id, method, params)).await;
        loop {
            if let Message::Response(response) = self.recv().await {
                return response;
            }
        }
    }

    async fn initialize(&mut self) -> Response {
        let params = InitializeParams {
            api_version: croft_protocol::api_version(),
            sprout: SproutInfo {
                id: "srctool.sample".into(),
                version: "0.1.0".into(),
            },
            field: IdRef {
                id: "software".into(),
            },
            device: IdRef { id: "local".into() },
            locale: "id-ID".into(),
            theme: json!({}),
        };
        let response = self
            .request(
                "initialize",
                Some(serde_json::to_value(params).expect("json")),
            )
            .await;
        self.send(handshake::initialized()).await;
        response
    }
}

fn start(sprout: Sprout) -> (Host, JoinHandle<Result<Exit, SproutError>>) {
    let (host_io, sidecar_io) = duplex(64 * 1024);
    let (read, write) = split(sidecar_io);
    let task = tokio::spawn(sprout.serve(read, write));
    let (read, write) = split(host_io);
    let host = Host {
        input: FramedRead::new(read, MessageCodec::default()),
        output: FramedWrite::new(write, MessageCodec::default()),
        next_id: 0,
    };
    (host, task)
}

async fn count(_ctx: Context, _params: ()) -> Result<Value, RpcError> {
    Ok(json!(3))
}

#[tokio::test]
async fn us7_the_sdk_answers_the_handshake_with_the_sprouts_capabilities() {
    let (mut host, _task) = start(Sprout::new().capability("notes", json!(true)));
    let response = host.initialize().await;
    assert_eq!(
        response.outcome,
        Ok(json!({ "capabilities": { "notes": true } }))
    );
}

#[tokio::test]
async fn us7_handlers_see_what_the_host_said_in_initialize() {
    async fn locale(ctx: Context, _: ()) -> Result<Value, RpcError> {
        let init = ctx.initialize_params().expect("initialized");
        Ok(json!({ "locale": init.locale, "sprout": init.sprout.id }))
    }
    let (mut host, _task) = start(Sprout::new().method("notes.locale", locale));
    host.initialize().await;
    let response = host.request("notes.locale", None).await;
    assert_eq!(
        response.outcome,
        Ok(json!({ "locale": "id-ID", "sprout": "srctool.sample" }))
    );
}

#[tokio::test]
async fn fr40_a_handler_gets_typed_params_and_its_result_is_sent_back() {
    async fn add(_ctx: Context, (a, b): (i64, i64)) -> Result<i64, RpcError> {
        Ok(a + b)
    }
    let (mut host, _task) = start(Sprout::new().method("math.add", add));
    host.initialize().await;
    let response = host.request("math.add", Some(json!([2, 3]))).await;
    assert_eq!(response.outcome, Ok(json!(5)));
}

#[tokio::test]
async fn fr40_unknown_methods_params_that_dont_fit_and_handler_errors_are_answered() {
    async fn fail(_ctx: Context, _: ()) -> Result<Value, RpcError> {
        Err(RpcError::new(ErrorCode::NotFound).with_data_code("sample-core-read-notFound", None))
    }
    async fn add(_ctx: Context, (a, b): (i64, i64)) -> Result<i64, RpcError> {
        Ok(a + b)
    }
    let (mut host, _task) = start(
        Sprout::new()
            .method("notes.fail", fail)
            .method("math.add", add),
    );
    host.initialize().await;

    let error = host
        .request("notes.nope", None)
        .await
        .outcome
        .expect_err("unknown");
    assert_eq!(error.code, ErrorCode::MethodNotFound);

    let error = host
        .request("math.add", Some(json!(["a", "b"])))
        .await
        .outcome
        .expect_err("bad params");
    assert_eq!(error.code, ErrorCode::InvalidParams);

    let error = host
        .request("notes.fail", None)
        .await
        .outcome
        .expect_err("handler error");
    assert_eq!(error.code, ErrorCode::NotFound);
    assert_eq!(
        error.error_data().and_then(|d| d.code).as_deref(),
        Some("sample-core-read-notFound")
    );
}

#[tokio::test]
async fn fr40_a_handler_calls_the_hosts_api_with_generated_types() {
    async fn read(ctx: Context, params: FsReadParams) -> Result<FsReadResult, RpcError> {
        ctx.client.call("fs.read", &params).await
    }
    let (mut host, _task) = start(Sprout::new().method("notes.read", read));
    host.initialize().await;

    host.next_id += 1;
    let call_id = host.next_id;
    host.send(Request::new(
        call_id,
        "notes.read",
        Some(json!({ "uri": "croft://local/p/a.txt" })),
    ))
    .await;

    // The sidecar asks the host for the file; the host answers; the sidecar answers us.
    let Message::Request(ask) = host.recv().await else {
        panic!("a request from the sidecar")
    };
    assert_eq!(ask.method, "fs.read");
    assert_eq!(ask.params, Some(json!({ "uri": "croft://local/p/a.txt" })));
    host.send(ask.ok(json!({ "content": "hello", "encoding": "utf8", "size": 5 })))
        .await;

    let Message::Response(response) = host.recv().await else {
        panic!("a response")
    };
    assert_eq!(response.id, Some(Id::Number(call_id)));
    assert_eq!(
        response.outcome,
        Ok(json!({ "content": "hello", "encoding": "utf8", "size": 5 }))
    );
}

#[tokio::test]
async fn fr40_an_error_from_the_host_comes_back_to_the_caller() {
    async fn read(ctx: Context, params: FsReadParams) -> Result<FsReadResult, RpcError> {
        ctx.client.call("fs.read", &params).await
    }
    let (mut host, _task) = start(Sprout::new().method("notes.read", read));
    host.initialize().await;
    host.next_id += 1;
    host.send(Request::new(
        host.next_id,
        "notes.read",
        Some(json!({ "uri": "croft://local/p/x" })),
    ))
    .await;
    let Message::Request(ask) = host.recv().await else {
        panic!("request")
    };
    host.send(ask.err(RpcError::new(ErrorCode::PermissionDenied)))
        .await;
    let Message::Response(response) = host.recv().await else {
        panic!("response")
    };
    assert_eq!(
        response.outcome.expect_err("denied").code,
        ErrorCode::PermissionDenied
    );
}

/// Sets a flag when dropped, to see a cancelled handler really stops.
struct SetOnDrop(Arc<AtomicBool>);
impl Drop for SetOnDrop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

#[tokio::test]
async fn fr40_cancel_request_stops_a_running_handler_and_answers_32001() {
    let stopped = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&stopped);
    let (started_tx, mut started_rx) = tokio::sync::mpsc::unbounded_channel::<()>();
    let slow = move |_ctx: Context, _: ()| {
        let guard = SetOnDrop(Arc::clone(&flag));
        let started = started_tx.clone();
        async move {
            let _guard = guard;
            let _ = started.send(());
            std::future::pending::<()>().await;
            Ok::<Value, RpcError>(Value::Null)
        }
    };
    let (mut host, _task) = start(Sprout::new().method("notes.slow", slow));
    host.initialize().await;

    host.send(Request::new("slow-1", "notes.slow", None)).await;
    // Cancel only once the handler runs, or there is nothing to stop.
    started_rx.recv().await.expect("the handler started");
    host.send(
        CancelParams {
            id: Id::from("slow-1"),
        }
        .into_notification(),
    )
    .await;
    let Message::Response(response) = host.recv().await else {
        panic!("response")
    };
    assert_eq!(response.id, Some(Id::from("slow-1")));
    assert_eq!(
        response.outcome.expect_err("cancelled").code,
        ErrorCode::Cancelled
    );

    // The handler future was dropped, and the sidecar still serves.
    for _ in 0..50 {
        if stopped.load(Ordering::SeqCst) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(
        stopped.load(Ordering::SeqCst),
        "the cancelled handler was stopped"
    );
    let _ = host.request("notes.nope", None).await;
}

#[tokio::test]
async fn fr40_cancelling_a_finished_request_sends_no_second_answer() {
    let (mut host, _task) = start(Sprout::new().method("notes.count", count));
    host.initialize().await;
    let response = host.request("notes.count", None).await;
    assert_eq!(response.outcome, Ok(json!(3)));
    host.send(
        CancelParams {
            id: Id::Number(host.next_id),
        }
        .into_notification(),
    )
    .await;
    // The next answer is for the next request, not a stray cancellation.
    let response = host.request("notes.count", None).await;
    assert_eq!(response.id, Some(Id::Number(host.next_id)));
    assert_eq!(response.outcome, Ok(json!(3)));
}

#[tokio::test]
async fn fr40_dropping_a_call_to_the_host_sends_cancel_request() {
    let started = Arc::new(tokio::sync::Notify::new());
    let signal = Arc::clone(&started);
    let ask = move |ctx: Context, _: ()| {
        let signal = Arc::clone(&signal);
        async move {
            let params = json!({ "uri": "croft://local/p/a" });
            let call = ctx.client.call::<_, Value>("fs.read", &params);
            tokio::select! {
                _ = call => {}
                () = async { signal.notify_one(); std::future::pending::<()>().await } => {}
            }
            Ok::<Value, RpcError>(Value::Null)
        }
    };
    let (mut host, _task) = start(Sprout::new().method("notes.ask", ask));
    host.initialize().await;
    host.next_id += 1;
    let call_id = host.next_id;
    host.send(Request::new(call_id, "notes.ask", None)).await;
    let Message::Request(request) = host.recv().await else {
        panic!("fs.read request")
    };
    assert_eq!(request.method, "fs.read");
    // Cancel the notes.ask request: its handler, and the fs.read call inside, are dropped.
    host.send(
        CancelParams {
            id: Id::Number(call_id),
        }
        .into_notification(),
    )
    .await;
    let mut saw_cancel = false;
    for _ in 0..2 {
        match host.recv().await {
            Message::Notification(n) if n.method == "$/cancelRequest" => {
                let cancel: CancelParams = n.params_as().expect("params");
                assert_eq!(cancel.id, request.id);
                saw_cancel = true;
            }
            Message::Response(response) => {
                assert_eq!(
                    response.outcome.expect_err("cancelled").code,
                    ErrorCode::Cancelled
                );
            }
            other => panic!("unexpected {other:?}"),
        }
    }
    assert!(
        saw_cancel,
        "the inner call was cancelled with $/cancelRequest"
    );
}

#[tokio::test]
async fn fr40_notifications_reach_their_handler() {
    let (seen_tx, mut seen_rx) = tokio::sync::mpsc::unbounded_channel::<Value>();
    let hidden = move |_ctx: Context, params: Value| {
        let seen = seen_tx.clone();
        async move {
            let _ = seen.send(params);
        }
    };
    let (mut host, _task) = start(Sprout::new().notification("settings.changed", hidden));
    host.initialize().await;
    host.send(Notification::new(
        "settings.changed",
        Some(json!({ "key": "a", "value": 1 })),
    ))
    .await;
    let seen = tokio::time::timeout(Duration::from_secs(5), seen_rx.recv())
        .await
        .expect("in time");
    assert_eq!(seen, Some(json!({ "key": "a", "value": 1 })));
}

#[tokio::test]
async fn fr26_a_body_that_isnt_json_is_answered_and_the_session_goes_on() {
    let (host_io, sidecar_io) = duplex(64 * 1024);
    let (read, write) = split(sidecar_io);
    let _task = tokio::spawn(
        Sprout::new()
            .method("notes.count", count)
            .serve(read, write),
    );
    let (read, mut write) = split(host_io);
    let mut input = FramedRead::new(read, MessageCodec::default());
    write
        .write_all(b"Content-Length: 5\r\n\r\nnope!")
        .await
        .expect("write");
    let item = input
        .next()
        .await
        .expect("open")
        .expect("framing")
        .expect("message");
    let Message::Response(response) = item else {
        panic!("response")
    };
    assert_eq!(response.id, None);
    assert_eq!(
        response.outcome.expect_err("parse").code,
        ErrorCode::ParseError
    );
}

#[tokio::test]
async fn fr26_bad_framing_ends_the_loop_with_an_error() {
    let (host_io, sidecar_io) = duplex(1024);
    let (read, write) = split(sidecar_io);
    let task = tokio::spawn(Sprout::new().serve(read, write));
    let (_read, mut write) = split(host_io);
    write
        .write_all(b"Content-Length: nope\r\n\r\n")
        .await
        .expect("write");
    let outcome = task.await.expect("joins");
    assert!(
        matches!(outcome, Err(SproutError::Framing(_))),
        "{outcome:?}"
    );
}

#[tokio::test]
async fn fr40_shutdown_then_exit_is_a_clean_exit_with_code_0() {
    let (mut host, task) = start(Sprout::new());
    host.initialize().await;
    let response = host.request("shutdown", None).await;
    assert_eq!(response.outcome, Ok(Value::Null));
    host.send(handshake::exit()).await;
    let exit = task.await.expect("joins").expect("ok");
    assert_eq!(exit, Exit::Clean);
    assert_eq!(exit.code(), 0);
}

#[tokio::test]
async fn fr40_exit_without_shutdown_and_a_closed_pipe_exit_with_code_1() {
    let (mut host, task) = start(Sprout::new());
    host.initialize().await;
    host.send(handshake::exit()).await;
    assert_eq!(task.await.expect("joins").expect("ok").code(), 1);

    let (host, task) = start(Sprout::new());
    drop(host);
    assert_eq!(
        task.await.expect("joins").expect("ok"),
        Exit::WithoutShutdown
    );
}

#[tokio::test]
async fn fr40_calls_waiting_when_the_host_goes_away_fail_instead_of_hanging() {
    let (result_tx, mut result_rx) =
        tokio::sync::mpsc::unbounded_channel::<Result<Value, RpcError>>();
    let ask = move |ctx: Context, _: ()| {
        let result_tx = result_tx.clone();
        async move {
            let outcome = ctx
                .client
                .call::<_, Value>("fs.read", &json!({ "uri": "croft://local/p/a" }))
                .await;
            let _ = result_tx.send(outcome);
            Ok::<Value, RpcError>(Value::Null)
        }
    };
    let (mut host, task) = start(Sprout::new().method("notes.ask", ask));
    host.initialize().await;
    host.send(Request::new(99, "notes.ask", None)).await;
    let Message::Request(_) = host.recv().await else {
        panic!("fs.read request")
    };
    drop(host);
    assert_eq!(
        task.await.expect("joins").expect("ok"),
        Exit::WithoutShutdown
    );
    // The handler was stopped with the loop; it never reports, and nothing hangs.
    assert!(result_rx.try_recv().is_err());
}

/// Bloom's gap in v0.1.0: nothing let a sidecar register its commands when it started.
#[tokio::test]
async fn us7_a_sidecar_registers_its_commands_once_the_host_is_ready() {
    async fn register(ctx: Context) {
        assert_eq!(
            ctx.initialize_params().map(|init| init.locale.as_str()),
            Some("id-ID")
        );
        let _: Value = ctx
            .client
            .call(
                "commands.register",
                &json!({ "id": "sample.refresh", "title": "Refresh" }),
            )
            .await
            .expect("registered");
        ctx.client
            .notify("sample.registered", &Value::Null)
            .expect("notify");
    }
    let (mut host, _task) = start(Sprout::new().on_initialized(register));
    host.initialize().await;
    host.send(Notification::new("initialized", None)).await;

    let Message::Request(ask) = host.recv().await else {
        panic!("a request from the sidecar")
    };
    assert_eq!(ask.method, "commands.register");
    assert_eq!(
        ask.params,
        Some(json!({ "id": "sample.refresh", "title": "Refresh" }))
    );
    host.send(ask.ok(Value::Null)).await;
    let Message::Notification(done) = host.recv().await else {
        panic!("the hook saw the answer")
    };
    assert_eq!(done.method, "sample.registered");

    // A repeated `initialized` doesn't run it again: the next thing heard is the answer below.
    host.send(Notification::new("initialized", None)).await;
    host.next_id += 1;
    host.send(Request::new(host.next_id, "sample.nope", None))
        .await;
    assert!(matches!(host.recv().await, Message::Response(_)));
}
