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
        Some("serve") => serve(args.collect()),
        _ => {
            println!(
                "croft {} (plugin API {}): only `croft mcp` and `croft serve --headless` work yet",
                env!("CARGO_PKG_VERSION"),
                croft_protocol::API_VERSION
            );
            ExitCode::SUCCESS
        }
    }
}

/// `--field <id>` and `--agent <name>`, or `CROFT_FIELD` and `CROFT_AGENT`.
fn option(args: &[String], name: &str, env: &str) -> Option<String> {
    args.windows(2)
        .find(|pair| pair[0] == name)
        .map(|pair| pair[1].clone())
        .or_else(|| std::env::var(env).ok())
        .filter(|value| !value.is_empty())
}

/// What `croft mcp` talks to: the host's agent socket (a Unix socket, or a Windows named pipe),
/// as a reader and a writer, and what to do when the agent has said everything.
struct Connection {
    read: Box<dyn std::io::Read + Send>,
    write: Box<dyn std::io::Write + Send>,
    /// Tells the host nothing more is coming (a half-close), or leaves.
    finish: Box<dyn FnOnce() + Send>,
}

#[cfg(unix)]
fn connect(paths: &croft_core::paths::Paths) -> std::io::Result<Connection> {
    use std::os::unix::net::UnixStream;

    let stream = UnixStream::connect(croft_core::mcp::socket_path(paths))?;
    let write = stream.try_clone()?;
    let closer = stream.try_clone()?;
    Ok(Connection {
        read: Box::new(stream),
        write: Box::new(write),
        finish: Box::new(move || {
            let _ = closer.shutdown(std::net::Shutdown::Write);
        }),
    })
}

/// The pipe is a file to the standard library. While the host is between two instances of the
/// pipe the open says "all pipe instances are busy" (231); it is tried again for a moment.
#[cfg(windows)]
fn connect(paths: &croft_core::paths::Paths) -> std::io::Result<Connection> {
    const PIPE_BUSY: i32 = 231;
    let name = croft_core::mcp::pipe_name(paths);
    let mut tries = 0;
    let pipe = loop {
        match std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&name)
        {
            Ok(pipe) => break pipe,
            Err(e) if e.raw_os_error() == Some(PIPE_BUSY) && tries < 50 => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Err(e) => return Err(e),
        }
    };
    let write = pipe.try_clone()?;
    Ok(Connection {
        read: Box::new(pipe),
        write: Box::new(write),
        // A pipe has no half-close: the agent is gone, so is the shim.
        finish: Box::new(|| std::process::exit(0)),
    })
}

fn mcp(args: Vec<String>) -> ExitCode {
    use std::io::{BufRead, BufReader, Write};

    use croft_core::api::{Keychain, Vault};
    use croft_core::mcp::TOKEN_ACCOUNT;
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
    let Ok(Connection {
        read,
        mut write,
        finish,
    }) = connect(&paths)
    else {
        return fail("Croft isn't running. Open Croft, then try again.");
    };
    let hello = serde_json::json!({ "hello": {
        "token": token,
        "agent": option(&args, "--agent", "CROFT_AGENT"),
        "field": option(&args, "--field", "CROFT_FIELD"),
    } });
    let mut read = BufReader::new(read);
    if writeln!(write, "{hello}").is_err() || write.flush().is_err() {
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
            if writeln!(write, "{line}").is_err() || write.flush().is_err() {
                break;
            }
        }
        finish();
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

/// Listens for agents: a Unix socket private to the user, or a Windows named pipe. `Err` is what
/// `croft serve` tells the user.
struct Listening {
    serving: tokio::task::JoinHandle<()>,
    /// Removes what was made (the socket file) when `croft serve` stops.
    cleanup: Box<dyn FnOnce()>,
}

#[cfg(unix)]
async fn listen<H: croft_core::mcp::Host>(
    server: std::sync::Arc<croft_core::mcp::Server<H>>,
    paths: &croft_core::paths::Paths,
    token: String,
) -> Result<Listening, &'static str> {
    use std::os::unix::fs::PermissionsExt;

    let socket = croft_core::mcp::socket_path(paths);
    // A running Croft owns the socket; a socket left by a crash only refuses the bind.
    if tokio::net::UnixStream::connect(&socket).await.is_ok() {
        return Err("Croft is already running here.");
    }
    let bound = (|| -> std::io::Result<tokio::net::UnixListener> {
        if let Some(dir) = socket.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let _ = std::fs::remove_file(&socket);
        let listener = tokio::net::UnixListener::bind(&socket)?;
        // Only this user may connect, whatever the token says.
        std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(0o600))?;
        Ok(listener)
    })();
    let Ok(listener) = bound else {
        return Err("couldn't make the agent socket.");
    };
    Ok(Listening {
        serving: tokio::spawn(server.serve(listener, token)),
        cleanup: Box::new(move || {
            let _ = std::fs::remove_file(&socket);
        }),
    })
}

/// The first instance of a pipe can only be made once, so it doubles as the "already running"
/// check.
#[cfg(windows)]
async fn listen<H: croft_core::mcp::Host>(
    server: std::sync::Arc<croft_core::mcp::Server<H>>,
    paths: &croft_core::paths::Paths,
    token: String,
) -> Result<Listening, &'static str> {
    let name = croft_core::mcp::pipe_name(paths);
    let Ok(first) = croft_core::mcp::bind_pipe(&name) else {
        return Err("Croft is already running here, or the agent pipe couldn't be made.");
    };
    Ok(Listening {
        serving: tokio::spawn(server.serve_pipe(first, name, token)),
        cleanup: Box::new(|| {}),
    })
}

/// `croft serve --headless [--field <id>]`: Croft without a window (H1, srctool/croft#221). It
/// loads the dev folders registered in `dev-sprouts.toml`, runs their sidecars when called, makes
/// a saved sprout's code run again, and serves the agent socket (the one `croft mcp` connects to)
/// with the per-user token, until Ctrl-C.
fn serve(args: Vec<String>) -> ExitCode {
    use std::time::Duration;

    use croft_core::api::Keychain;
    use croft_core::fields::Fields;
    use croft_core::headless::Headless;
    use croft_core::mcp::{self, Server};
    use croft_core::paths::Paths;

    let fail = |message: &str| {
        eprintln!("croft serve: {message}");
        ExitCode::FAILURE
    };
    if !args.iter().any(|a| a == "--headless") {
        return fail("only `croft serve --headless` is built; add --headless.");
    }
    let Ok(paths) = Paths::detect() else {
        return fail("can't find Croft's folders.");
    };
    let field = option(&args, "--field", "CROFT_FIELD").or_else(|| {
        Fields::new(paths.clone())
            .list()
            .ok()
            .and_then(|fields| fields.into_iter().next().map(|f| f.id))
    });
    let Some(field) = field else {
        return fail("there is no field yet: pass --field <id>, or open Croft once to make one.");
    };
    let Ok(token) = mcp::token(&Keychain) else {
        return fail("can't read or make Croft's token in the keychain.");
    };
    let Ok(runtime) = tokio::runtime::Runtime::new() else {
        return fail("couldn't start the runtime.");
    };
    runtime.block_on(async {
        let headless = Headless::new(paths.clone(), &field, Duration::from_millis(300));
        let server = Server::new(paths.clone(), headless.agents());
        let listening = match listen(server, &paths, token).await {
            Ok(listening) => listening,
            Err(message) => return fail(message),
        };
        let sprouts = headless.dev_sprouts().unwrap_or_default();
        eprintln!(
            "croft serve: headless in field {field}; {} dev sprout(s): {}",
            sprouts.len(),
            sprouts.join(", ")
        );
        let mut reloads = headless.reloads();
        tokio::spawn(async move {
            while let Ok(reload) = reloads.recv().await {
                eprintln!(
                    "croft serve: dev-reload {} sidecar={}",
                    reload.sprout, reload.sidecar
                );
            }
        });
        let _ = tokio::signal::ctrl_c().await;
        listening.serving.abort();
        headless.stop().await;
        (listening.cleanup)();
        ExitCode::SUCCESS
    })
}
