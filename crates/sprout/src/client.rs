// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Calls from the sidecar to the host's plugin API.

use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use croft_protocol::handshake::CancelParams;
use croft_protocol::{ErrorCode, Id, Message, Notification, Request, Response, RpcError};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio::sync::{mpsc, oneshot};

type Pending = HashMap<Id, oneshot::Sender<Result<Value, RpcError>>>;

#[derive(Debug)]
struct Inner {
    tx: mpsc::UnboundedSender<Message>,
    pending: Mutex<Pending>,
    next_id: AtomicI64,
}

/// A handle for calling the host. Cheap to clone; every clone shares one connection.
#[derive(Debug, Clone)]
pub struct Client {
    inner: Arc<Inner>,
}

impl Client {
    pub(crate) fn new(tx: mpsc::UnboundedSender<Message>) -> Self {
        Self {
            inner: Arc::new(Inner {
                tx,
                pending: Mutex::new(HashMap::new()),
                next_id: AtomicI64::new(1),
            }),
        }
    }

    /// Calls a method of the plugin API and reads its result as `R`.
    ///
    /// Use the generated types in `croft_protocol::generated` for `params` and `R`. If the
    /// returned future is dropped before the answer arrives, the request is cancelled with
    /// `$/cancelRequest`.
    pub async fn call<P: Serialize, R: DeserializeOwned>(
        &self,
        method: &str,
        params: &P,
    ) -> Result<R, RpcError> {
        let id = Id::Number(self.inner.next_id.fetch_add(1, Ordering::Relaxed));
        let (answer_tx, answer_rx) = oneshot::channel();
        self.pending().insert(id.clone(), answer_tx);
        let mut guard = CancelOnDrop {
            client: self,
            id: Some(id.clone()),
        };
        self.send(Message::Request(Request::new(
            id,
            method,
            to_params(params)?,
        )))?;
        let outcome = answer_rx
            .await
            .map_err(|_| closed("the host closed the connection"))?;
        guard.id = None;
        let value = outcome?;
        serde_json::from_value(value).map_err(|err| {
            RpcError::new(ErrorCode::InternalError)
                .with_data_code("srctool-sprout-client-result", Some(err.to_string()))
        })
    }

    /// Sends a notification, which has no answer.
    pub fn notify<P: Serialize>(&self, method: &str, params: &P) -> Result<(), RpcError> {
        self.send(Message::Notification(Notification::new(
            method,
            to_params(params)?,
        )))
    }

    pub(crate) fn send(&self, message: Message) -> Result<(), RpcError> {
        self.inner
            .tx
            .send(message)
            .map_err(|_| closed("the connection to the host is closed"))
    }

    /// Delivers a response from the host to the call waiting for it.
    pub(crate) fn resolve(&self, response: Response) {
        let Some(id) = response.id else { return };
        if let Some(waiting) = self.pending().remove(&id) {
            // The caller may have given up; nothing to do then.
            let _ = waiting.send(response.outcome);
        }
    }

    /// Fails every call still waiting, when the connection ends.
    pub(crate) fn close(&self) {
        let waiting: Vec<_> = self.pending().drain().collect();
        for (_, sender) in waiting {
            let _ = sender.send(Err(closed("the host closed the connection")));
        }
    }

    fn pending(&self) -> std::sync::MutexGuard<'_, Pending> {
        self.inner
            .pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

/// Cancels the request when the call is dropped before its answer.
struct CancelOnDrop<'a> {
    client: &'a Client,
    id: Option<Id>,
}

impl Drop for CancelOnDrop<'_> {
    fn drop(&mut self) {
        let Some(id) = self.id.take() else { return };
        self.client.pending().remove(&id);
        let _ = self
            .client
            .send(CancelParams { id }.into_notification().into());
    }
}

fn to_params<P: Serialize>(params: &P) -> Result<Option<Value>, RpcError> {
    let value = serde_json::to_value(params).map_err(|err| {
        RpcError::new(ErrorCode::InvalidParams)
            .with_data_code("srctool-sprout-client-params", Some(err.to_string()))
    })?;
    Ok(match value {
        Value::Null => None,
        other => Some(other),
    })
}

fn closed(detail: &str) -> RpcError {
    RpcError::new(ErrorCode::InternalError)
        .with_data_code("srctool-sprout-client-closed", Some(detail.to_owned()))
}
