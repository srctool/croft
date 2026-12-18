// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Asking the user in the middle of a call (H18). A call into `process`, `terminal` or `http`
//! may need an answer the broker doesn't have yet; the host shows the question and the call
//! waits for it. With nobody to ask, the answer is no.

use std::time::{Duration, Instant};

use serde_json::Value;
use tokio::sync::oneshot::error::TryRecvError;

use super::{Api, CallError, Origin, denied};
use crate::broker::{Check, Prompt, Request};

/// Shows a question to the user. The answer goes to [`crate::broker::Broker::answer`].
pub trait Asker: Send + Sync + 'static {
    /// `field` is the field the question is about, so the host can find its window.
    fn ask(&self, field: &str, prompt: Prompt);
}

/// How long a call waits for an answer before it counts as no.
const WAIT: Duration = Duration::from_secs(10 * 60);

impl Api {
    /// Who shows the user's questions; none means every question is answered no.
    pub fn set_asker(&self, asker: std::sync::Arc<dyn Asker>) {
        *self
            .asker
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(asker);
    }

    /// Checks `request` with the broker and waits for the user when it asks.
    pub(crate) fn allow(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        request: &Request,
    ) -> Result<(), CallError> {
        let context = self.context(origin, permissions);
        let (prompt, mut reply) = match self.broker.check(&context, request) {
            Check::Allowed => return Ok(()),
            Check::Denied(denial) => {
                return Err(super::fail(denial.code(), denial.detail(), denial.message));
            }
            Check::Waiting { prompt, reply } => (prompt, reply),
        };
        let id = prompt.id;
        let asker = self
            .asker
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        let Some(asker) = asker else {
            self.broker.cancel(id);
            return Err(denied(
                "croft-api-ask-nobody",
                "Croft can't ask you right now.",
            ));
        };
        asker.ask(origin.field, prompt);
        let deadline = Instant::now() + WAIT;
        loop {
            match reply.try_recv() {
                Ok(Ok(())) => return Ok(()),
                Ok(Err(denial)) => {
                    return Err(super::fail(denial.code(), denial.detail(), denial.message));
                }
                Err(TryRecvError::Closed) => {
                    return Err(denied("croft-api-ask-refused", "You didn't allow that."));
                }
                Err(TryRecvError::Empty) => {}
            }
            if Instant::now() >= deadline {
                self.broker.cancel(id);
                return Err(denied("croft-api-ask-timeout", "Nobody answered."));
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }
}
