// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `srctool-sprout`: the Rust SDK for sprout sidecars.
//!
//! A sidecar speaks the plugin API as JSON-RPC 2.0 over stdio with `Content-Length`
//! framing (`croft-protocol`, ADR-5). This crate runs the loop: it answers the handshake,
//! routes the host's requests and notifications to your handlers, lets those handlers (and
//! the rest of your program) call the host's API, and honours `$/cancelRequest`.
//!
//! ```no_run
//! use srctool_sprout::{Context, Sprout};
//! use croft_protocol::RpcError;
//! use serde_json::{Value, json};
//!
//! async fn count(_ctx: Context, _params: ()) -> Result<Value, RpcError> {
//!     Ok(json!(3))
//! }
//!
//! # async fn run() -> Result<(), srctool_sprout::SproutError> {
//! let exit = Sprout::new().method("notes.count", count).run_stdio().await?;
//! std::process::exit(exit.code());
//! # }
//! ```
//!
//! stdout carries the protocol: log to stderr (the host writes it to the sprout's log).
//!
//! Spec: `docs/design/05 - Host Development/03 - Plugin API.md`; US-7.

mod client;
mod server;

pub use client::Client;
pub use croft_protocol::{API_VERSION, ErrorCode, Id, RpcError};
pub use server::{Context, Exit, Sprout, SproutError};
