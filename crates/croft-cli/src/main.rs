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

/// The hello `croft mcp` opens with: the token, and who and where it speaks for.
fn hello(args: &[String], token: &str) -> String {
    serde_json::json!({ "hello": {
        "token": token,
        "agent": option(args, "--agent", "CROFT_AGENT"),
        "field": option(args, "--field", "CROFT_FIELD"),
    } })
    .to_string()
}

/// What the host said to the hello: `Err` is the reason to show.
fn hello_answer(answer: &str) -> Result<(), String> {
    if answer.contains("\"ok\"") {
        return Ok(());
    }
    Err(serde_json::from_str::<serde_json::Value>(answer)
        .ok()
        .and_then(|v| v.get("reason").and_then(|r| r.as_str().map(str::to_owned)))
        .unwrap_or_else(|| "Croft refused the connection.".to_owned()))
}

/// The token and the data folders `croft mcp` needs, or what to tell the user.
fn mcp_setup() -> Result<(croft_core::paths::Paths, String), &'static str> {
    use croft_core::api::{Keychain, Vault};
    use croft_core::mcp::TOKEN_ACCOUNT;

    let paths = croft_core::paths::Paths::from_env().map_err(|_| "can't find Croft's folders.")?;
    let Ok(Some(token)) = Keychain.get(TOKEN_ACCOUNT) else {
        return Err("Croft hasn't made its token yet. Open Croft once, then try again.");
    };
    Ok((paths, token))
}

/// `croft mcp`: stdin and stdout of the agent, carried to the host's agent socket. stdout belongs
/// to the protocol; the agent shows stderr.
#[cfg(unix)]
fn mcp(args: Vec<String>) -> ExitCode {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;

    let fail = |message: &str| {
        eprintln!("croft mcp: {message}");
        ExitCode::FAILURE
    };
    let (paths, token) = match mcp_setup() {
        Ok(setup) => setup,
        Err(message) => return fail(message),
    };
    let Ok(stream) = UnixStream::connect(croft_core::mcp::socket_path(&paths)) else {
        return fail("Croft isn't running. Open Croft, then try again.");
    };
    let Ok(mut write) = stream.try_clone() else {
        return fail("couldn't use the socket.");
    };
    let mut read = BufReader::new(stream);
    if writeln!(write, "{}", hello(&args, &token)).is_err() {
        return fail("Croft closed the connection.");
    }
    let mut answer = String::new();
    if read.read_line(&mut answer).is_err() {
        return fail("Croft closed the connection.");
    }
    if let Err(reason) = hello_answer(&answer) {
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

/// The same on Windows, over the named pipe. It is async on purpose: a pipe opened the plain way
/// serializes a read and a write on one handle, so a thread reading the host's answer would block
/// the thread writing the agent's next request (the two would wait for each other forever).
#[cfg(windows)]
fn mcp(args: Vec<String>) -> ExitCode {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::windows::named_pipe::ClientOptions;

    /// What Windows says while the host is between two instances of the pipe.
    const PIPE_BUSY: i32 = 231;

    let fail = |message: &str| {
        eprintln!("croft mcp: {message}");
        ExitCode::FAILURE
    };
    let (paths, token) = match mcp_setup() {
        Ok(setup) => setup,
        Err(message) => return fail(message),
    };
    let Ok(runtime) = tokio::runtime::Runtime::new() else {
        return fail("couldn't start the runtime.");
    };
    runtime.block_on(async {
        let name = croft_core::mcp::pipe_name(&paths);
        let mut tries = 0;
        let client = loop {
            match ClientOptions::new().open(&name) {
                Ok(client) => break client,
                Err(e) if e.raw_os_error() == Some(PIPE_BUSY) && tries < 50 => {
                    tries += 1;
                    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                }
                Err(_) => return fail("Croft isn't running. Open Croft, then try again."),
            }
        };
        let (read, mut write) = tokio::io::split(client);
        let mut read = BufReader::new(read);
        let line = format!("{}\n", hello(&args, &token));
        if write.write_all(line.as_bytes()).await.is_err() {
            return fail("Croft closed the connection.");
        }
        let mut answer = String::new();
        if read.read_line(&mut answer).await.is_err() {
            return fail("Croft closed the connection.");
        }
        if let Err(reason) = hello_answer(&answer) {
            return fail(&reason);
        }
        // Agent to Croft and Croft to the agent at once; either side closing ends both.
        let upstream = async {
            let _ = tokio::io::copy(&mut tokio::io::stdin(), &mut write).await;
        };
        let downstream = async {
            let _ = tokio::io::copy(&mut read, &mut tokio::io::stdout()).await;
        };
        tokio::select! { () = upstream => {}, () = downstream => {} }
        ExitCode::SUCCESS
    })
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
    let Ok(paths) = Paths::from_env() else {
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
