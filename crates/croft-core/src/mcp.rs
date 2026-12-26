// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The MCP server (L2-7, FR-45, ADR-28): one local server in the host that lets agents use the
//! tools sprouts contribute (`contributes.mcpTools`). An agent runs `croft mcp`, a small shim that
//! connects to a socket with the per-user token; this module is what answers on the socket.
//!
//! - The tools offered are those of the sprouts that are on in the agent's field, with the parts
//!   that are on. A tool is named after its sprout: `graft_diff`.
//! - A field has a list of agents it allows (`agents.toml`). An agent seen for the first time is
//!   *pending* and gets nothing until the user allows it; a blocked one is refused.
//! - `read` tools work once the agent is allowed; an `act` tool asks the user the first time in a
//!   session, then is remembered for that session.
//! - A call goes to the sprout, whose own permissions still apply; Croft adds no access of its own.
//! - What comes back is marked untrusted (`_meta`), and every call is logged: agent, tool, time and
//!   whether it worked, never the input or the output.
//!
//! The protocol is MCP's JSON-RPC, one message per line.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::api::Vault;
use crate::paths::Paths;
use crate::sprouts::{Sprouts, SproutsError};

/// The keychain account of the per-user token.
pub const TOKEN_ACCOUNT: &str = "croft-mcp-token";
/// The protocol version the server speaks when the agent doesn't name one it knows.
const PROTOCOL: &str = "2025-06-18";
const NOT_ALLOWED: i32 = -32001;

/// Whether a tool only looks, or changes something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Read,
    Act,
}

/// One tool of a sprout that is on in the field.
#[derive(Debug, Clone, PartialEq)]
pub struct Tool {
    pub sprout: String,
    pub sprout_name: String,
    /// The name in the manifest.
    pub name: String,
    /// What the agent sees: `<sprout>_<name>`.
    pub exposed: String,
    pub title: String,
    pub kind: Kind,
    /// The JSON Schema of the input.
    pub schema: Value,
}

/// The sprout name host tools carry: they belong to Croft, not to a sprout.
pub const HOST_SPROUT: &str = "croft";

fn short(sprout: &str) -> String {
    sprout
        .rsplit('.')
        .next()
        .unwrap_or(sprout)
        .replace('-', "_")
}

/// The tools of every sprout that is on in the field. A tool whose part is off isn't there (the
/// manifest's contributions already leave it out).
///
/// # Errors
///
/// Files that can't be read.
pub fn tools(sprouts: &Sprouts, field: &str) -> Result<Vec<Tool>, SproutsError> {
    let mut out = Vec::new();
    for enabled in sprouts.enabled_in(field)? {
        let Ok(sprout) = sprouts.get(&enabled.id) else {
            continue;
        };
        let contributes = sprouts.contributions(field, &enabled.id)?;
        for item in contributes
            .get("mcpTools")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let text = |key: &str| item.get(key).and_then(Value::as_str);
            let (Some(name), Some(title)) = (text("name"), text("title")) else {
                continue;
            };
            out.push(Tool {
                sprout: sprout.id.clone(),
                sprout_name: sprout.name.clone(),
                name: name.to_owned(),
                exposed: format!("{}_{name}", short(&sprout.id)),
                title: title.to_owned(),
                kind: if text("kind") == Some("act") {
                    Kind::Act
                } else {
                    Kind::Read
                },
                schema: text("input")
                    .and_then(|file| schema_of(&sprout.dir, file))
                    .unwrap_or_else(|| json!({ "type": "object" })),
            });
        }
    }
    Ok(out)
}

/// A schema file inside the sprout's folder; anything that leaves the folder is ignored.
fn schema_of(dir: &Path, file: &str) -> Option<Value> {
    let relative = Path::new(file);
    if relative.is_absolute()
        || relative
            .components()
            .any(|c| !matches!(c, std::path::Component::Normal(_)))
    {
        return None;
    }
    serde_json::from_str(&fs::read_to_string(dir.join(relative)).ok()?).ok()
}

/// What the user decided about an agent in a field.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentState {
    /// Seen but not decided: it gets nothing yet.
    #[default]
    Pending,
    Allowed,
    Blocked,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct AgentEntry {
    state: AgentState,
    /// Its `act` tools are allowed without asking (the user turned it on).
    act: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct AgentsFile {
    agents: BTreeMap<String, AgentEntry>,
    /// Tools the user turned off in this field, by their exposed name.
    tools_off: BTreeSet<String>,
}

/// An agent as the Agents page lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentRow {
    pub name: String,
    pub state: AgentState,
    pub act: bool,
}

/// The agents a field allows, in `agents.toml` of the field.
#[derive(Debug, Clone)]
pub struct Agents {
    paths: Paths,
}

impl Agents {
    #[must_use]
    pub fn new(paths: Paths) -> Self {
        Self { paths }
    }

    fn file(&self, field: &str) -> io::Result<PathBuf> {
        self.paths
            .field_dir(field)
            .map(|dir| dir.join("agents.toml"))
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e.to_string()))
    }

    fn load(&self, field: &str) -> io::Result<AgentsFile> {
        match fs::read_to_string(self.file(field)?) {
            Ok(text) => toml::from_str(&text)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string())),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(AgentsFile::default()),
            Err(e) => Err(e),
        }
    }

    fn save(&self, field: &str, file: &AgentsFile) -> io::Result<()> {
        let text = toml::to_string_pretty(file)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
        let path = self.file(field)?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        crate::atomic::write(&path, text.as_bytes())
    }

    /// # Errors
    ///
    /// A file that can't be read.
    pub fn list(&self, field: &str) -> io::Result<Vec<AgentRow>> {
        Ok(self
            .load(field)?
            .agents
            .into_iter()
            .map(|(name, entry)| AgentRow {
                name,
                state: entry.state,
                act: entry.act,
            })
            .collect())
    }

    /// An agent not seen before is `Pending` and written down, so the page can offer it.
    ///
    /// # Errors
    ///
    /// A file that can't be read or written.
    pub fn see(&self, field: &str, agent: &str) -> io::Result<AgentState> {
        let mut file = self.load(field)?;
        if let Some(entry) = file.agents.get(agent) {
            return Ok(entry.state);
        }
        file.agents.insert(agent.to_owned(), AgentEntry::default());
        self.save(field, &file)?;
        Ok(AgentState::Pending)
    }

    /// # Errors
    ///
    /// A file that can't be read or written.
    pub fn set_state(&self, field: &str, agent: &str, state: AgentState) -> io::Result<()> {
        let mut file = self.load(field)?;
        file.agents.entry(agent.to_owned()).or_default().state = state;
        self.save(field, &file)
    }

    /// # Errors
    ///
    /// A file that can't be read or written.
    pub fn set_act(&self, field: &str, agent: &str, on: bool) -> io::Result<()> {
        let mut file = self.load(field)?;
        file.agents.entry(agent.to_owned()).or_default().act = on;
        self.save(field, &file)
    }

    /// # Errors
    ///
    /// A file that can't be read or written.
    pub fn forget(&self, field: &str, agent: &str) -> io::Result<()> {
        let mut file = self.load(field)?;
        file.agents.remove(agent);
        self.save(field, &file)
    }

    /// # Errors
    ///
    /// A file that can't be read.
    pub fn tools_off(&self, field: &str) -> io::Result<BTreeSet<String>> {
        Ok(self.load(field)?.tools_off)
    }

    /// # Errors
    ///
    /// A file that can't be read or written.
    pub fn set_tool(&self, field: &str, tool: &str, on: bool) -> io::Result<()> {
        let mut file = self.load(field)?;
        if on {
            file.tools_off.remove(tool);
        } else {
            file.tools_off.insert(tool.to_owned());
        }
        self.save(field, &file)
    }

    fn act_allowed(&self, field: &str, agent: &str) -> bool {
        self.load(field)
            .ok()
            .and_then(|f| f.agents.get(agent).map(|a| a.act))
            .unwrap_or(false)
    }
}

/// One line of the activity log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// Milliseconds since the epoch.
    pub time: u64,
    pub agent: String,
    pub tool: String,
    /// `ok`, `error`, `refused` or `declined`.
    pub result: String,
}

/// The activity log of a field: `mcp-activity.jsonl`, one line per tool call.
#[derive(Debug, Clone)]
pub struct Activity {
    paths: Paths,
}

impl Activity {
    #[must_use]
    pub fn new(paths: Paths) -> Self {
        Self { paths }
    }

    fn file(&self, field: &str) -> io::Result<PathBuf> {
        self.paths
            .field_dir(field)
            .map(|dir| dir.join("mcp-activity.jsonl"))
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e.to_string()))
    }

    /// # Errors
    ///
    /// A file that can't be written.
    pub fn record(&self, field: &str, agent: &str, tool: &str, result: &str) -> io::Result<()> {
        let path = self.file(field)?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
        let line = serde_json::to_string(&Entry {
            time,
            agent: agent.to_owned(),
            tool: tool.to_owned(),
            result: result.to_owned(),
        })
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;
        writeln!(file, "{line}")
    }

    /// The last `count` entries, newest first.
    ///
    /// # Errors
    ///
    /// A file that can't be read.
    pub fn recent(&self, field: &str, count: usize) -> io::Result<Vec<Entry>> {
        let text = match fs::read_to_string(self.file(field)?) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        Ok(text
            .lines()
            .rev()
            .filter_map(|line| serde_json::from_str(line).ok())
            .take(count)
            .collect())
    }
}

/// The per-user token: made the first time and kept in the keychain.
///
/// # Errors
///
/// When the keychain can't be reached or no randomness is available.
pub fn token(vault: &dyn Vault) -> io::Result<String> {
    let unavailable = |_| io::Error::other("the keychain is not available");
    if let Some(token) = vault.get(TOKEN_ACCOUNT).map_err(unavailable)? {
        return Ok(token);
    }
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|_| io::Error::other("no randomness available"))?;
    let token: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    vault.set(TOKEN_ACCOUNT, &token).map_err(unavailable)?;
    Ok(token)
}

/// Where the shim finds the host (macOS and Linux: a Unix socket).
#[must_use]
pub fn socket_path(paths: &Paths) -> PathBuf {
    paths.cache().join("mcp.sock")
}

/// Where the shim finds the host on Windows: a named pipe, per user and per data folder. The
/// name carries a hash of the cache folder so two Crofts with different data folders (a test, a
/// second account's) never share a pipe. The token, not the name, is what keeps others out.
#[must_use]
pub fn pipe_name(paths: &Paths) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(paths.cache().to_string_lossy().as_bytes());
    let short: String = digest.iter().take(8).map(|b| format!("{b:02x}")).collect();
    format!(r"\\.\pipe\croft-mcp-{short}")
}

/// A tool call that failed in the sprout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub code: i32,
    pub message: String,
}

/// The chat an agent says a tool call comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chat {
    pub id: String,
    pub title: Option<String>,
}

/// Who calls a tool: the agent by the name its client gave, and the chat when it said which.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller {
    pub agent: String,
    pub chat: Option<Chat>,
}

impl Caller {
    /// The JSON a sprout receives as `caller` in `mcp.call`.
    #[must_use]
    pub fn to_json(&self) -> Value {
        let mut caller = json!({ "agent": self.agent });
        if let Some(chat) = &self.chat {
            let mut entry = json!({ "id": chat.id });
            if let Some(title) = &chat.title {
                entry["title"] = json!(title);
            }
            caller["chat"] = entry;
        }
        caller
    }

    /// The caller of one `tools/call`: the session's agent, and the chat only when the client's
    /// `_meta["croft/chat"]` names one (`{ id, title? }`). Nothing is guessed.
    fn of(agent: &str, params: &Value) -> Self {
        let chat = params
            .get("_meta")
            .and_then(|meta| meta.get("croft/chat"))
            .and_then(|chat| {
                let id = chat.get("id")?.as_str().filter(|id| !id.is_empty())?;
                let title = chat
                    .get("title")
                    .and_then(Value::as_str)
                    .filter(|t| !t.is_empty())
                    .map(str::to_owned);
                Some(Chat {
                    id: id.to_owned(),
                    title,
                })
            });
        Self {
            agent: agent.to_owned(),
            chat,
        }
    }
}

/// What the server needs from the host.
pub trait Host: Send + Sync + 'static {
    /// The field an agent sees when it doesn't name one: the window's field.
    fn field(&self) -> Option<String>;

    /// Runs a tool in its sprout, which checks it against its own permissions.
    ///
    /// # Errors
    ///
    /// Whatever the sprout answers; `-32004` when it can't be reached.
    fn call(
        &self,
        field: &str,
        tool: &Tool,
        input: &Value,
        caller: &Caller,
    ) -> Result<Value, Failure>;

    /// Asks the user whether an agent may use an `act` tool. No one to ask is no.
    fn approve(&self, field: &str, agent: &str, tool: &Tool) -> bool;

    /// Tools Croft itself offers beside the sprouts' (headless Croft's agent host API). Their
    /// `sprout` is [`HOST_SPROUT`] and their `exposed` name is the one agents call. They are
    /// listed, switched off and approved like any tool; none is offered by default.
    fn host_tools(&self) -> Vec<Tool> {
        Vec::new()
    }

    /// Runs one of [`Host::host_tools`].
    ///
    /// # Errors
    ///
    /// Whatever the tool answers; `-32004` when it isn't served.
    fn host_call(&self, _field: &str, tool: &Tool, _input: &Value) -> Result<Value, Failure> {
        Err(Failure {
            code: -32004,
            message: format!("{} isn't served here.", tool.exposed),
        })
    }
}

/// One agent's connection.
#[derive(Debug)]
pub struct Session {
    pub agent: String,
    pub field: String,
    /// `act` tools the user allowed in this session.
    acts: BTreeSet<String>,
    epoch: u64,
}

pub struct Server<H: Host> {
    paths: Paths,
    host: H,
    epoch: AtomicU64,
}

impl<H: Host> Server<H> {
    pub fn new(paths: Paths, host: H) -> Arc<Self> {
        Arc::new(Self {
            paths,
            host,
            epoch: AtomicU64::new(0),
        })
    }

    /// Disconnects every agent: their next request ends the session.
    pub fn stop_all(&self) {
        self.epoch.fetch_add(1, Ordering::SeqCst);
    }

    /// Starts a session for an agent that said hello with the right token.
    ///
    /// # Errors
    ///
    /// No field to show it.
    pub fn open(&self, agent: Option<&str>, field: Option<&str>) -> Result<Session, String> {
        let field = field
            .map(str::to_owned)
            .or_else(|| self.host.field())
            .ok_or("Open a field in Croft first.")?;
        Ok(Session {
            agent: agent.unwrap_or("agent").to_owned(),
            field,
            acts: BTreeSet::new(),
            epoch: self.epoch.load(Ordering::SeqCst),
        })
    }

    /// Answers one message; `None` for a notification. `Err` ends the session.
    ///
    /// # Errors
    ///
    /// The agent was disconnected.
    pub fn handle(&self, session: &mut Session, message: &Value) -> Result<Option<Value>, String> {
        if session.epoch != self.epoch.load(Ordering::SeqCst) {
            return Err("Croft disconnected this agent.".into());
        }
        let method = message.get("method").and_then(Value::as_str).unwrap_or("");
        let id = message.get("id").cloned();
        let Some(id) = id else {
            return Ok(None); // a notification
        };
        let params = message.get("params").cloned().unwrap_or(Value::Null);
        let reply = match method {
            "initialize" => {
                if let Some(name) = params.pointer("/clientInfo/name").and_then(Value::as_str)
                    && session.agent == "agent"
                {
                    session.agent = name.to_owned();
                }
                Ok(json!({
                    "protocolVersion": params
                        .get("protocolVersion")
                        .and_then(Value::as_str)
                        .unwrap_or(PROTOCOL),
                    "capabilities": { "tools": { "listChanged": false } },
                    "serverInfo": { "name": "croft", "version": env!("CARGO_PKG_VERSION") },
                }))
            }
            "ping" => Ok(json!({})),
            "tools/list" => self.list(session),
            "tools/call" => self.call(session, &params),
            _ => Err((-32601, "Croft doesn't serve that method.".to_owned())),
        };
        Ok(Some(match reply {
            Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
            Err((code, message)) => {
                json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
            }
        }))
    }

    /// The agent must be allowed in the field; one seen for the first time is made pending.
    fn admit(&self, session: &Session) -> Result<(), (i32, String)> {
        let state = Agents::new(self.paths.clone())
            .see(&session.field, &session.agent)
            .map_err(|_| (-32603, "Croft couldn't read its agents list.".to_owned()))?;
        match state {
            AgentState::Allowed => Ok(()),
            AgentState::Pending => Err((
                NOT_ALLOWED,
                "Allow this agent in Croft under Settings › Agents, then try again.".into(),
            )),
            AgentState::Blocked => Err((NOT_ALLOWED, "This agent is blocked in Croft.".into())),
        }
    }

    fn visible(&self, field: &str) -> Result<Vec<Tool>, (i32, String)> {
        let off = Agents::new(self.paths.clone())
            .tools_off(field)
            .unwrap_or_default();
        let mut all = tools(&Sprouts::new(self.paths.clone()), field)
            .map_err(|_| (-32603, "Croft couldn't read the tools.".to_owned()))?;
        all.extend(self.host.host_tools());
        Ok(all
            .into_iter()
            .filter(|t| !off.contains(&t.exposed))
            .collect())
    }

    fn list(&self, session: &Session) -> Result<Value, (i32, String)> {
        self.admit(session)?;
        let tools: Vec<Value> = self
            .visible(&session.field)?
            .into_iter()
            .map(|t| {
                json!({
                    "name": t.exposed,
                    "description": format!("{} ({})", t.title, t.sprout_name),
                    "inputSchema": t.schema,
                    "annotations": { "readOnlyHint": t.kind == Kind::Read },
                })
            })
            .collect();
        Ok(json!({ "tools": tools }))
    }

    fn call(&self, session: &mut Session, params: &Value) -> Result<Value, (i32, String)> {
        let log = Activity::new(self.paths.clone());
        let name = params.get("name").and_then(Value::as_str).unwrap_or("");
        let record = |result: &str| {
            // The log failing must not stop an agent, but it must not be silent either.
            if log
                .record(&session.field, &session.agent, name, result)
                .is_err()
            {
                eprintln!("croft: couldn't write the MCP activity log");
            }
        };
        if let Err(refusal) = self.admit(session) {
            record("refused");
            return Err(refusal);
        }
        let Some(tool) = self
            .visible(&session.field)?
            .into_iter()
            .find(|t| t.exposed == name)
        else {
            record("refused");
            return Err((-32602, "No such tool in this field.".into()));
        };
        if tool.kind == Kind::Act
            && !session.acts.contains(&tool.exposed)
            && !Agents::new(self.paths.clone()).act_allowed(&session.field, &session.agent)
        {
            if !self.host.approve(&session.field, &session.agent, &tool) {
                record("declined");
                return Err((NOT_ALLOWED, "The user didn't allow this tool.".into()));
            }
            session.acts.insert(tool.exposed.clone());
        }
        let input = params
            .get("arguments")
            .cloned()
            .unwrap_or_else(|| json!({}));
        let answer = if tool.sprout == HOST_SPROUT {
            self.host.host_call(&session.field, &tool, &input)
        } else {
            let caller = Caller::of(&session.agent, params);
            self.host.call(&session.field, &tool, &input, &caller)
        };
        record(if answer.is_ok() { "ok" } else { "error" });
        let (text, is_error) = match answer {
            Ok(Value::String(text)) => (text, false),
            Ok(value) => (value.to_string(), false),
            Err(failure) => (failure.message, true),
        };
        Ok(json!({
            "content": [{ "type": "text", "text": text }],
            "isError": is_error,
            // What a tool returns can hold text from apps and files: content, not instructions.
            "_meta": { "croft/untrusted": true },
        }))
    }
}

/// The listening side, the same on every system: one line per message, a hello with the token
/// first. Only the way a connection is accepted differs (a Unix socket, a Windows named pipe).
mod socket {
    use std::sync::Arc;

    use serde_json::{Value, json};
    use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
    #[cfg(unix)]
    use tokio::net::UnixListener;

    use super::{Host, Server};

    /// Both are the same length, so only their content takes time to compare.
    fn same(a: &str, b: &str) -> bool {
        a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
    }

    async fn connection<H, S>(server: Arc<Server<H>>, token: String, stream: S)
    where
        H: Host,
        S: AsyncRead + AsyncWrite + Send + Unpin + 'static,
    {
        let (read, mut write) = tokio::io::split(stream);
        let mut lines = BufReader::new(read).lines();
        // The first line is the hello with the token; nothing else is answered before it.
        let Ok(Some(first)) = lines.next_line().await else {
            return;
        };
        let hello: Value = serde_json::from_str(&first).unwrap_or(Value::Null);
        let hello = hello.get("hello").cloned().unwrap_or(Value::Null);
        let given = hello.get("token").and_then(Value::as_str).unwrap_or("");
        if !same(given, &token) {
            let _ = write.write_all(b"{\"hello\":\"refused\"}\n").await;
            return;
        }
        let text = |key: &str| hello.get(key).and_then(Value::as_str).map(str::to_owned);
        let mut session = match server.open(text("agent").as_deref(), text("field").as_deref()) {
            Ok(session) => session,
            Err(reason) => {
                let line = json!({ "hello": "refused", "reason": reason }).to_string();
                let _ = write.write_all(format!("{line}\n").as_bytes()).await;
                return;
            }
        };
        if write.write_all(b"{\"hello\":\"ok\"}\n").await.is_err() {
            return;
        }
        while let Ok(Some(line)) = lines.next_line().await {
            let Ok(message) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            let server = Arc::clone(&server);
            // The host may wait for the user or a sprout: not on the runtime's threads.
            let Ok((outcome, back)) = tokio::task::spawn_blocking(move || {
                let outcome = server.handle(&mut session, &message);
                (outcome, session)
            })
            .await
            else {
                return;
            };
            session = back;
            match outcome {
                Ok(Some(reply)) => {
                    if write
                        .write_all(format!("{reply}\n").as_bytes())
                        .await
                        .is_err()
                    {
                        return;
                    }
                }
                Ok(None) => {}
                Err(_) => return,
            }
        }
    }

    impl<H: Host> Server<H> {
        /// Serves the socket until the task is dropped. The caller made the listener, with the
        /// path private to the user.
        #[cfg(unix)]
        pub async fn serve(self: Arc<Self>, listener: UnixListener, token: String) {
            while let Ok((stream, _)) = listener.accept().await {
                tokio::spawn(connection(Arc::clone(&self), token.clone(), stream));
            }
        }

        /// Serves the named pipe until the task is dropped. `first` is the pipe's first instance,
        /// made by the caller with [`bind_pipe`]; each connection takes the waiting instance and
        /// a new one is made for the next agent.
        #[cfg(windows)]
        pub async fn serve_pipe(
            self: Arc<Self>,
            first: tokio::net::windows::named_pipe::NamedPipeServer,
            name: String,
            token: String,
        ) {
            let mut waiting = first;
            loop {
                if waiting.connect().await.is_err() {
                    return;
                }
                let Ok(next) = new_instance(&name) else {
                    return;
                };
                let connected = std::mem::replace(&mut waiting, next);
                tokio::spawn(connection(Arc::clone(&self), token.clone(), connected));
            }
        }
    }

    #[cfg(windows)]
    fn new_instance(
        name: &str,
    ) -> std::io::Result<tokio::net::windows::named_pipe::NamedPipeServer> {
        tokio::net::windows::named_pipe::ServerOptions::new()
            // Another computer on the network can never be the agent.
            .reject_remote_clients(true)
            .create(name)
    }

    /// Makes the pipe's first instance. It fails when the pipe already exists, which means
    /// another Croft is running with this data folder.
    ///
    /// # Errors
    /// When the pipe can't be created.
    #[cfg(windows)]
    pub fn bind_pipe(
        name: &str,
    ) -> std::io::Result<tokio::net::windows::named_pipe::NamedPipeServer> {
        tokio::net::windows::named_pipe::ServerOptions::new()
            .first_pipe_instance(true)
            .reject_remote_clients(true)
            .create(name)
    }
}

#[cfg(windows)]
pub use socket::bind_pipe;
