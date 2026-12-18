// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! What is running for sprouts right now: programs, terminals and HTTP requests. Kept apart
//! from [`super::State`] because background threads hold a handle to it to clean up after
//! themselves.

use std::collections::BTreeMap;

use tokio::sync::oneshot;

use super::process::Proc;
use super::terminal::Term;

#[derive(Default)]
pub(crate) struct Live {
    pub processes: BTreeMap<String, Proc>,
    pub terminals: BTreeMap<String, Term>,
    /// `(field, sprout, request id)` of an HTTP request in flight, to the way to cancel it.
    pub requests: BTreeMap<(String, String, String), oneshot::Sender<()>>,
    pub next: u64,
}
