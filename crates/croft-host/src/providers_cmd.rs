// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Carries `providers.call` to the sprout that provides the interface (L2-6, FR-44): the host
//! sends the same `{ interface, method, params }` to the provider's sidecar as the request
//! `providers.call`. A sprout whose provider half is a view only has no way to answer yet.

use croft_core::api::{CallError, Provider};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::sidecar_cmd::SidecarState;

pub struct HostProvider(pub AppHandle);

impl Provider for HostProvider {
    fn invoke(&self, field: &str, provider: &str, call: &Value) -> Result<Value, CallError> {
        let Some(sidecars) = self.0.try_state::<SidecarState>() else {
            return Err(unreachable());
        };
        // The router runs on a blocking thread, so waiting here doesn't hold up the runtime.
        let answer = tauri::async_runtime::block_on(sidecars.call(
            field,
            provider,
            None,
            &json!({ "method": "providers.call", "params": call }),
        ));
        answer.map_err(|e| CallError {
            code: i32::try_from(e.code.code()).unwrap_or(-32603),
            message: e.message.clone(),
            detail: "croft-providers-call-failed",
        })
    }
}

fn unreachable() -> CallError {
    CallError {
        code: -32004,
        message: "The provider can't be reached.".into(),
        detail: "croft-providers-call-unreachable",
    }
}
