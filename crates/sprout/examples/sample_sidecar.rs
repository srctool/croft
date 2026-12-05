// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! A sample sidecar for the SDK's own tests and as a template: it serves `notes.count`,
//! `notes.read` (which calls the host's `fs.read`) and `notes.echoLocale`, then exits
//! with the protocol's exit code.
//!
//! Run it by hand: it waits for a host on stdin; `sprout dev --browser` (L0-5) starts it.

use croft_protocol::RpcError;
use croft_protocol::generated::{FsReadParams, FsReadResult};
use serde_json::{Value, json};
use srctool_sprout::{Context, Sprout};

async fn count(_ctx: Context, _params: ()) -> Result<Value, RpcError> {
    Ok(json!({ "count": 3 }))
}

/// Reads a note through the host: the sprout never touches the disk itself (ADR-6).
async fn read(ctx: Context, params: FsReadParams) -> Result<FsReadResult, RpcError> {
    ctx.client.call("fs.read", &params).await
}

async fn echo_locale(ctx: Context, _params: ()) -> Result<Value, RpcError> {
    Ok(json!({ "locale": ctx.initialize_params().map(|init| init.locale.clone()) }))
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let sprout = Sprout::new()
        .capability("notes", json!(true))
        .method("notes.count", count)
        .method("notes.read", read)
        .method("notes.echoLocale", echo_locale);
    match sprout.run_stdio().await {
        Ok(exit) => std::process::exit(exit.code()),
        Err(error) => {
            eprintln!("sample sidecar: {error}");
            std::process::exit(2);
        }
    }
}
