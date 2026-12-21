// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Croft without a window (H1, srctool/croft#221): the pieces `croft-host` builds around Tauri,
//! built without it, so an agent can load a sprout from a folder and call it. A field is chosen
//! once; the dev folders registered in `dev-sprouts.toml` are the sprouts that load. Nothing
//! here discovers a folder on its own, and a sprout keeps the permissions it declared: the
//! broker has no one to ask, so what needs a question is refused.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::runtime::Handle;
use tokio::sync::broadcast;

use crate::api::Api;
use crate::broker::Broker;
use crate::devwatch::{DevChange, DevWatcher};
use crate::mcp::{Failure, Host, Tool};
use crate::paths::Paths;
use crate::sidecars::{BrokeredHost, Key, Sidecars, spec_for};
use crate::sprouts::{Sprouts, SproutsError};
use croft_protocol::RpcError;

/// The language sidecars are told until Settings has one (`initialize.locale`).
const LOCALE: &str = "en";

/// A dev sprout was saved: its views are made again, and `sidecar` says its helper was restarted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reload {
    pub sprout: String,
    pub sidecar: bool,
}

/// The core, without a window.
pub struct Headless {
    paths: Paths,
    field: String,
    sprouts: Sprouts,
    sidecars: Sidecars,
    reloads: broadcast::Sender<Reload>,
    watcher: Mutex<Option<DevWatcher>>,
    /// The runtime the sidecar restarts run on; `None` when made outside one.
    runtime: Option<Handle>,
}

impl Headless {
    /// Loads the dev folders of `field` and watches them: a save is gathered for `debounce`,
    /// then announced on [`Headless::reloads`], and a changed sidecar is stopped so its next call
    /// runs the new code.
    #[must_use]
    pub fn new(paths: Paths, field: &str, debounce: Duration) -> Arc<Self> {
        let api = Arc::new(Api::new(
            paths.clone(),
            Arc::new(Broker::new(paths.clone())),
        ));
        let host = BrokeredHost::new(api, |_: &Key| None);
        let (reloads, _) = broadcast::channel(64);
        let headless = Arc::new(Self {
            sprouts: Sprouts::new(paths.clone()),
            paths,
            field: field.to_owned(),
            sidecars: Sidecars::new(Arc::new(host)),
            reloads,
            watcher: Mutex::new(None),
            runtime: Handle::try_current().ok(),
        });
        let weak = Arc::downgrade(&headless);
        let watcher = DevWatcher::new(debounce, move |change| {
            if let Some(headless) = weak.upgrade() {
                headless.changed(change);
            }
        });
        if let Ok(folders) = headless.sprouts.dev_folders() {
            watcher.sync(&folders);
        }
        *headless
            .watcher
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(watcher);
        headless
    }

    fn changed(&self, change: DevChange) {
        let (sidecars, reloads) = (self.sidecars.clone(), self.reloads.clone());
        let reload = Reload {
            sprout: change.sprout,
            sidecar: change.sidecar,
        };
        match (&self.runtime, change.sidecar) {
            (Some(runtime), true) => {
                runtime.spawn(async move {
                    sidecars.stop_sprout(&reload.sprout).await;
                    let _ = reloads.send(reload);
                });
            }
            _ => {
                let _ = reloads.send(reload);
            }
        }
    }

    /// Saves of dev sprouts, as they happen.
    #[must_use]
    pub fn reloads(&self) -> broadcast::Receiver<Reload> {
        self.reloads.subscribe()
    }

    /// The field the sprouts run in.
    #[must_use]
    pub fn field(&self) -> &str {
        &self.field
    }

    /// The ids of the registered dev sprouts.
    ///
    /// # Errors
    ///
    /// `dev-sprouts.toml` can't be read.
    pub fn dev_sprouts(&self) -> Result<Vec<String>, SproutsError> {
        Ok(self
            .sprouts
            .dev_folders()?
            .into_iter()
            .map(|(id, _)| id)
            .collect())
    }

    /// Calls a method of `sprout`'s own sidecar, starting it if it isn't running (ADR-66).
    ///
    /// # Errors
    ///
    /// `-32004` when the sprout is off here or has no sidecar; otherwise the sidecar's own error.
    pub async fn call(
        &self,
        sprout: &str,
        method: &str,
        params: Option<Value>,
    ) -> Result<Value, RpcError> {
        let spec = spec_for(&self.sprouts, &self.paths, &self.field, sprout, LOCALE)?;
        self.sidecars.call(&spec, method, params).await
    }

    /// Stops every sidecar.
    pub async fn stop(&self) {
        self.sidecars.stop_all().await;
    }

    /// What the agent socket needs: the field and the sidecars to run a tool in.
    ///
    /// # Panics
    ///
    /// Outside a Tokio runtime: the host waits on its sidecar calls with the runtime it is made in.
    #[must_use]
    pub fn agents(self: &Arc<Self>) -> AgentHost {
        AgentHost {
            headless: Arc::clone(self),
            runtime: Handle::current(),
        }
    }
}

/// [`Host`] for `croft_core::mcp::Server`: tools run in the sprouts' sidecars.
pub struct AgentHost {
    headless: Arc<Headless>,
    runtime: Handle,
}

impl Host for AgentHost {
    fn field(&self) -> Option<String> {
        Some(self.headless.field.clone())
    }

    fn call(&self, _field: &str, tool: &Tool, input: &Value) -> Result<Value, Failure> {
        // The router runs on a blocking thread, so waiting here doesn't hold up the runtime.
        self.runtime
            .block_on(self.headless.call(
                &tool.sprout,
                "mcp.call",
                Some(json!({ "tool": tool.name, "input": input })),
            ))
            .map_err(|e| Failure {
                code: i32::try_from(e.code.code()).unwrap_or(-32603),
                message: e.message.clone(),
            })
    }

    /// No one to ask: an `act` tool runs only for an agent the user turned `act` on for.
    fn approve(&self, _field: &str, _agent: &str, _tool: &Tool) -> bool {
        false
    }
}
