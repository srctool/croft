// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The `croft` command: `mcp` (agents), `action` (Finder and Explorer), `serve` (headless, R1), `open`.
//!
//! `croft mcp` is what an agent is configured to run (Agents and MCP, ADR-28). It speaks MCP on
//! stdio and carries every line to the running Croft over a local socket, after saying hello with
//! the per-user token from the keychain.

use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("mcp") => mcp(args.collect()),
        _ => {
            println!(
                "croft {} (plugin API {}): only `croft mcp` works yet",
                env!("CARGO_PKG_VERSION"),
                croft_protocol::API_VERSION
            );
            ExitCode::SUCCESS
        }
    }
}

/// `--field <id>` and `--agent <name>`, or `CROFT_FIELD` and `CROFT_AGENT`.
#[cfg(unix)]
fn option(args: &[String], name: &str, env: &str) -> Option<String> {
    args.windows(2)
        .find(|pair| pair[0] == name)
        .map(|pair| pair[1].clone())
        .or_else(|| std::env::var(env).ok())
        .filter(|value| !value.is_empty())
}

#[cfg(unix)]
fn mcp(args: Vec<String>) -> ExitCode {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;

    use croft_core::api::{Keychain, Vault};
    use croft_core::mcp::{TOKEN_ACCOUNT, socket_path};
    use croft_core::paths::Paths;

    let fail = |message: &str| {
        // stdout belongs to the protocol; the agent shows stderr.
        eprintln!("croft mcp: {message}");
        ExitCode::FAILURE
    };
    let Ok(paths) = Paths::detect() else {
        return fail("can't find Croft's folders.");
    };
    let Ok(Some(token)) = Keychain.get(TOKEN_ACCOUNT) else {
        return fail("Croft hasn't made its token yet. Open Croft once, then try again.");
    };
    let Ok(stream) = UnixStream::connect(socket_path(&paths)) else {
        return fail("Croft isn't running. Open Croft, then try again.");
    };
    let hello = serde_json::json!({ "hello": {
        "token": token,
        "agent": option(&args, "--agent", "CROFT_AGENT"),
        "field": option(&args, "--field", "CROFT_FIELD"),
    } });
    let Ok(mut write) = stream.try_clone() else {
        return fail("couldn't use the socket.");
    };
    let mut read = BufReader::new(stream);
    if writeln!(write, "{hello}").is_err() {
        return fail("Croft closed the connection.");
    }
    let mut answer = String::new();
    if read.read_line(&mut answer).is_err() || !answer.contains("\"ok\"") {
        let reason = serde_json::from_str::<serde_json::Value>(&answer)
            .ok()
            .and_then(|v| v.get("reason").and_then(|r| r.as_str().map(str::to_owned)))
            .unwrap_or_else(|| "Croft refused the connection.".to_owned());
        return fail(&reason);
    }
    // Agent to Croft on a thread, Croft to the agent here; either side closing ends both.
    let upstream = std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if writeln!(write, "{line}").is_err() {
                break;
            }
        }
        let _ = write.shutdown(std::net::Shutdown::Write);
    });
    let mut out = std::io::stdout().lock();
    for line in read.lines().map_while(Result::ok) {
        if writeln!(out, "{line}").is_err() || out.flush().is_err() {
            break;
        }
    }
    drop(upstream);
    ExitCode::SUCCESS
}

#[cfg(not(unix))]
fn mcp(_args: Vec<String>) -> ExitCode {
    eprintln!("croft mcp: Windows needs the named pipe, which isn't built yet.");
    ExitCode::FAILURE
}
