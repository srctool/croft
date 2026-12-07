// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The sidecar's stdio loop: handshake, routing and cancellation.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use croft_protocol::codec::MessageCodec;
use croft_protocol::framing::FrameError;
use croft_protocol::handshake::{CancelParams, InitializeParams, InitializeResult, methods};
use croft_protocol::{ErrorCode, Id, Message, Notification, Request, Response, RpcError};
use futures_util::{SinkExt, StreamExt};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc;
use tokio::task::AbortHandle;
use tokio_util::codec::{FramedRead, FramedWrite};

use crate::client::Client;

type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send>>;
type MethodFn =
    Arc<dyn Fn(Context, Option<Value>) -> BoxFuture<Result<Value, RpcError>> + Send + Sync>;
type NotificationFn = Arc<dyn Fn(Context, Option<Value>) -> BoxFuture<()> + Send + Sync>;
type StartFn = Box<dyn FnOnce(Context) -> BoxFuture<()> + Send>;
type Inflight = Arc<Mutex<HashMap<Id, AbortHandle>>>;

/// What a handler gets besides the request's params.
#[derive(Debug, Clone)]
pub struct Context {
    /// Calls the host's API.
    pub client: Client,
    init: Arc<OnceLock<InitializeParams>>,
}

impl Context {
    /// What the host said in `initialize`: the API version, the sprout, field, device,
    /// locale and theme. `None` until the host has sent it.
    pub fn initialize_params(&self) -> Option<&InitializeParams> {
        self.init.get()
    }
}

/// How the loop ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    /// `shutdown` then `exit`: the host stopped the sidecar properly.
    Clean,
    /// `exit` without `shutdown`, or the host closed stdin.
    WithoutShutdown,
}

impl Exit {
    /// The process exit code the protocol asks for (as in LSP): 0 or 1.
    pub fn code(self) -> i32 {
        match self {
            Self::Clean => 0,
            Self::WithoutShutdown => 1,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SproutError {
    /// Bad framing: the stream is out of step and can't go on.
    #[error("the connection is out of step: {0}")]
    Framing(#[from] FrameError),
}

/// A sidecar: the methods and notifications it serves, and what it offers the host.
#[derive(Default)]
pub struct Sprout {
    methods: HashMap<String, MethodFn>,
    notifications: HashMap<String, NotificationFn>,
    capabilities: Map<String, Value>,
    on_initialized: Option<StartFn>,
}

impl Sprout {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an entry to the `capabilities` returned from `initialize`.
    pub fn capability(mut self, name: impl Into<String>, value: Value) -> Self {
        self.capabilities.insert(name.into(), value);
        self
    }

    /// Runs once, when the host says it is ready (`initialized`): the place for what a sidecar
    /// does without being asked, such as `commands.register` or `events.subscribe`. It runs
    /// beside the loop, so it can call the host and wait for the answers; `ctx` can be kept to
    /// call the host later. A second call replaces the first.
    pub fn on_initialized<F, Fut>(mut self, hook: F) -> Self
    where
        F: FnOnce(Context) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        self.on_initialized = Some(Box::new(move |ctx| Box::pin(hook(ctx))));
        self
    }

    /// Serves a request from the host (for example `mcp.call` or `lifecycle.saveState`).
    /// Params that don't read as `P` are answered with `-32602`; an `Err` is sent as the
    /// error response.
    pub fn method<P, R, F, Fut>(mut self, name: impl Into<String>, handler: F) -> Self
    where
        P: DeserializeOwned + Send + 'static,
        R: Serialize,
        F: Fn(Context, P) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<R, RpcError>> + Send + 'static,
    {
        let handler = Arc::new(handler);
        self.methods.insert(
            name.into(),
            Arc::new(move |ctx, params| {
                let handler = Arc::clone(&handler);
                Box::pin(async move {
                    let params = read_params::<P>(params)?;
                    let result = handler(ctx, params).await?;
                    serde_json::to_value(result).map_err(|err| {
                        RpcError::new(ErrorCode::InternalError)
                            .with_data_code("srctool-sprout-server-result", Some(err.to_string()))
                    })
                })
            }),
        );
        self
    }

    /// Serves a notification from the host (for example `lifecycle.hidden`). Params that
    /// don't read as `P` are dropped.
    pub fn notification<P, F, Fut>(mut self, name: impl Into<String>, handler: F) -> Self
    where
        P: DeserializeOwned + Send + 'static,
        F: Fn(Context, P) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let handler = Arc::new(handler);
        self.notifications.insert(
            name.into(),
            Arc::new(move |ctx, params| {
                let handler = Arc::clone(&handler);
                Box::pin(async move {
                    if let Ok(params) = read_params::<P>(params) {
                        handler(ctx, params).await;
                    }
                })
            }),
        );
        self
    }

    /// Runs on the process's stdin and stdout until the host sends `exit` or closes stdin.
    pub async fn run_stdio(self) -> Result<Exit, SproutError> {
        self.serve(tokio::io::stdin(), tokio::io::stdout()).await
    }

    /// Runs on any byte stream; tests use an in-memory pipe.
    pub async fn serve<R, W>(self, reader: R, writer: W) -> Result<Exit, SproutError>
    where
        R: AsyncRead + Unpin + Send + 'static,
        W: AsyncWrite + Unpin + Send + 'static,
    {
        let (tx, mut rx) = mpsc::unbounded_channel::<Message>();
        let client = Client::new(tx);
        let writer_task = tokio::spawn(async move {
            let mut output = FramedWrite::new(writer, MessageCodec::default());
            while let Some(message) = rx.recv().await {
                if output.send(message).await.is_err() {
                    break;
                }
            }
        });

        let mut input = FramedRead::new(reader, MessageCodec::default());
        let mut state = State {
            sprout: self,
            ctx: Context {
                client: client.clone(),
                init: Arc::new(OnceLock::new()),
            },
            inflight: Arc::new(Mutex::new(HashMap::new())),
            shut_down: false,
        };

        let outcome = loop {
            let item = match input.next().await {
                None => break Ok(Exit::WithoutShutdown),
                Some(Err(error)) => break Err(SproutError::Framing(error)),
                Some(Ok(item)) => item,
            };
            let message = match item {
                Ok(message) => message,
                Err(bad) => {
                    state.send(Message::Response(bad.into_response()));
                    continue;
                }
            };
            if let Some(exit) = state.handle(message) {
                break Ok(exit);
            }
        };

        // Stop what's still running, fail waiting calls, then let the writer flush.
        for (_, handle) in state.inflight().drain() {
            handle.abort();
        }
        client.close();
        drop(state);
        drop(client);
        let _ = writer_task.await;
        outcome
    }
}

struct State {
    sprout: Sprout,
    ctx: Context,
    inflight: Inflight,
    shut_down: bool,
}

impl State {
    fn send(&self, message: Message) {
        // A closed writer means the host is gone; the read loop ends on its own.
        let _ = self.ctx.client.send(message);
    }

    fn inflight(&self) -> std::sync::MutexGuard<'_, HashMap<Id, AbortHandle>> {
        self.inflight.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Handles one message; `Some` when the loop should end.
    fn handle(&mut self, message: Message) -> Option<Exit> {
        match message {
            Message::Request(request) => {
                self.request(request);
                None
            }
            Message::Notification(notification) => self.notification(notification),
            Message::Response(response) => {
                self.ctx.client.resolve(response);
                None
            }
        }
    }

    fn request(&mut self, request: Request) {
        match request.method.as_str() {
            methods::INITIALIZE => {
                let response = match request.params_as::<InitializeParams>() {
                    Ok(params) => {
                        // The host sends `initialize` once; a repeat keeps the first.
                        let _ = self.ctx.init.set(params);
                        let result = InitializeResult {
                            capabilities: self.sprout.capabilities.clone(),
                        };
                        request.ok(serde_json::to_value(result).unwrap_or(Value::Null))
                    }
                    Err(error) => request.err(error),
                };
                self.send(Message::Response(response));
            }
            methods::SHUTDOWN => {
                self.shut_down = true;
                self.send(Message::Response(request.ok(Value::Null)));
            }
            _ => self.dispatch(request),
        }
    }

    fn dispatch(&self, request: Request) {
        let Some(handler) = self.sprout.methods.get(&request.method).cloned() else {
            let error = RpcError::with_message(
                ErrorCode::MethodNotFound,
                format!("This sprout doesn't serve {}.", request.method),
            )
            .with_data_code("srctool-sprout-server-methodNotFound", None);
            self.send(Message::Response(request.err(error)));
            return;
        };
        let ctx = self.ctx.clone();
        let inflight = Arc::clone(&self.inflight);
        let id = request.id.clone();
        // Hold the lock across spawn and insert, so a fast handler can't finish before
        // it's registered. Whoever removes the entry first (the handler, or a cancel)
        // is the one that answers, so a request is never answered twice.
        let mut map = self.inflight();
        let task = tokio::spawn({
            let id = id.clone();
            async move {
                let outcome = handler(ctx.clone(), request.params).await;
                let owns_answer = inflight
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .remove(&id)
                    .is_some();
                if owns_answer {
                    let response = Response {
                        id: Some(id),
                        outcome,
                    };
                    let _ = ctx.client.send(Message::Response(response));
                }
            }
        });
        map.insert(id, task.abort_handle());
    }

    fn notification(&mut self, notification: Notification) -> Option<Exit> {
        match notification.method.as_str() {
            methods::EXIT => Some(if self.shut_down {
                Exit::Clean
            } else {
                Exit::WithoutShutdown
            }),
            methods::INITIALIZED => {
                if let Some(hook) = self.sprout.on_initialized.take() {
                    tokio::spawn(hook(self.ctx.clone()));
                }
                None
            }
            methods::CANCEL_REQUEST => {
                if let Ok(CancelParams { id }) = notification.params_as() {
                    self.cancel(&id);
                }
                None
            }
            name => {
                if let Some(handler) = self.sprout.notifications.get(name).cloned() {
                    tokio::spawn(handler(self.ctx.clone(), notification.params));
                }
                None
            }
        }
    }

    fn cancel(&self, id: &Id) {
        let handle = self.inflight().remove(id);
        if let Some(handle) = handle {
            handle.abort();
            let error = RpcError::new(ErrorCode::Cancelled);
            self.send(Message::Response(Response {
                id: Some(id.clone()),
                outcome: Err(error),
            }));
        }
    }
}

fn read_params<P: DeserializeOwned>(params: Option<Value>) -> Result<P, RpcError> {
    serde_json::from_value(params.unwrap_or(Value::Null)).map_err(|err| {
        RpcError::new(ErrorCode::InvalidParams)
            .with_data_code("srctool-sprout-server-params", Some(err.to_string()))
    })
}
