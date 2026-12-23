// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The automation bridge (headless Croft, H4, srctool/croft#221). `CROFT_AUTOMATION=1 croft`
//! starts the real app with its main window hidden and an agent script in every frame; the agent
//! socket (`croft mcp`) then offers the tools `croft_ui_snapshot`, `croft_ui_click`,
//! `croft_ui_type`, `croft_ui_wait` and `croft_ui_screenshot` (macOS), which run in the shell and in sprouts' view frames.
//!
//! WebKit has no DevTools protocol, so this is Croft's own: the host `eval`s a call of the agent
//! (`automation_agent.js`) and the agent answers through the `automation_result` command. Nothing
//! here exists in a normal run: without the variable no tool is offered, no script is injected and
//! the command has nothing to deliver. The tools are `act` tools, so an agent only gets them once
//! the user turns `act` on for it in Settings › Agents. Once they have, the agent may answer a
//! permission prompt or an install dialog like any other element (Wiki's ruling).

use std::collections::HashMap;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use croft_core::mcp::{Failure, HOST_SPROUT, Kind, Tool};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, State};

use crate::fields_cmd::CommandError;

/// The script every frame of the window runs; it answers [`Bridge::run`].
pub const AGENT: &str = include_str!("automation_agent.js");

/// How long a call may take beyond the wait the agent was asked for.
const SLACK: Duration = Duration::from_secs(30);

/// Whether this run is an automation run (`CROFT_AUTOMATION=1`).
#[must_use]
pub fn enabled() -> bool {
    std::env::var("CROFT_AUTOMATION").is_ok_and(|value| value == "1")
}

/// The calls waiting for the window's answer.
#[derive(Default)]
pub struct Bridge {
    next: Mutex<u64>,
    shots: Mutex<u64>,
    waiting: Mutex<HashMap<u64, Sender<String>>>,
}

fn refused(code: i32, message: impl Into<String>) -> Failure {
    Failure {
        code,
        message: message.into(),
    }
}

const TARGET: [(&str, &str); 5] = [
    ("selector", "A CSS selector."),
    ("text", "Visible text (a substring, ignoring case)."),
    ("role", "An ARIA role such as button or textbox."),
    ("name", "The accessible name, with `role`."),
    (
        "sprout",
        "A sprout's full id: look inside its view frame instead of the shell.",
    ),
];

fn schema(extra: &[(&str, Value)], required: &[&str]) -> Value {
    let mut properties = serde_json::Map::new();
    for (key, description) in TARGET {
        properties.insert(
            key.to_owned(),
            json!({ "type": "string", "description": description }),
        );
    }
    for (key, value) in extra {
        properties.insert((*key).to_owned(), value.clone());
    }
    json!({ "type": "object", "properties": properties, "required": required })
}

fn tool(name: &str, title: &str, schema: Value) -> Tool {
    Tool {
        sprout: HOST_SPROUT.to_owned(),
        sprout_name: "Croft".to_owned(),
        name: name.to_owned(),
        exposed: format!("croft_{name}"),
        title: title.to_owned(),
        // Reading the window shows what the user sees, so every one of these needs `act`.
        kind: Kind::Act,
        schema,
    }
}

/// The tools of an automation run; none otherwise.
#[must_use]
pub fn tools() -> Vec<Tool> {
    vec![
        tool(
            "ui_snapshot",
            "The shell, or one sprout's view, as a text tree of roles and names",
            json!({ "type": "object", "properties": { "sprout": { "type": "string" } } }),
        ),
        tool(
            "ui_click",
            "Click an element of the real window (give one of selector, text or role)",
            schema(&[], &[]),
        ),
        tool(
            "ui_type",
            "Fill a field of the real window with text (give one of selector, text or role)",
            schema(
                &[
                    (
                        "value",
                        json!({ "type": "string", "description": "What to type." }),
                    ),
                    (
                        "submit",
                        json!({ "type": "boolean", "description": "Press Enter after." }),
                    ),
                ],
                &["value"],
            ),
        ),
        tool(
            "ui_screenshot",
            "A PNG of the real window, saved to a file whose path comes back (macOS only so far)",
            json!({ "type": "object", "properties": {} }),
        ),
        tool(
            "ui_wait",
            "Wait until an element is visible, hidden, attached or detached",
            schema(
                &[
                    (
                        "state",
                        json!({ "enum": ["visible", "hidden", "attached", "detached"] }),
                    ),
                    (
                        "timeoutMs",
                        json!({ "type": "integer", "minimum": 1, "maximum": 60000 }),
                    ),
                ],
                &[],
            ),
        ),
    ]
}

/// The operation the agent runs for a tool call, or what is wrong with the input.
///
/// # Errors
///
/// `-32602` for input that is not an object, has a key the tool doesn't take, or gives the wrong
/// type for one; `-32004` for a tool this bridge doesn't have.
pub fn operation(tool: &str, input: &Value) -> Result<Value, Failure> {
    let (name, keys): (&str, &[&str]) = match tool {
        "ui_snapshot" => ("snapshot", &["sprout"]),
        "ui_click" => ("click", &["selector", "text", "role", "name", "sprout"]),
        "ui_type" => (
            "type",
            &[
                "selector", "text", "role", "name", "sprout", "value", "submit",
            ],
        ),
        "ui_wait" => (
            "wait",
            &[
                "selector",
                "text",
                "role",
                "name",
                "sprout",
                "state",
                "timeoutMs",
            ],
        ),
        _ => return Err(refused(-32004, "Croft doesn't serve that tool.")),
    };
    let object = input
        .as_object()
        .ok_or_else(|| refused(-32602, "The input is an object."))?;
    let mut op = serde_json::Map::new();
    op.insert("op".to_owned(), json!(name));
    for (key, value) in object {
        if !keys.contains(&key.as_str()) {
            return Err(refused(
                -32602,
                format!("`{key}` isn't an input of {tool}."),
            ));
        }
        let fits = match key.as_str() {
            "submit" => value.is_boolean(),
            "timeoutMs" => value.as_u64().is_some_and(|ms| (1..=60_000).contains(&ms)),
            _ => value.is_string(),
        };
        if !fits {
            return Err(refused(-32602, format!("`{key}` has the wrong type.")));
        }
        op.insert(key.clone(), value.clone());
    }
    Ok(Value::Object(op))
}

impl Bridge {
    /// The number of the next screenshot file.
    fn shots(&self) -> u64 {
        let mut shots = self.shots.lock().unwrap_or_else(PoisonError::into_inner);
        *shots += 1;
        *shots
    }

    /// Runs `op` through `send`, which hands it to the window under the id it is given, and waits
    /// for the answer [`Bridge::deliver`] brings back.
    ///
    /// # Errors
    ///
    /// `-32603` when the window can't be reached or doesn't answer; `-32000` with the agent's own
    /// message when it refuses or can't find the target.
    pub fn run(
        &self,
        op: &Value,
        send: impl FnOnce(u64, &str) -> Result<(), String>,
    ) -> Result<Value, Failure> {
        let (tx, rx) = channel();
        let id = {
            let mut next = self.next.lock().unwrap_or_else(PoisonError::into_inner);
            *next += 1;
            *next
        };
        self.waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(id, tx);
        let forget = || {
            self.waiting
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(&id);
        };
        if let Err(e) = send(id, &op.to_string()) {
            forget();
            return Err(refused(-32603, format!("The window can't be reached: {e}")));
        }
        let wait =
            SLACK + Duration::from_millis(op.get("timeoutMs").and_then(Value::as_u64).unwrap_or(0));
        let Ok(answer) = rx.recv_timeout(wait) else {
            forget();
            return Err(refused(-32603, "The window didn't answer."));
        };
        let result: Value = serde_json::from_str(&answer)
            .map_err(|_| refused(-32603, "The window's answer isn't JSON."))?;
        if result["ok"] == json!(true) {
            let mut result = result;
            if let Some(object) = result.as_object_mut() {
                object.remove("ok");
            }
            Ok(result)
        } else {
            Err(refused(
                -32000,
                result["error"].as_str().unwrap_or("The window refused."),
            ))
        }
    }

    /// The window's answer to call `id`.
    ///
    /// # Errors
    ///
    /// When nothing waits for `id`: a view or a late answer can't make up a result.
    pub fn deliver(&self, id: u64, result: String) -> Result<(), String> {
        let sender = self
            .waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&id)
            .ok_or_else(|| "nothing is waiting for that answer".to_owned())?;
        sender
            .send(result)
            .map_err(|_| "the call gave up".to_owned())
    }
}

/// Runs a tool of the bridge in the app's main window.
///
/// # Errors
///
/// See [`Bridge::run`] and [`operation`].
pub fn call(app: &AppHandle, tool: &Tool, input: &Value) -> Result<Value, Failure> {
    if tool.name == "ui_screenshot" {
        if input.as_object().is_none_or(|o| !o.is_empty()) {
            return Err(refused(-32602, "ui_screenshot takes no input."));
        }
        return screenshot(app);
    }
    run(app, &operation(&tool.name, input)?)
}

/// Where a screenshot goes: a folder of the data folder only this user can open.
fn shot_path(counter: u64) -> Result<std::path::PathBuf, Failure> {
    let dir = crate::data_paths()
        .map_err(|e| refused(-32603, e.to_string()))?
        .data()
        .join("automation");
    std::fs::create_dir_all(&dir).map_err(|e| refused(-32603, e.to_string()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))
            .map_err(|e| refused(-32603, e.to_string()))?;
    }
    Ok(dir.join(format!("screenshot-{counter}.png")))
}

/// The real window as a PNG file (H4b). The picture comes from the OS webview itself.
fn screenshot(app: &AppHandle) -> Result<Value, Failure> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| refused(-32603, "There is no main window."))?;
    let (tx, rx) = channel();
    croft_snapshot::png(&window, move |result| {
        let _ = tx.send(result);
    });
    let png = rx
        .recv_timeout(SLACK)
        .map_err(|_| refused(-32603, "The window gave no picture."))?
        .map_err(|e| refused(-32603, e.to_string()))?;
    let counter = app.state::<Bridge>().shots();
    let path = shot_path(counter)?;
    std::fs::write(&path, &png).map_err(|e| refused(-32603, e.to_string()))?;
    Ok(json!({ "path": path.display().to_string(), "bytes": png.len() }))
}

fn run(app: &AppHandle, op: &Value) -> Result<Value, Failure> {
    let bridge = app
        .try_state::<Bridge>()
        .ok_or_else(|| refused(-32004, "The automation bridge isn't on."))?;
    bridge.run(op, |id, op| {
        let window = app
            .get_webview_window("main")
            .ok_or_else(|| "there is no main window".to_owned())?;
        window
            .eval(format!("window.__croftAutomation.run({id}, {op})"))
            .map_err(|e| e.to_string())
    })
}

/// `CROFT_AUTOMATION=1 croft --smoke`: once the shell is up, drives it through the bridge the way
/// an agent would (wait for the first-start onboarding, read the page, find its heading text) and exits 0
/// when every step worked, 1 otherwise. A fresh data folder has no sprout, so the dock's button
/// isn't there yet. Each OS's own webview runs it in CI.
pub fn self_test(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let steps = [
            json!({ "op": "wait", "selector": "croft-onboarding" }),
            json!({ "op": "snapshot" }),
            json!({ "op": "wait", "text": "Get started" }),
        ];
        for step in steps {
            match run(&app, &step) {
                Ok(done) => {
                    if step["op"] == "snapshot" && done["text"].as_str().is_none_or(str::is_empty) {
                        eprintln!("croft: automation self-test: the snapshot is empty");
                        app.exit(1);
                        return;
                    }
                }
                Err(e) => {
                    eprintln!(
                        "croft: automation self-test failed on {step}: {}",
                        e.message
                    );
                    // What the window showed, so a CI log says why.
                    if let Ok(seen) = run(&app, &json!({ "op": "snapshot" })) {
                        let text = seen["text"].as_str().unwrap_or_default();
                        let head: Vec<&str> = text.lines().take(40).collect();
                        eprintln!("croft: the window showed:\n{}", head.join("\n"));
                    }
                    if let Ok(seen) = run(&app, &json!({ "op": "info" })) {
                        eprintln!("croft: the window is {}", seen["text"]);
                    }
                    app.exit(1);
                    return;
                }
            }
        }
        // The picture comes from the OS webview, so only macOS has one so far.
        match screenshot(&app) {
            Ok(shot) => {
                let bytes = shot["path"]
                    .as_str()
                    .and_then(|path| std::fs::read(path).ok())
                    .unwrap_or_default();
                if !bytes.starts_with(&[0x89, b'P', b'N', b'G']) || bytes.len() < 1000 {
                    eprintln!(
                        "croft: automation self-test: the screenshot isn't a picture: {shot}"
                    );
                    app.exit(1);
                    return;
                }
            }
            Err(_) if cfg!(not(target_os = "macos")) => {}
            Err(e) => {
                eprintln!("croft: automation self-test: no screenshot: {}", e.message);
                app.exit(1);
                return;
            }
        }
        println!("croft: automation self-test ok");
        app.exit(0);
    });
}

/// The window's answer to a bridge call, from the agent script. Nothing is waiting in a normal
/// run, so there it only ever says no.
#[tauri::command]
#[specta::specta]
pub fn automation_result(
    bridge: State<'_, Bridge>,
    id: u32,
    result: String,
) -> Result<(), CommandError> {
    bridge
        .deliver(u64::from(id), result)
        .map_err(|message| CommandError {
            code: "host-automation-result-unexpected".to_owned(),
            message,
        })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::sync::Arc;

    use super::*;

    #[test]
    fn fr_26_the_tools_are_act_tools_with_a_schema() {
        let tools = tools();
        let names: Vec<_> = tools.iter().map(|t| t.exposed.as_str()).collect();
        assert_eq!(
            names,
            [
                "croft_ui_snapshot",
                "croft_ui_click",
                "croft_ui_type",
                "croft_ui_screenshot",
                "croft_ui_wait"
            ]
        );
        assert!(
            tools
                .iter()
                .all(|t| t.kind == Kind::Act && t.schema["type"] == "object")
        );
    }

    #[test]
    fn fr_26_an_input_becomes_the_agents_operation_or_is_refused() {
        // One row per case: tool, input, the operation or the refusal's code.
        let rows: Vec<(&str, Value, Result<Value, i32>)> = vec![
            ("ui_snapshot", json!({}), Ok(json!({ "op": "snapshot" }))),
            (
                "ui_snapshot",
                json!({ "sprout": "srctool.bloom" }),
                Ok(json!({ "op": "snapshot", "sprout": "srctool.bloom" })),
            ),
            (
                "ui_click",
                json!({ "role": "button", "name": "Save" }),
                Ok(json!({ "op": "click", "role": "button", "name": "Save" })),
            ),
            (
                "ui_type",
                json!({ "selector": "input", "value": "a", "submit": true }),
                Ok(json!({ "op": "type", "selector": "input", "value": "a", "submit": true })),
            ),
            (
                "ui_wait",
                json!({ "text": "Done", "state": "hidden", "timeoutMs": 100 }),
                Ok(json!({ "op": "wait", "text": "Done", "state": "hidden", "timeoutMs": 100 })),
            ),
            ("ui_click", json!([]), Err(-32602)),
            ("ui_click", json!({ "value": "x" }), Err(-32602)),
            ("ui_click", json!({ "selector": 3 }), Err(-32602)),
            (
                "ui_type",
                json!({ "value": "a", "submit": "yes" }),
                Err(-32602),
            ),
            ("ui_wait", json!({ "timeoutMs": 0 }), Err(-32602)),
            ("ui_wait", json!({ "timeoutMs": 60001 }), Err(-32602)),
            ("ui_nothing", json!({}), Err(-32004)),
        ];
        for (tool, input, expected) in rows {
            let got = operation(tool, &input).map_err(|f| f.code);
            assert_eq!(got, expected, "{tool} {input}");
        }
    }

    #[test]
    fn fr_41_only_a_waiting_call_takes_an_answer() {
        let bridge = Bridge::default();
        assert!(bridge.deliver(7, r#"{"ok":true}"#.to_owned()).is_err());
    }

    #[test]
    fn fr_26_a_call_returns_what_the_window_answers() {
        let bridge = Arc::new(Bridge::default());
        let answering = Arc::clone(&bridge);
        let got = bridge.run(&json!({ "op": "snapshot" }), move |id, op| {
            assert!(op.contains("snapshot"));
            std::thread::spawn(move || {
                answering
                    .deliver(id, r#"{"ok":true,"text":"- button \"Save\""}"#.to_owned())
                    .unwrap();
            });
            Ok(())
        });
        assert_eq!(got.unwrap(), json!({ "text": "- button \"Save\"" }));
    }

    #[test]
    fn fr_26_the_agents_refusal_reaches_the_caller_with_its_words() {
        let bridge = Arc::new(Bridge::default());
        let answering = Arc::clone(&bridge);
        let got = bridge.run(&json!({ "op": "click" }), move |id, _| {
            std::thread::spawn(move || {
                answering
                    .deliver(id, r#"{"ok":false,"error":"a person has to."}"#.to_owned())
                    .unwrap();
            });
            Ok(())
        });
        let failure = got.unwrap_err();
        assert_eq!(
            (failure.code, failure.message.as_str()),
            (-32000, "a person has to.")
        );
    }

    #[test]
    fn fr_26_a_window_that_cant_be_reached_is_an_error_and_leaves_nothing_waiting() {
        let bridge = Bridge::default();
        let failure = bridge
            .run(&json!({ "op": "click" }), |_, _| Err("closed".to_owned()))
            .unwrap_err();
        assert_eq!(failure.code, -32603);
        assert!(bridge.deliver(1, "{}".to_owned()).is_err());
    }
}
