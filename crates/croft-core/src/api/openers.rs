// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `openers.open` (FR-43, ADR-67): a resource goes to the sprout that is its opener, to the OS's
//! default app, or to a picker. Every way ends in [`Handoff`] for a sprout, which gives the
//! receiving sprout access to exactly the handed addresses for the session.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value, json};

use super::{Api, CallError, Endpoint, Origin, fail, invalid, missing};
use crate::address::Address;
use crate::broker::Request;
use crate::resources::{self, Candidate, Defaults};
use crate::sprouts::Sprouts;

/// Tells the sprout chosen as opener to show a resource: the host activates and focuses it,
/// holds the request until the sprout is initialized and sends it to the opener's view.
pub trait Handoff: Send + Sync + 'static {
    /// `params` are those of `openers.handle`. `Ok(false)`, an error or a timeout makes the
    /// caller try the next opener.
    ///
    /// # Errors
    ///
    /// When the sprout can't be reached.
    fn handle(&self, field: &str, sprout: &str, params: &Value) -> Result<bool, CallError>;
}

/// The host's Open With picker: shows `choices` (id, label) and answers the one the user chose.
pub trait Picker: Send + Sync + 'static {
    fn pick(&self, field: &str, title: &str, choices: &[(String, String)]) -> Option<String>;
}

/// The id of the picker's choice that means the OS's default app.
const DEFAULT_APP: &str = "croft:default-app";

impl Api {
    /// Who delivers `openers.handle` to a sprout.
    pub fn set_handoff(&self, handoff: Arc<dyn Handoff>) {
        *self
            .handoff
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(handoff);
    }

    /// Who shows the Open With picker; without one a choice can't be asked.
    pub fn set_picker(&self, picker: Arc<dyn Picker>) {
        *self
            .picker
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(picker);
    }

    /// Whether `origin`'s sprout was handed every address that `params` names (`uri`, `from`,
    /// `to`), for writing too when `write` is set.
    pub(crate) fn handed(&self, origin: &Origin<'_>, params: &Value, write: bool) -> bool {
        let named: Vec<&str> = ["uri", "from", "to"]
            .iter()
            .filter_map(|key| params.get(*key).and_then(Value::as_str))
            .collect();
        let state = self.lock();
        let Some(handed) = state
            .handed
            .get(&(origin.field.to_owned(), origin.sprout.to_owned()))
        else {
            return false;
        };
        !named.is_empty()
            && named
                .iter()
                .all(|uri| handed.get(*uri).is_some_and(|edit| *edit || !write))
    }

    fn handed_forget(&self, field: &str, sprout: &str) {
        self.lock()
            .handed
            .remove(&(field.to_owned(), sprout.to_owned()));
    }

    pub(super) fn openers(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        params: &Value,
    ) -> Result<Value, CallError> {
        let uris: Vec<&str> = match params.get("uri") {
            Some(Value::String(uri)) => vec![uri],
            _ => return Err(invalid("croft-openers-open-invalid", "`uri` is missing.")),
        };
        let target = params
            .get("target")
            .and_then(Value::as_str)
            .unwrap_or("sprout");
        let prefer = params.get("preferSprout").and_then(Value::as_str);
        let (address, path) = self.resource(origin, uris[0])?;
        let name = Path::new(address.path())
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_owned();
        match target {
            "sprout" => self.open_with_sprout(origin, &address, &name, prefer, true),
            "system" => self.open_with_system(origin, permissions, &name, &path),
            "ask" => self.open_asking(origin, permissions, &address, &name, &path),
            _ => Err(invalid(
                "croft-openers-open-invalid",
                "`target` is sprout, system or ask.",
            )),
        }
    }

    /// The address and its real path: local, in a project open in this window, and there.
    fn resource(&self, origin: &Origin<'_>, uri: &str) -> Result<(Address, PathBuf), CallError> {
        let outside = || {
            super::denied(
                "croft-openers-open-outside",
                "That address isn't in a project of this window.",
            )
        };
        let address: Address = uri.parse().map_err(|_| outside())?;
        if !address.is_local() {
            // A resource on another device opens from a local copy once remote projects exist (ADR-58).
            return Err(fail(
                -32004,
                "croft-openers-open-notLocal",
                "That address is on another device.",
            ));
        }
        let project = origin
            .open
            .iter()
            .find(|p| p.id == address.project())
            .ok_or_else(outside)?;
        let root = std::fs::canonicalize(&project.root).map_err(|_| outside())?;
        let real = std::fs::canonicalize(root.join(address.path()))
            .map_err(|_| missing("croft-openers-open-notFound", "No such file."))?;
        if !real.starts_with(&root) {
            return Err(outside());
        }
        Ok((address, real))
    }

    /// The openers of the sprouts on in the field, in the order to try them.
    fn candidates(
        &self,
        field: &str,
        name: &str,
        prefer: Option<&str>,
    ) -> (Vec<Candidate>, Option<String>) {
        let sprouts = Sprouts::new(self.paths.clone());
        let mut found = Vec::new();
        for enabled in sprouts.enabled_in(field).unwrap_or_default() {
            if let Ok(contributions) = sprouts.contributions(field, &enabled.id)
                && let Some(openers) = contributions.get("openers")
            {
                found.extend(resources::matching(&enabled.id, openers, name));
            }
        }
        let default = resources::kind_of(name)
            .and_then(|kind| Defaults::new(self.paths.data()).get(field, &kind));
        resources::order(&mut found, prefer, default.as_deref());
        (found, default)
    }

    fn open_with_sprout(
        &self,
        origin: &Origin<'_>,
        address: &Address,
        name: &str,
        prefer: Option<&str>,
        may_ask: bool,
    ) -> Result<Value, CallError> {
        let (mut found, default) = self.candidates(origin.field, name, prefer);
        // With no picker to ask, the sorted order decides (it never depends on listing order).
        if may_ask
            && self.picker().is_some()
            && resources::is_tie(&found, prefer, default.as_deref())
        {
            // Two sprouts open it equally well: the user says which, once (FR-43).
            let choices: Vec<(String, String)> = found
                .iter()
                .map(|c| (c.sprout.clone(), self.title_of(&c.sprout)))
                .collect();
            let chosen = self
                .picker()
                .and_then(|p| p.pick(origin.field, "Open with", &choices));
            let Some(chosen) = chosen else {
                return Ok(json!({ "opened": false }));
            };
            if let Some(kind) = resources::kind_of(name) {
                let _ = Defaults::new(self.paths.data()).set(origin.field, &kind, &chosen);
            }
            resources::order(&mut found, prefer, Some(&chosen));
        }
        self.hand_off(origin, address, &found, "open")
    }

    fn title_of(&self, sprout: &str) -> String {
        Sprouts::new(self.paths.clone())
            .get(sprout)
            .map_or_else(|_| sprout.to_owned(), |s| s.name)
    }

    /// Tries the openers in order; the first that handles it gets the access.
    fn hand_off(
        &self,
        origin: &Origin<'_>,
        address: &Address,
        found: &[Candidate],
        reason: &str,
    ) -> Result<Value, CallError> {
        // The opener gets the address as written, query and all; what it may read is the file the
        // path names, so the grant is keyed on the address without the query.
        let uri = address.to_string();
        let granted = address.without_query().to_string();
        let handoff = self
            .handoff
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        let Some(handoff) = handoff else {
            return Ok(json!({ "opened": false }));
        };
        for candidate in found {
            let key = (origin.field.to_owned(), candidate.sprout.clone());
            // Access first: the view reads the file as it starts up. Taken back if it declines.
            let before = self
                .lock()
                .handed
                .get(&key)
                .and_then(|m| m.get(&granted))
                .copied();
            self.lock()
                .handed
                .entry(key.clone())
                .or_default()
                .insert(granted.clone(), before.unwrap_or(false) || candidate.edit);
            let mut handle =
                json!({ "uris": [uri], "openerId": candidate.opener, "reason": reason });
            if let Some(view) = &candidate.view {
                handle["viewId"] = json!(view);
            }
            if handoff
                .handle(origin.field, &candidate.sprout, &handle)
                .unwrap_or(false)
            {
                return Ok(json!({ "opened": true, "sproutId": candidate.sprout }));
            }
            let mut state = self.lock();
            if let Some(map) = state.handed.get_mut(&key) {
                match before {
                    Some(edit) => map.insert(granted.clone(), edit),
                    None => map.remove(&granted),
                };
            }
        }
        Ok(json!({ "opened": false }))
    }

    fn open_with_system(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        name: &str,
        path: &Path,
    ) -> Result<Value, CallError> {
        if origin.endpoint == Endpoint::Sidecar && origin.project.is_none() {
            return Err(super::denied(
                "croft-openers-open-denied",
                "No project is open.",
            ));
        }
        let executable = is_executable(path);
        self.allow(
            origin,
            permissions,
            &Request::SystemOpen {
                name: name.to_owned(),
                executable,
            },
        )?;
        self.desktop().open(path).map_err(|_| {
            fail(
                -32603,
                "croft-openers-open-failed",
                "The OS couldn't open it.",
            )
        })?;
        Ok(json!({ "opened": true }))
    }

    /// The host's Open With picker: the sprouts that open it, then the default app.
    fn open_asking(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        address: &Address,
        name: &str,
        path: &Path,
    ) -> Result<Value, CallError> {
        let (found, _) = self.candidates(origin.field, name, None);
        let mut choices: Vec<(String, String)> = Vec::new();
        for candidate in &found {
            if !choices.iter().any(|(id, _)| *id == candidate.sprout) {
                choices.push((candidate.sprout.clone(), self.title_of(&candidate.sprout)));
            }
        }
        choices.push((DEFAULT_APP.to_owned(), "Default app".to_owned()));
        let Some(chosen) = self
            .picker()
            .and_then(|p| p.pick(origin.field, "Open with", &choices))
        else {
            return Ok(json!({ "opened": false }));
        };
        if chosen == DEFAULT_APP {
            // A click in the host's own picker is consent for the app to start, but code that
            // runs asks again (ADR-67), so the broker still decides.
            return self.open_with_system(origin, permissions, name, path);
        }
        let mine: Vec<Candidate> = found.into_iter().filter(|c| c.sprout == chosen).collect();
        self.hand_off(origin, address, &mine, "open")
    }

    fn picker(&self) -> Option<Arc<dyn Picker>> {
        self.picker
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    pub(super) fn openers_forget(&self, field: &str, sprout: &str) {
        self.handed_forget(field, sprout);
    }
}

/// The executable bit on Unix; Windows has none, and the broker also goes by the name.
fn is_executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path).is_ok_and(|m| m.permissions().mode() & 0o111 != 0 && m.is_file())
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        false
    }
}
