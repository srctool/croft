// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The Clock sample's sidecar (L2-2): the time from the machine, and a ticker. The view asks
//! `clock.now` through `sidecar.call`; while the stopwatch runs it turns the ticker on with
//! `clock.ticker`, and the sidecar publishes `srctool.sample-clock.tick` once a second (the
//! sidecar's way to reach its views, ADR-66).

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Deserialize;
use serde_json::{Value, json};
use srctool_sprout::{Context, RpcError, Sprout};
use tokio::task::JoinHandle;

const TOPIC: &str = "srctool.sample-clock.tick";

fn now_ms() -> u64 {
    // A clock before 1970 reads as the epoch; nothing here depends on it.
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

async fn now(_ctx: Context, _params: ()) -> Result<Value, RpcError> {
    Ok(json!({ "epochMs": now_ms() }))
}

#[derive(Deserialize)]
struct Ticker {
    running: bool,
}

async fn ticker(
    ctx: Context,
    params: Ticker,
    task: Arc<Mutex<Option<JoinHandle<()>>>>,
) -> Result<Value, RpcError> {
    let mut slot = task.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(running) = slot.take() {
        running.abort();
    }
    if params.running {
        *slot = Some(tokio::spawn(async move {
            let mut every = tokio::time::interval(Duration::from_secs(1));
            loop {
                every.tick().await;
                let event = json!({ "topic": TOPIC, "payload": { "epochMs": now_ms() } });
                // A host that went away ends the process; a failed publish isn't worth a crash.
                let _: Result<Value, RpcError> = ctx.client.call("events.publish", &event).await;
            }
        }));
    }
    Ok(Value::Null)
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let task: Arc<Mutex<Option<JoinHandle<()>>>> = Arc::default();
    let sprout = Sprout::new()
        .method("clock.now", now)
        .method("clock.ticker", move |ctx: Context, params: Ticker| {
            ticker(ctx, params, Arc::clone(&task))
        });
    match sprout.run_stdio().await {
        Ok(exit) => std::process::exit(exit.code()),
        Err(error) => {
            eprintln!("sample-clock sidecar: {error}");
            std::process::exit(2);
        }
    }
}
