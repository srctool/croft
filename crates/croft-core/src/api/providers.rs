// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `providers.call` and `providers.available` (FR-44, ADR-7): a sprout uses another sprout's
//! capability through an interface the host knows, never directly. The caller must list the
//! interface under `requires` or `recommends`, the provider under `provides`; the host forwards
//! the call to the provider, which answers it with its own permissions.

use std::sync::Arc;

use serde_json::{Value, json};

use super::{Api, CallError, Origin, denied, fail, invalid, text};
use crate::providers::{self, Provider as Found};
use crate::sprouts::Sprouts;

/// The most a call or its answer may carry.
const LIMIT: usize = 1024 * 1024;

/// Reaches the provider: the host sends `providers.call` (the same `{ interface, method, params }`
/// the caller made) to the provider's sidecar and returns its answer.
pub trait Provider: Send + Sync + 'static {
    /// # Errors
    ///
    /// The provider's own error; `-32004` when it can't be reached.
    fn invoke(&self, field: &str, provider: &str, call: &Value) -> Result<Value, CallError>;
}

impl Api {
    /// Who carries a call to the sprout that provides the interface.
    pub fn set_provider(&self, provider: Arc<dyn Provider>) {
        *self
            .provider
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(provider);
    }

    /// The providers of `interface` the caller may use: refused when the caller never declared it.
    fn usable(&self, origin: &Origin<'_>, interface: &str) -> Result<Vec<Found>, CallError> {
        let sprouts = Sprouts::new(self.paths.clone());
        let allowed = sprouts
            .get(origin.sprout)
            .and_then(|s| sprouts.manifest(&s))
            .is_ok_and(|manifest| providers::may_use(&manifest, interface));
        if !allowed {
            return Err(denied(
                "croft-providers-call-undeclared",
                "This sprout doesn't list that interface under requires or recommends.",
            ));
        }
        let mut found =
            providers::providers_of(&sprouts, origin.field, interface).map_err(|_| {
                fail(
                    -32603,
                    "croft-providers-call-io",
                    "Croft couldn't list the providers.",
                )
            })?;
        found.retain(|p| p.sprout != origin.sprout);
        Ok(found)
    }

    /// `providers.extensions`: the enabled extensions of an interface the caller itself provides.
    fn extensions(&self, origin: &Origin<'_>, params: &Value) -> Result<Value, CallError> {
        let interface = text(params, "interface")?;
        let sprouts = Sprouts::new(self.paths.clone());
        let list = |_| {
            fail(
                -32603,
                "croft-providers-extensions-io",
                "Croft couldn't list the extensions.",
            )
        };
        let mine = providers::providers_of(&sprouts, origin.field, interface).map_err(list)?;
        if !mine.iter().any(|p| p.sprout == origin.sprout) {
            return Err(denied(
                "croft-providers-extensions-notProvider",
                "Only a sprout that provides an interface can list its extensions.",
            ));
        }
        let found = providers::extensions_of(&sprouts, origin.field, interface).map_err(list)?;
        let sidecar = origin.endpoint == super::Endpoint::Sidecar;
        let extensions: Vec<Value> = found
            .into_iter()
            .map(|e| {
                let mut entry = json!({ "id": e.id, "version": e.version, "manifest": e.manifest });
                if sidecar {
                    entry["dir"] = json!(e.dir.display().to_string());
                }
                entry
            })
            .collect();
        Ok(json!({ "extensions": extensions }))
    }

    pub(super) fn providers(
        &self,
        origin: &Origin<'_>,
        method: &str,
        params: &Value,
    ) -> Result<Value, CallError> {
        if method == "providers.extensions" {
            return self.extensions(origin, params);
        }
        let interface = text(params, "interface")?;
        let found = self.usable(origin, interface)?;
        if method == "providers.available" {
            return Ok(match found.first() {
                Some(provider) => json!({ "available": true, "version": provider.version() }),
                None => json!({ "available": false }),
            });
        }
        let method_name = text(params, "method")?;
        let mut call = json!({ "interface": interface, "method": method_name });
        if let Some(extra) = params.get("params") {
            call["params"] = extra.clone();
        }
        if call.to_string().len() > LIMIT {
            return Err(invalid(
                "croft-providers-call-tooBig",
                "That call is too big.",
            ));
        }
        let delivery = self
            .provider
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        let unavailable = || {
            fail(
                -32004,
                "croft-providers-call-unavailable",
                "No sprout provides that interface here.",
            )
        };
        let Some(delivery) = delivery else {
            return Err(unavailable());
        };
        // The first provider that can be reached answers; one that can't is skipped.
        for provider in &found {
            match delivery.invoke(origin.field, &provider.sprout, &call) {
                Err(e) if e.code == -32004 => {}
                Ok(value) if value.to_string().len() > LIMIT => {
                    return Err(fail(
                        -32603,
                        "croft-providers-call-tooBig",
                        "The provider's answer is too big.",
                    ));
                }
                other => return other,
            }
        }
        Err(unavailable())
    }
}
