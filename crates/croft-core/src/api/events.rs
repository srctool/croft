// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `events`: topics namespaced by sprout id. A topic is `<full sprout id>.<name>` (such as
//! `srctool.bloom.thumbs`), made of letters, digits and `.`, `-`, `_`, at most 128 characters. A
//! sprout listens to any topic and publishes only its own (`<full sprout id>.…`, never a short
//! form of the id); the host's topics carry typed payloads (the schema's `x-topics`)
//! and only the host publishes them (`Api::publish_host`).

use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use super::CallError;
use super::{Api, Notice, Origin, denied, invalid, text};
use croft_protocol::generated as types;

/// The host's topics, from the schema.
pub const HOST_TOPICS: &[&str] = &[
    "project.opened",
    "project.closed",
    "project.activated",
    "sprout.focused",
    "sprout.hidden",
    "field.switched",
    "selection.changed",
    "fs.changed",
    "fs.rescan",
    "theme.changed",
    "keymap.changed",
    "sidecar.restarted",
];

/// The largest payload a sprout publishes.
const PAYLOAD_LIMIT: usize = 1024 * 1024;

fn valid_topic(topic: &str) -> bool {
    topic.len() <= 128
        && topic
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

fn shaped<T: DeserializeOwned>(payload: &Value) -> bool {
    serde_json::from_value::<T>(payload.clone()).is_ok()
}

/// Whether `payload` is what the host topic's schema says.
fn typed(topic: &str, payload: &Value) -> bool {
    match topic {
        "project.opened" | "project.closed" | "project.activated" => {
            shaped::<types::Project>(payload)
        }
        "sprout.focused" | "sprout.hidden" => shaped::<types::EventsSproutPayload>(payload),
        "field.switched" => shaped::<types::EventsFieldPayload>(payload),
        "selection.changed" => shaped::<types::Selection>(payload),
        "fs.changed" => shaped::<types::EventsFsChangedPayload>(payload),
        "fs.rescan" => shaped::<types::EventsFsRescanPayload>(payload),
        "theme.changed" => shaped::<types::EventsThemePayload>(payload),
        "keymap.changed" => shaped::<types::EventsKeymapPayload>(payload),
        "sidecar.restarted" => shaped::<types::EventsSidecarRestartedPayload>(payload),
        _ => false,
    }
}

impl Api {
    pub(super) fn events(
        &self,
        origin: &Origin<'_>,
        method: &str,
        params: &Value,
    ) -> Result<Value, CallError> {
        let topic = text(params, "topic")?;
        if !valid_topic(topic) {
            return Err(invalid(
                "croft-api-events-topic-invalid",
                "A topic is letters, digits and `.`, `-`, `_`.",
            ));
        }
        let key = (origin.field.to_owned(), origin.sprout.to_owned());
        match method {
            "events.subscribe" => {
                self.lock()
                    .subscriptions
                    .entry(key)
                    .or_default()
                    .insert(topic.to_owned());
            }
            "events.unsubscribe" => {
                if let Some(topics) = self.lock().subscriptions.get_mut(&key) {
                    topics.remove(topic);
                }
            }
            _ => {
                // A sprout can't speak for the host or for another sprout.
                if !topic.starts_with(&format!("{}.", origin.sprout)) {
                    return Err(denied(
                        "croft-api-events-publish-namespace",
                        format!(
                            "Topics of {} start with \"{}.\".",
                            origin.sprout, origin.sprout
                        ),
                    ));
                }
                let payload = params
                    .get("payload")
                    .cloned()
                    .ok_or_else(|| invalid("croft-api-call-invalid", "`payload` is missing."))?;
                if payload.to_string().len() > PAYLOAD_LIMIT {
                    return Err(invalid(
                        "croft-api-events-publish-large",
                        "That event is too large.",
                    ));
                }
                self.deliver(origin.field, topic, &payload, Some(origin.sprout));
            }
        }
        Ok(Value::Null)
    }

    /// Hands `topic` to every sprout in `field` that listens to it.
    fn deliver(&self, field: &str, topic: &str, payload: &Value, from: Option<&str>) {
        let listeners: Vec<String> = self
            .lock()
            .subscriptions
            .iter()
            .filter(|((f, _), topics)| f == field && topics.contains(topic))
            .map(|((_, sprout), _)| sprout.clone())
            .collect();
        for sprout in listeners {
            self.notify(Notice::Deliver {
                field: field.to_owned(),
                sprout,
                method: "events.event",
                params: json!({ "topic": topic, "payload": payload }),
                from: from.map(str::to_owned),
            });
        }
    }

    /// The host publishes one of its own topics to the sprouts of `field` that listen.
    ///
    /// # Errors
    ///
    /// `-32602` for a topic the host doesn't have or a payload the schema refuses.
    pub fn publish_host(&self, field: &str, topic: &str, payload: &Value) -> Result<(), CallError> {
        if !HOST_TOPICS.contains(&topic) {
            return Err(invalid(
                "croft-api-events-host-unknownTopic",
                format!("`{topic}` isn't a topic of the host."),
            ));
        }
        if !typed(topic, payload) {
            return Err(invalid(
                "croft-api-events-host-badPayload",
                format!("The payload of `{topic}` breaks the contract."),
            ));
        }
        self.deliver(field, topic, payload, None);
        Ok(())
    }
}
