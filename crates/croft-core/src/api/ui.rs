// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `ui` and `clipboard`: what a sprout asks the host to draw or to hold for it.
//!
//! The core checks and shapes the calls; the host draws. Things that need no answer (a toast,
//! progress, a badge, a status item) leave as [`super::Notice::Ui`]. Things that wait for the
//! user (a pick, an input, a confirmation, the resource menu) go to a [`Presenter`], which
//! answers `None` when the user dismissed it or nobody can be asked. Clipboard calls are
//! logged without their content (ADR-6, ADR-58).

use std::sync::Arc;

use serde_json::{Value, json};

use super::{Api, CallError, Endpoint, Notice, Origin, fail, invalid, text};
use crate::broker::Request;

/// What the host does for a sprout's `ui.*` calls that wait for the user.
pub trait Presenter: Send + Sync + 'static {
    /// Shows `kind` (`quickPick`, `input`, `confirm` or `resourceMenu`) with `params` in a
    /// window that shows `field`, and waits. `None`: dismissed, or nobody to ask.
    fn ask(&self, field: &str, sprout: &str, kind: &'static str, params: &Value) -> Option<Value>;

    /// Whether this sprout's view is the focused, visible one; when it is, the host enters or
    /// leaves full screen and tells the view. `false` refuses the call.
    fn full_screen(&self, field: &str, sprout: &str, on: bool) -> bool;
}

/// The clipboard of the device the user is at. Text only at first.
pub trait Clipboard: Send + Sync + 'static {
    /// # Errors
    ///
    /// The system's words, never the content.
    fn write_text(&self, text: &str) -> Result<(), String>;

    /// # Errors
    ///
    /// The system's words; `Ok(None)` when it holds no text.
    fn read_text(&self) -> Result<Option<String>, String>;
}

/// A clipboard in memory, for tests and the contract host.
#[derive(Default)]
pub struct MemoryClipboard(std::sync::Mutex<Option<String>>);

impl Clipboard for MemoryClipboard {
    fn write_text(&self, text: &str) -> Result<(), String> {
        *self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(text.to_owned());
        Ok(())
    }

    fn read_text(&self) -> Result<Option<String>, String> {
        Ok(self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone())
    }
}

const TEXT: &str = "text/plain";

/// The most tabs a sprout may send, and the longest title (`ui.setTabs`).
const MAX_TABS: usize = 32;
const MAX_TITLE: usize = 64;

/// Checks what `ui.setTabs` sends: at most [`MAX_TABS`] tabs with unique, non-empty ids and titles
/// of at most [`MAX_TITLE`] characters, and an `activeId` that is one of them.
fn tabs_ok(params: &Value) -> Result<(), CallError> {
    let bad = |what: &str| invalid("croft-ui-call-invalid", what.to_owned());
    let tabs = params
        .get("tabs")
        .and_then(Value::as_array)
        .ok_or_else(|| bad("`tabs` is missing."))?;
    if tabs.len() > MAX_TABS {
        return Err(bad("At most 32 tabs."));
    }
    let mut ids = Vec::with_capacity(tabs.len());
    for tab in tabs {
        let id = tab
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty() && id.chars().count() <= 128)
            .ok_or_else(|| bad("Each tab has an `id` of 1 to 128 characters."))?;
        let title = tab
            .get("title")
            .and_then(Value::as_str)
            .ok_or_else(|| bad("Each tab has a `title`."))?;
        if title.chars().count() > MAX_TITLE {
            return Err(bad("A tab's `title` is at most 64 characters."));
        }
        if ids.contains(&id) {
            return Err(bad("Tab ids are unique."));
        }
        ids.push(id);
    }
    if let Some(active) = params.get("activeId")
        && !active.as_str().is_some_and(|a| ids.contains(&a))
    {
        return Err(bad("`activeId` is one of the tabs' ids."));
    }
    Ok(())
}

impl Api {
    /// Who shows what waits for the user; none means everything is dismissed.
    pub fn set_presenter(&self, presenter: Arc<dyn Presenter>) {
        *self
            .presenter
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(presenter);
    }

    /// The clipboard `clipboard.*` uses; none by default (answers `-32004`).
    pub fn set_clipboard(&self, clipboard: Arc<dyn Clipboard>) {
        *self
            .clipboard
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(clipboard);
    }

    fn presenter(&self) -> Option<Arc<dyn Presenter>> {
        self.presenter
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    fn clipboard(&self) -> Option<Arc<dyn Clipboard>> {
        self.clipboard
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    pub(super) fn ui(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        method: &str,
        params: &Value,
    ) -> Result<Value, CallError> {
        let bad = |what: &str| invalid("croft-ui-call-invalid", what.to_owned());
        let str_of = |key: &str| params.get(key).and_then(Value::as_str);
        match method {
            "ui.notify" => {
                if !matches!(
                    str_of("level"),
                    Some("info" | "success" | "warning" | "error")
                ) {
                    return Err(bad("`level` is info, success, warning or error."));
                }
                str_of("message").ok_or_else(|| bad("`message` is missing."))?;
                self.show(origin, "notify", params);
            }
            "ui.progress" => {
                text(params, "id")?;
                str_of("title").ok_or_else(|| bad("`title` is missing."))?;
                if params
                    .get("fraction")
                    .is_some_and(|f| !f.as_f64().is_some_and(|f| (0.0..=1.0).contains(&f)))
                {
                    return Err(bad("`fraction` is between 0 and 1."));
                }
                self.show(origin, "progress", params);
            }
            "ui.badge" => {
                if params.get("count").is_some_and(|c| c.as_u64().is_none()) {
                    return Err(bad("`count` is a whole number, 0 or more."));
                }
                self.show(origin, "badge", params);
            }
            "ui.statusItem" => {
                text(params, "id")?;
                self.show(origin, "statusItem", params);
            }
            "ui.setTabs" => {
                tabs_ok(params)?;
                // Only a sprout that declares `contributes.tabs` has a strip; for another the
                // call is valid and changes nothing.
                if self.declares_tabs(origin) {
                    self.show(origin, "tabs", params);
                }
            }
            "ui.openWindow" => {
                let id = str_of("id").ok_or_else(|| bad("`id` is missing."))?;
                if let Some(p) = params.get("params")
                    && (!p.is_object() || p.to_string().len() > WINDOW_PARAMS_LIMIT)
                {
                    return Err(bad("`params` must be an object of at most 64 KiB."));
                }
                if !self.declares_window(origin, id) {
                    return Err(invalid(
                        "croft-ui-openWindow-undeclared",
                        format!("This sprout has no tool window `{id}` in contributes.windows."),
                    ));
                }
                self.show(origin, "openWindow", params);
            }
            "ui.quickPick" => return self.pick(origin, params),
            "ui.input" => {
                str_of("prompt").ok_or_else(|| bad("`prompt` is missing."))?;
                let answer = self.present(origin, "input", params);
                let value =
                    answer.and_then(|a| a.get("value").and_then(Value::as_str).map(str::to_owned));
                return Ok(json!({ "value": value }));
            }
            "ui.confirm" => {
                str_of("message").ok_or_else(|| bad("`message` is missing."))?;
                let yes = self
                    .present(origin, "confirm", params)
                    .is_some_and(|a| a.get("confirmed").and_then(Value::as_bool) == Some(true));
                return Ok(json!({ "confirmed": yes }));
            }
            "ui.setFullScreen" => {
                let on = params
                    .get("on")
                    .and_then(Value::as_bool)
                    .ok_or_else(|| bad("`on` is missing."))?;
                // Only a view can be focused and visible (FR-40).
                let may = origin.endpoint == Endpoint::View
                    && self
                        .presenter()
                        .is_some_and(|p| p.full_screen(origin.field, origin.sprout, on));
                if !may {
                    return Err(super::denied(
                        "croft-ui-fullScreen-refused",
                        "Only the focused, visible view can use full screen.",
                    ));
                }
            }
            "ui.resourceMenu" => return self.resource_menu(origin, permissions, params),
            _ => return Err(super::not_served(method)),
        }
        Ok(Value::Null)
    }

    fn show(&self, origin: &Origin<'_>, kind: &'static str, params: &Value) {
        self.notify(Notice::Ui {
            field: origin.field.to_owned(),
            sprout: origin.sprout.to_owned(),
            kind,
            params: params.clone(),
        });
    }

    fn present(&self, origin: &Origin<'_>, kind: &'static str, params: &Value) -> Option<Value> {
        self.presenter()?
            .ask(origin.field, origin.sprout, kind, params)
    }

    fn pick(&self, origin: &Origin<'_>, params: &Value) -> Result<Value, CallError> {
        let items = params
            .get("items")
            .and_then(Value::as_array)
            .ok_or_else(|| invalid("croft-ui-call-invalid", "`items` is missing."))?;
        let known: Vec<&str> = items
            .iter()
            .filter_map(|i| i.get("id").and_then(Value::as_str))
            .collect();
        let multiple = params.get("multiple").and_then(Value::as_bool) == Some(true);
        let ids = self.present(origin, "quickPick", params).and_then(|a| {
            let ids = a.get("ids")?.as_array()?;
            // The shell can only choose what was offered.
            let ids: Vec<String> = ids
                .iter()
                .filter_map(Value::as_str)
                .filter(|id| known.contains(id))
                .map(str::to_owned)
                .collect();
            (multiple || ids.len() == 1).then_some(ids)
        });
        Ok(json!({ "ids": ids }))
    }

    fn resource_menu(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        params: &Value,
    ) -> Result<Value, CallError> {
        let bad = |what: &str| invalid("croft-ui-call-invalid", what.to_owned());
        let uris: Vec<&str> = params
            .get("uris")
            .and_then(Value::as_array)
            .map(|u| u.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        if uris.is_empty() {
            return Err(bad("`uris` is missing."));
        }
        let at = params.get("at").ok_or_else(|| bad("`at` is missing."))?;
        if at.get("x").and_then(Value::as_f64).is_none()
            || at.get("y").and_then(Value::as_f64).is_none()
        {
            return Err(bad("`at` needs x and y."));
        }
        let items = params
            .get("items")
            .and_then(Value::as_array)
            .ok_or_else(|| bad("`items` is missing."))?;
        // The menu names only addresses the sprout may reach: a bad one fails before it's drawn.
        let mut paths = Vec::new();
        for uri in &uris {
            paths.push(self.menu_path(origin, permissions, uri)?);
        }
        let Some(answer) = self.present(origin, "resourceMenu", params) else {
            return Ok(json!({}));
        };
        if let Some(chosen) = answer.get("chosen").and_then(Value::as_str) {
            let live = items.iter().any(|i| {
                i.get("id").and_then(Value::as_str) == Some(chosen)
                    && i.get("disabled").and_then(Value::as_bool) != Some(true)
            });
            return Ok(if live {
                json!({ "chosen": chosen })
            } else {
                json!({})
            });
        }
        // A standard item runs here, in the host, on the user's click (ADR-67).
        match answer.get("standard").and_then(Value::as_str) {
            Some("reveal") => {
                if let Some(path) = paths.first() {
                    self.desktop()
                        .reveal(path)
                        .map_err(|e| super::fs::io_error(&e))?;
                }
            }
            Some("copyPath") => {
                let lines: Vec<String> = paths
                    .iter()
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect();
                if let Some(clipboard) = self.clipboard() {
                    clipboard.write_text(&lines.join("\n")).map_err(|_| {
                        fail(
                            -32603,
                            "croft-clipboard-call-failed",
                            "The clipboard didn't take it.",
                        )
                    })?;
                }
            }
            _ => {}
        }
        Ok(json!({}))
    }

    pub(super) fn clipboard_call(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        method: &str,
        params: &Value,
    ) -> Result<Value, CallError> {
        let write = method == "clipboard.write";
        self.allow(
            origin,
            permissions,
            &if write {
                Request::ClipboardWrite
            } else {
                Request::ClipboardRead
            },
        )?;
        let unavailable = |what: &str| {
            fail(
                -32004,
                "croft-clipboard-call-unavailable",
                format!("The clipboard can't hold {what}."),
            )
        };
        let clipboard = self
            .clipboard()
            .ok_or_else(|| unavailable("anything here"))?;
        let failed = |_| {
            fail(
                -32603,
                "croft-clipboard-call-failed",
                "The clipboard didn't answer.",
            )
        };
        if write {
            let items = params
                .get("items")
                .and_then(Value::as_array)
                .filter(|i| !i.is_empty())
                .ok_or_else(|| invalid("croft-clipboard-call-invalid", "`items` is missing."))?;
            let mut parts = Vec::new();
            for item in items {
                if item.get("type").and_then(Value::as_str) != Some(TEXT) {
                    return Err(unavailable("that type"));
                }
                parts.push(item.get("data").and_then(Value::as_str).ok_or_else(|| {
                    invalid("croft-clipboard-call-invalid", "`data` is missing.")
                })?);
            }
            clipboard.write_text(&parts.join("\n")).map_err(failed)?;
            Ok(Value::Null)
        } else {
            let types: Vec<&str> = params
                .get("types")
                .and_then(Value::as_array)
                .filter(|t| !t.is_empty())
                .ok_or_else(|| invalid("croft-clipboard-call-invalid", "`types` is missing."))?
                .iter()
                .filter_map(Value::as_str)
                .collect();
            if !types.contains(&TEXT) {
                return Err(unavailable("that type"));
            }
            let held = clipboard.read_text().map_err(failed)?;
            let items: Vec<Value> = held
                .into_iter()
                .map(|data| json!({ "type": TEXT, "data": data }))
                .collect();
            Ok(json!({ "items": items }))
        }
    }
}

/// The most JSON a tool window's start params may be (bytes).
const WINDOW_PARAMS_LIMIT: usize = 64 * 1024;

impl Api {
    /// Whether the calling sprout declares the tool window `id` in `[[contributes.windows]]`.
    fn declares_window(&self, origin: &Origin<'_>, id: &str) -> bool {
        crate::sprouts::Sprouts::new(self.paths.clone())
            .contributions(origin.field, origin.sprout)
            .ok()
            .and_then(|c| {
                c.get("windows").and_then(Value::as_array).map(|list| {
                    list.iter()
                        .any(|w| w.get("id").and_then(Value::as_str) == Some(id))
                })
            })
            .unwrap_or(false)
    }

    /// The host tells a sprout about its tool window: `params` (opened, or opened again) or
    /// `closed` (`ui.windowParams`, `ui.windowClosed`).
    ///
    /// # Errors
    ///
    /// `-32602` when `kind` is neither.
    pub fn window_event(
        &self,
        field: &str,
        sprout: &str,
        kind: &str,
        id: &str,
        params: Option<Value>,
    ) -> Result<(), CallError> {
        let (method, body) = match kind {
            "params" => (
                "ui.windowParams",
                json!({ "id": id, "params": params.unwrap_or_else(|| json!({})) }),
            ),
            "closed" => ("ui.windowClosed", json!({ "id": id })),
            _ => {
                return Err(invalid(
                    "croft-ui-windowEvent-invalid",
                    "A window event is params or closed.".to_owned(),
                ));
            }
        };
        self.notify(Notice::Deliver {
            field: field.to_owned(),
            sprout: sprout.to_owned(),
            method,
            params: body,
            from: None,
        });
        Ok(())
    }

    /// Whether the calling sprout declares `[[contributes.tabs]]` in this field.
    fn declares_tabs(&self, origin: &Origin<'_>) -> bool {
        crate::sprouts::Sprouts::new(self.paths.clone())
            .contributions(origin.field, origin.sprout)
            .ok()
            .and_then(|c| {
                c.get("tabs")
                    .and_then(Value::as_array)
                    .map(|t| !t.is_empty())
            })
            .unwrap_or(false)
    }

    /// The user did something in a sprout's tab strip: the sprout is told (`ui.tabActivated`,
    /// `ui.tabClosed`, `ui.tabRequested`). Anything else is refused.
    ///
    /// The user pressed Shift twice while the focus was outside the sprout's views: the sprout is
    /// told (`ui.doubleShift`).
    pub fn double_shift(&self, field: &str, sprout: &str) {
        self.notify(Notice::Deliver {
            field: field.to_owned(),
            sprout: sprout.to_owned(),
            method: "ui.doubleShift",
            params: json!({}),
            from: None,
        });
    }

    /// # Errors
    ///
    /// `-32602` when `kind` isn't one of `activated`, `closed` or `requested`, or `id` is missing.
    pub fn tab_event(
        &self,
        field: &str,
        sprout: &str,
        kind: &str,
        id: Option<&str>,
    ) -> Result<(), CallError> {
        let (method, params) = match (kind, id) {
            ("activated", Some(id)) => ("ui.tabActivated", json!({ "id": id })),
            ("closed", Some(id)) => ("ui.tabClosed", json!({ "id": id })),
            ("requested", _) => ("ui.tabRequested", json!({})),
            _ => {
                return Err(invalid(
                    "croft-ui-tabEvent-invalid",
                    "A tab event is activated or closed (with an id), or requested.".to_owned(),
                ));
            }
        };
        self.notify(Notice::Deliver {
            field: field.to_owned(),
            sprout: sprout.to_owned(),
            method,
            params,
            from: None,
        });
        Ok(())
    }
}
