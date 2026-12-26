// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The MCP server in the app and the Agents page (L2-7, FR-45, ADR-28). The server is
//! `croft_core::mcp`; here it listens on the local socket with the per-user token from the
//! keychain, runs a tool in its sprout's sidecar, and the typed commands let the shell list agents,
//! allow or block them and read the activity log.

use std::sync::Arc;

use croft_core::api::Keychain;
use croft_core::mcp::{
    self, Activity, AgentState, Agents, Caller, Failure, Host, Kind, Server, Tool,
};
use croft_core::paths::Paths;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use specta::Type;
use tauri::{AppHandle, Manager, State};

use crate::fields_cmd::{AppState, CommandError};
use crate::install_cmd::InstallState;
use crate::sidecar_cmd::SidecarState;

/// What the server needs of the app.
pub struct HostSide(pub AppHandle);

impl Host for HostSide {
    fn field(&self) -> Option<String> {
        let state = self.0.try_state::<AppState>()?;
        let workspace = state.workspace.lock().ok()?;
        workspace
            .windows
            .active_fields()
            .into_iter()
            .next()
            .map(str::to_owned)
    }

    fn call(
        &self,
        field: &str,
        tool: &Tool,
        input: &Value,
        caller: &Caller,
    ) -> Result<Value, Failure> {
        let unreachable = || Failure {
            code: -32004,
            message: "The sprout can't be reached.".into(),
        };
        let sidecars = self.0.try_state::<SidecarState>().ok_or_else(unreachable)?;
        // The router runs on a blocking thread, so waiting here doesn't hold up the runtime. The
        // sprout answers under its own permissions: the broker checks what it does next.
        tauri::async_runtime::block_on(sidecars.call(
            field,
            &tool.sprout,
            None,
            &json!({
                "method": "mcp.call",
                "params": { "tool": tool.name, "input": input, "caller": caller.to_json() }
            }),
        ))
        .map_err(|e| Failure {
            code: i32::try_from(e.code.code()).unwrap_or(-32603),
            message: e.message.clone(),
        })
    }

    /// There is no prompt for it yet: an `act` tool runs only for an agent the user turned `act`
    /// on for in Settings › Agents.
    fn approve(&self, _field: &str, _agent: &str, _tool: &Tool) -> bool {
        false
    }

    /// The window-driving tools, only in an automation run (`CROFT_AUTOMATION=1`).
    fn host_tools(&self) -> Vec<Tool> {
        if crate::automation::enabled() {
            crate::automation::tools()
        } else {
            Vec::new()
        }
    }

    fn host_call(&self, _field: &str, tool: &Tool, input: &Value) -> Result<Value, Failure> {
        if !crate::automation::enabled() {
            return Err(Failure {
                code: -32004,
                message: format!("{} isn't served here.", tool.exposed),
            });
        }
        crate::automation::call(&self.0, tool, input)
    }
}

/// Starts listening. A failure is logged and leaves the app running without agents.
pub fn start(app: &AppHandle, paths: &Paths) {
    app.manage(McpState::default());
    let token = match mcp::token(&Keychain) {
        Ok(token) => token,
        Err(e) => {
            tracing::warn!("the MCP server isn't started: {e}");
            return;
        }
    };
    let server = Server::new(paths.clone(), HostSide(app.clone()));
    if let Err(e) = listen(&server, paths, token) {
        tracing::warn!("the MCP socket couldn't be made: {e}");
        return;
    }
    if let Some(state) = app.try_state::<McpState>()
        && let Ok(mut slot) = state.server.lock()
    {
        *slot = Some(server);
    }
}

/// A Unix socket only this user may open.
#[cfg(unix)]
fn listen(server: &Arc<Server<HostSide>>, paths: &Paths, token: String) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let path = mcp::socket_path(paths);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // A socket left by a crash would refuse the bind.
    let _ = std::fs::remove_file(&path);
    let listener = {
        let _guard = tauri::async_runtime::handle().inner().enter();
        tokio::net::UnixListener::bind(&path)?
    };
    // Only this user may connect, whatever the token says.
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
    tauri::async_runtime::spawn(Arc::clone(server).serve(listener, token));
    Ok(())
}

/// A named pipe, refused to other computers. The token keeps other users on this one out.
#[cfg(windows)]
fn listen(server: &Arc<Server<HostSide>>, paths: &Paths, token: String) -> std::io::Result<()> {
    let name = mcp::pipe_name(paths);
    let first = {
        let _guard = tauri::async_runtime::handle().inner().enter();
        mcp::bind_pipe(&name)?
    };
    tauri::async_runtime::spawn(Arc::clone(server).serve_pipe(first, name, token));
    Ok(())
}

/// The running server, if there is one: without the keychain or the socket the app still runs.
#[derive(Default)]
pub struct McpState {
    server: std::sync::Mutex<Option<Arc<Server<HostSide>>>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct AgentDto {
    pub name: String,
    /// `pending`, `allowed` or `blocked`.
    pub state: String,
    /// Its `act` tools run without asking.
    pub act: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ToolDto {
    /// What the agent sees.
    pub name: String,
    pub title: String,
    pub sprout_name: String,
    /// `read` or `act`.
    pub kind: String,
    pub on: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ActivityDto {
    pub time: f64,
    pub agent: String,
    pub tool: String,
    pub result: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct AgentsPage {
    pub agents: Vec<AgentDto>,
    pub tools: Vec<ToolDto>,
    /// Newest first.
    pub activity: Vec<ActivityDto>,
    /// The line to give an agent to run.
    pub command: String,
}

fn failed(e: impl std::fmt::Display) -> CommandError {
    CommandError {
        code: "croft-host-mcp-state".into(),
        message: format!("Croft's agents couldn't be read or kept: {e}"),
    }
}

fn state_name(state: AgentState) -> &'static str {
    match state {
        AgentState::Pending => "pending",
        AgentState::Allowed => "allowed",
        AgentState::Blocked => "blocked",
    }
}

/// The agents the field knows, the tools they could use and what they did.
#[tauri::command]
#[specta::specta]
pub fn agents_page(
    install: State<'_, InstallState>,
    field: String,
) -> Result<AgentsPage, CommandError> {
    let paths = &install.0;
    let agents = Agents::new(paths.clone());
    let off = agents.tools_off(&field).map_err(failed)?;
    let tools =
        mcp::tools(&croft_core::sprouts::Sprouts::new(paths.clone()), &field).map_err(failed)?;
    Ok(AgentsPage {
        agents: agents
            .list(&field)
            .map_err(failed)?
            .into_iter()
            .map(|a| AgentDto {
                name: a.name,
                state: state_name(a.state).into(),
                act: a.act,
            })
            .collect(),
        tools: tools
            .into_iter()
            .map(|t| ToolDto {
                on: !off.contains(&t.exposed),
                name: t.exposed,
                title: t.title,
                sprout_name: t.sprout_name,
                kind: if t.kind == Kind::Act { "act" } else { "read" }.into(),
            })
            .collect(),
        activity: Activity::new(paths.clone())
            .recent(&field, 100)
            .map_err(failed)?
            .into_iter()
            .map(|e| ActivityDto {
                // Milliseconds fit a double exactly for any date this century.
                #[allow(clippy::cast_precision_loss)]
                time: e.time as f64,
                agent: e.agent,
                tool: e.tool,
                result: e.result,
            })
            .collect(),
        command: "croft mcp".into(),
    })
}

/// Allows, blocks or forgets an agent in a field.
#[tauri::command]
#[specta::specta]
pub fn agents_set(
    install: State<'_, InstallState>,
    field: String,
    agent: String,
    state: String,
) -> Result<(), CommandError> {
    let agents = Agents::new(install.0.clone());
    match state.as_str() {
        "allowed" => agents.set_state(&field, &agent, AgentState::Allowed),
        "blocked" => agents.set_state(&field, &agent, AgentState::Blocked),
        "forget" => agents.forget(&field, &agent),
        _ => return Err(failed("an agent is allowed, blocked or forgotten")),
    }
    .map_err(failed)
}

/// Lets an agent's `act` tools run without asking, or asks again.
#[tauri::command]
#[specta::specta]
pub fn agents_set_act(
    install: State<'_, InstallState>,
    field: String,
    agent: String,
    on: bool,
) -> Result<(), CommandError> {
    Agents::new(install.0.clone())
        .set_act(&field, &agent, on)
        .map_err(failed)
}

/// Offers a tool to agents in the field, or stops offering it.
#[tauri::command]
#[specta::specta]
pub fn agents_set_tool(
    install: State<'_, InstallState>,
    field: String,
    tool: String,
    on: bool,
) -> Result<(), CommandError> {
    Agents::new(install.0.clone())
        .set_tool(&field, &tool, on)
        .map_err(failed)
}

/// Disconnects every agent.
#[tauri::command]
#[specta::specta]
pub fn agents_stop(state: State<'_, McpState>) {
    if let Ok(slot) = state.server.lock()
        && let Some(server) = slot.as_ref()
    {
        server.stop_all();
    }
}
