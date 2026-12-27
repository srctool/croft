// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Croft without a window (H1, srctool/croft#221): the pieces `croft-host` builds around Tauri,
//! built without it, so an agent can load a sprout from a folder and call it. A field is chosen
//! once; the dev folders registered in `dev-sprouts.toml` are the sprouts that load. Nothing
//! here discovers a folder on its own, and a sprout keeps the permissions it declared: the
//! broker has no one to ask, so what needs a question is refused.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::runtime::Handle;
use tokio::sync::broadcast;

use crate::api::{Api, Notice};
use crate::broker::Broker;
use crate::devwatch::{DevChange, DevWatcher};
use crate::mcp::{Caller, Failure, HOST_SPROUT, Host, Kind, Tool};
use crate::paths::Paths;
use crate::sidecars::{BrokeredHost, Key, Sidecars, Status, spec_for};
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

/// How many published events are kept for `croft_events_read`.
const EVENTS_KEPT: usize = 1000;

/// An event a sprout received, as the agent reads it.
#[derive(Debug, Clone)]
struct Seen {
    seq: u64,
    to: String,
    from: Option<String>,
    topic: String,
    payload: Value,
}

#[derive(Default)]
struct Events {
    last: u64,
    kept: VecDeque<Seen>,
}

/// The core, without a window.
pub struct Headless {
    api: Arc<Api>,
    events: Arc<Mutex<Events>>,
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
        let host = BrokeredHost::new(Arc::clone(&api), |_: &Key| None);
        let (reloads, _) = broadcast::channel(64);
        let events: Arc<Mutex<Events>> = Arc::default();
        let runtime = Handle::try_current().ok();
        if let Some(runtime) = &runtime {
            // Subscribed before anything can publish, so no event is missed.
            let mut notices = api.subscribe();
            let kept = Arc::clone(&events);
            runtime.spawn(async move {
                while let Ok(notice) = notices.recv().await {
                    record(&kept, notice);
                }
            });
        }
        let headless = Arc::new(Self {
            api,
            events,
            sprouts: Sprouts::new(paths.clone()),
            paths,
            field: field.to_owned(),
            sidecars: Sidecars::new(Arc::new(host)),
            reloads,
            watcher: Mutex::new(None),
            runtime,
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

    /// The host API, for a caller that stands in for a sprout (tests).
    #[must_use]
    pub fn api(&self) -> &Api {
        &self.api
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

    fn sidecar_spec(&self, sprout: &str) -> Result<crate::sidecars::Spec, Failure> {
        spec_for(&self.sprouts, &self.paths, &self.field, sprout, LOCALE)
            .map_err(|e| refused(i32::try_from(e.code.code()).unwrap_or(-32603), e.message))
    }

    /// The dev sprouts and the state of each one's sidecar.
    fn listed(&self) -> Result<Value, Failure> {
        let ids = self
            .dev_sprouts()
            .map_err(|_| refused(-32603, "Croft couldn't read the dev folders."))?;
        let sprouts: Vec<Value> = ids
            .into_iter()
            .map(|id| {
                let state = if self.sidecar_spec(&id).is_err() {
                    "none"
                } else {
                    match self.sidecars.status(&Key::new(&self.field, &id)) {
                        None | Some(Status::Sleeping) => "sleeping",
                        Some(Status::Running) => "running",
                        Some(Status::Restarting { .. }) => "restarting",
                        Some(Status::Crashed) => "crashed",
                        Some(Status::Off) => "off",
                    }
                };
                json!({ "id": id, "sidecar": state })
            })
            .collect();
        Ok(json!({ "field": self.field, "sprouts": sprouts }))
    }

    /// The last `lines` lines of a sidecar's log, which may not exist yet.
    fn log(&self, sprout: &str, lines: Option<&Value>) -> Result<Value, Failure> {
        let spec = self.sidecar_spec(sprout)?;
        let count = lines
            .and_then(Value::as_u64)
            .map_or(50, |n| n.clamp(1, 500));
        let text = std::fs::read_to_string(&spec.log).unwrap_or_default();
        let all: Vec<&str> = text.lines().collect();
        let from = all
            .len()
            .saturating_sub(usize::try_from(count).unwrap_or(500));
        Ok(Value::String(all[from..].join("\n")))
    }

    fn read_events(&self, since: Option<u64>) -> Value {
        let events = self.events.lock().unwrap_or_else(PoisonError::into_inner);
        let since = since.unwrap_or(0);
        let list: Vec<Value> = events
            .kept
            .iter()
            .filter(|seen| seen.seq > since)
            .map(|seen| {
                json!({ "seq": seen.seq, "to": seen.to, "from": seen.from,
                    "topic": seen.topic, "payload": seen.payload })
            })
            .collect();
        json!({ "events": list, "next": events.last.max(since) })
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

fn record(events: &Mutex<Events>, notice: Notice) {
    let Notice::Deliver {
        sprout,
        method: "events.event",
        params,
        from,
        ..
    } = notice
    else {
        return;
    };
    let mut events = events.lock().unwrap_or_else(PoisonError::into_inner);
    events.last += 1;
    let seq = events.last;
    events.kept.push_back(Seen {
        seq,
        to: sprout,
        from,
        topic: params
            .get("topic")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        payload: params.get("payload").cloned().unwrap_or(Value::Null),
    });
    while events.kept.len() > EVENTS_KEPT {
        events.kept.pop_front();
    }
}

fn host_tool(name: &str, title: &str, kind: Kind, schema: Value) -> Tool {
    Tool {
        sprout: HOST_SPROUT.to_owned(),
        sprout_name: "Croft".to_owned(),
        name: name.to_owned(),
        exposed: format!("croft_{name}"),
        title: title.to_owned(),
        kind,
        schema,
    }
}

fn refused(code: i32, message: impl Into<String>) -> Failure {
    Failure {
        code,
        message: message.into(),
    }
}

fn text<'a>(input: &'a Value, key: &str) -> Result<&'a str, Failure> {
    input
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| refused(-32602, format!("`{key}` is required.")))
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

    fn call(
        &self,
        _field: &str,
        tool: &Tool,
        input: &Value,
        caller: &Caller,
    ) -> Result<Value, Failure> {
        // The router runs on a blocking thread, so waiting here doesn't hold up the runtime.
        self.runtime
            .block_on(self.headless.call(
                &tool.sprout,
                "mcp.call",
                Some(json!({ "tool": tool.name, "input": input, "caller": caller.to_json() })),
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

    fn host_tools(&self) -> Vec<Tool> {
        let sprout = json!({ "type": "object", "required": ["sprout"],
            "properties": { "sprout": { "type": "string", "description": "The sprout's id." } } });
        vec![
            host_tool(
                "sprouts_list",
                "List the dev sprouts and where each sidecar stands",
                Kind::Read,
                json!({ "type": "object" }),
            ),
            host_tool(
                "sidecar_call",
                "Call a method of a sprout's own sidecar (it starts on its first call)",
                Kind::Act,
                json!({ "type": "object", "required": ["sprout", "method"], "properties": {
                    "sprout": { "type": "string" }, "method": { "type": "string" },
                    "params": { "type": ["object", "array", "null"] } } }),
            ),
            host_tool(
                "sidecar_stop",
                "Stop a sprout's sidecar; its next call starts it again",
                Kind::Act,
                sprout.clone(),
            ),
            host_tool(
                "sidecar_log",
                "Read the last lines of a sprout's sidecar log",
                Kind::Read,
                json!({ "type": "object", "required": ["sprout"], "properties": {
                    "sprout": { "type": "string" },
                    "lines": { "type": "integer", "minimum": 1, "maximum": 500 } } }),
            ),
            host_tool(
                "events_read",
                "Read the events sprouts received, after `since` (the `next` of the last read)",
                Kind::Read,
                json!({ "type": "object", "properties": {
                    "since": { "type": "integer", "minimum": 0 } } }),
            ),
        ]
    }

    fn host_call(&self, _field: &str, tool: &Tool, input: &Value) -> Result<Value, Failure> {
        let headless = &self.headless;
        match tool.name.as_str() {
            "sprouts_list" => headless.listed(),
            "sidecar_call" => {
                let sprout = text(input, "sprout")?;
                let method = text(input, "method")?;
                let params = input.get("params").filter(|p| !p.is_null()).cloned();
                self.runtime
                    .block_on(headless.call(sprout, method, params))
                    .map_err(|e| refused(i32::try_from(e.code.code()).unwrap_or(-32603), e.message))
            }
            "sidecar_stop" => {
                let sprout = text(input, "sprout")?;
                headless.sidecar_spec(sprout)?;
                self.runtime.block_on(headless.sidecars.stop_sprout(sprout));
                Ok(json!({ "stopped": sprout }))
            }
            "sidecar_log" => headless.log(text(input, "sprout")?, input.get("lines")),
            "events_read" => Ok(headless.read_events(input.get("since").and_then(Value::as_u64))),
            _ => Err(refused(-32004, "Croft doesn't serve that tool.")),
        }
    }
}
