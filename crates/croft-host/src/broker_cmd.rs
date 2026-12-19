// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The permission broker's typed commands and event (FR-41, FR-42; H18, Settings › Permissions).
//! The rules are `croft_core::broker`; this file shows the prompt in the calling window and
//! waits for its answer.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use croft_core::broker::{Answer, Broker, BrokerError, Check, Context, Denial, Reason, Request};
use croft_core::manage;
use croft_core::paths::Paths;
use croft_core::sprouts::Sprouts;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Manager, State, WebviewWindow};
use tauri_specta::Event as _;

use crate::fields_cmd::CommandError;
use crate::install_cmd::InstallState;
use crate::projects_cmd::ProjectsState;

pub struct BrokerState {
    pub broker: Arc<Broker>,
    /// The window each waiting prompt is shown in.
    asked: Mutex<HashMap<u32, String>>,
}

impl BrokerState {
    pub fn new(paths: Paths) -> Self {
        Self {
            broker: Arc::new(Broker::new(paths)),
            asked: Mutex::default(),
        }
    }

    fn asked(&self) -> std::sync::MutexGuard<'_, HashMap<u32, String>> {
        self.asked.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl From<BrokerError> for CommandError {
    fn from(e: BrokerError) -> Self {
        Self {
            code: e.code().to_string(),
            message: e.to_string(),
        }
    }
}

/// A window that closes takes its questions with it: the waiting calls are refused.
pub fn window_closed(app: &AppHandle, window: &str) {
    let Some(state) = app.try_state::<BrokerState>() else {
        return;
    };
    state.asked().retain(|id, asked| {
        let gone = asked == window;
        if gone {
            state.broker.cancel(*id);
        }
        !gone
    });
}

/// A question for the window labelled `window` (H18).
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct PermissionAsked {
    pub window: String,
    pub id: u32,
    /// The sprout's name.
    pub sprout: String,
    pub permission: String,
    pub subject: Option<String>,
    pub once_only: bool,
}

/// Shows the questions of API calls that wait for the user (`process`, `terminal`, `http`) in a
/// window that shows the field the call is about.
pub struct HostAsker(pub AppHandle);

impl croft_core::api::Asker for HostAsker {
    fn ask(&self, field: &str, prompt: croft_core::broker::Prompt) {
        let app = &self.0;
        let window = app
            .try_state::<crate::fields_cmd::AppState>()
            .and_then(|state| {
                state
                    .workspace
                    .lock()
                    .ok()
                    .and_then(|w| w.windows.windows_of(field).into_iter().next())
            });
        let (Some(state), Some(window)) = (app.try_state::<BrokerState>(), window) else {
            // No window shows the field: nobody can answer.
            if let Some(state) = app.try_state::<BrokerState>() {
                state.broker.cancel(prompt.id);
            }
            return;
        };
        show(app, &state, &window, prompt);
    }
}

/// Puts a question in a window.
fn show(app: &AppHandle, state: &BrokerState, window: &str, prompt: croft_core::broker::Prompt) {
    let name = app
        .try_state::<InstallState>()
        .and_then(|install| Sprouts::new(install.0.clone()).get(&prompt.sprout).ok())
        .map_or_else(|| prompt.sprout.clone(), |sprout| sprout.name);
    state.asked().insert(prompt.id, window.to_owned());
    let id = prompt.id;
    let asked = PermissionAsked {
        window: window.to_owned(),
        id,
        sprout: name,
        permission: prompt.permission.to_owned(),
        subject: prompt.subject,
        once_only: prompt.once_only,
    };
    if let Err(e) = asked.emit(app) {
        tracing::warn!("couldn't ask for a permission: {e}");
        state.broker.cancel(id);
    }
}

/// Checks a call, asking the user in `window` when the rules say to. Every API method that can
/// prompt goes through here.
pub async fn ensure(
    app: &AppHandle,
    window: &str,
    context: Context<'_>,
    request: Request,
) -> Result<(), Denial> {
    let state = app.state::<BrokerState>();
    let (prompt, reply) = match state.broker.check(&context, &request) {
        Check::Allowed => return Ok(()),
        Check::Denied(denial) => return Err(denial),
        Check::Waiting { prompt, reply } => (prompt, reply),
    };
    show(app, &state, window, prompt);
    reply.await.unwrap_or_else(|_| {
        Err(Denial {
            reason: Reason::Refused,
            message: "You didn't allow that.".into(),
        })
    })
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum AnswerDto {
    Once,
    Session,
    Always,
    No,
}

#[tauri::command]
#[specta::specta]
pub fn permissions_answer(
    state: State<'_, BrokerState>,
    id: u32,
    answer: AnswerDto,
) -> Result<(), CommandError> {
    state.asked().remove(&id);
    let answer = match answer {
        AnswerDto::Once => Answer::Once,
        AnswerDto::Session => Answer::Session,
        AnswerDto::Always => Answer::Always,
        AnswerDto::No => Answer::No,
    };
    state.broker.answer(id, answer)?;
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct GrantDto {
    pub sprout: String,
    pub project: String,
    /// What `permissions_revoke` takes back.
    pub what: String,
    pub words: String,
    /// Given in the project on screen.
    pub here: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct AllowedDto {
    pub id: String,
    pub name: String,
    pub permissions: Vec<String>,
    pub grants: Vec<GrantDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct PermissionsDto {
    /// Whether the project on screen is trusted; `null` without one.
    pub trusted: Option<bool>,
    pub sprouts: Vec<AllowedDto>,
}

/// The open project's id, checked against what this window has open.
fn open_here(
    window: &WebviewWindow,
    projects: &ProjectsState,
    project: Option<&str>,
) -> Result<Option<String>, CommandError> {
    Ok(match project {
        Some(id) => projects.open_project(window.label(), id)?.map(|p| p.id),
        None => None,
    })
}

/// Async: it reads every sprout of the field.
#[tauri::command]
#[specta::specta]
pub async fn permissions_page(
    window: WebviewWindow,
    install: State<'_, InstallState>,
    projects: State<'_, ProjectsState>,
    state: State<'_, BrokerState>,
    field: String,
    project: Option<String>,
) -> Result<PermissionsDto, CommandError> {
    let project = open_here(&window, &projects, project.as_deref())?;
    let grants = state.broker.grants()?;
    let sprouts = manage::allowed(&install.0, &field)?
        .into_iter()
        .map(|sprout| AllowedDto {
            grants: grants
                .iter()
                .filter(|grant| grant.sprout == sprout.id)
                .map(|grant| GrantDto {
                    sprout: grant.sprout.clone(),
                    project: grant.project.clone(),
                    what: grant.what.clone(),
                    words: manage::grant_words(&grant.what),
                    here: project.as_deref() == Some(grant.project.as_str()),
                })
                .collect(),
            id: sprout.id,
            name: sprout.name,
            permissions: sprout.permissions,
        })
        .collect();
    Ok(PermissionsDto {
        trusted: project.map(|id| state.broker.is_trusted(&id)),
        sprouts,
    })
}

/// The user trusts, or stops trusting, a folder that is open in this window.
#[tauri::command]
#[specta::specta]
pub fn permissions_trust(
    window: WebviewWindow,
    projects: State<'_, ProjectsState>,
    state: State<'_, BrokerState>,
    project: String,
    trusted: bool,
) -> Result<(), CommandError> {
    if let Some(id) = open_here(&window, &projects, Some(&project))? {
        state.broker.set_trusted(&id, trusted)?;
    }
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn permissions_revoke(
    state: State<'_, BrokerState>,
    sprout: String,
    project: String,
    what: String,
) -> Result<(), CommandError> {
    state.broker.revoke(&sprout, &project, &what)?;
    Ok(())
}
