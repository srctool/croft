// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `sprout dev --browser`: serves a sprout's views next to the fake host and runs its
//! sidecar (US-7, ADR-44).
//!
//! The fake host's plugin API lives once, in TypeScript (`packages/fake-host`), and runs
//! in the page. This process does what a browser can't: it serves the sprout's files,
//! starts the sidecar, and relays the sidecar's JSON-RPC between its stdio (with
//! `Content-Length` framing) and a WebSocket to the page.

use std::net::SocketAddr;
use std::path::{Component, Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use axum::Router;
use axum::extract::ws::{Message as WsMessage, WebSocket, WebSocketUpgrade};
use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use croft_protocol::codec::MessageCodec;
use croft_protocol::{Message, Transport};
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::process::Command;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio_util::codec::{FramedRead, FramedWrite};

use crate::manifest::{DevManifest, ManifestError};

const SHELL_HTML: &str = include_str!("../assets/shell.html");
const MAX_FIXTURE_BYTES: u64 = 1024 * 1024;
/// Images and short clips are bigger than notes, but they travel base64 inside the config page,
/// so a single file and the whole set are capped.
const MAX_BINARY_FIXTURE_BYTES: u64 = 8 * 1024 * 1024;
const MAX_BINARY_TOTAL_BYTES: u64 = 32 * 1024 * 1024;
const MAX_FIXTURE_FILES: usize = 500;

#[derive(Debug, thiserror::Error)]
pub enum DevError {
    #[error(transparent)]
    Manifest(#[from] ManifestError),
    #[error("{0} has no views: add a [[contributes.views]] entry with an `entry`")]
    NoViews(String),
    #[error("the sprout has no view {0:?}")]
    UnknownView(String),
    #[error(
        "the fake host isn't built: {0} is missing. Run `pnpm install && pnpm -r build` in the croft repository"
    )]
    AssetsMissing(String),
    #[error("couldn't listen on 127.0.0.1:{port}: {source}")]
    Listen { port: u16, source: std::io::Error },
}

#[derive(Debug, Clone)]
pub struct DevOptions {
    /// The sprout's folder, with `sprout.toml`.
    pub sprout_dir: PathBuf,
    /// A checkout of `srctool/croft`: `packages/fake-host/dist` and `packages/sprout/dist` are served from it.
    pub assets_root: PathBuf,
    /// 0 picks a free port.
    pub port: u16,
    /// Which view to open; the first one by default.
    pub view: Option<String>,
    /// A resource URI to hand to the sprout's first opener once the view is up (`openers.handle`).
    pub open: Option<String>,
}

struct Shared {
    manifest: DevManifest,
    sprout_dir: PathBuf,
    fake_host_dir: PathBuf,
    sdk_dir: PathBuf,
    config: Value,
    nonce: AtomicU64,
}

/// A running dev server; dropping it stops it.
pub struct DevServer {
    pub addr: SocketAddr,
    pub manifest: DevManifest,
    shutdown: Option<oneshot::Sender<()>>,
    task: JoinHandle<()>,
}

impl DevServer {
    pub fn url(&self) -> String {
        format!("http://{}/", self.addr)
    }

    /// Stops the server and waits for it.
    pub async fn stop(mut self) {
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
        let _ = (&mut self.task).await;
    }
}

impl Drop for DevServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

pub async fn start(mut options: DevOptions) -> Result<DevServer, DevError> {
    // Absolute, so the storage paths handed to the sidecar don't depend on where it runs.
    if let Ok(absolute) = std::fs::canonicalize(&options.sprout_dir) {
        options.sprout_dir = absolute;
    }
    let manifest = DevManifest::read(&options.sprout_dir)?;
    let fake_host_dir = options.assets_root.join("packages/fake-host/dist");
    let sdk_dir = options.assets_root.join("packages/sprout/dist");
    for needed in [fake_host_dir.join("shell.js"), sdk_dir.join("index.js")] {
        if !needed.exists() {
            return Err(DevError::AssetsMissing(needed.display().to_string()));
        }
    }
    let view = match &options.view {
        Some(id) => manifest
            .views
            .iter()
            .find(|view| &view.id == id)
            .ok_or_else(|| DevError::UnknownView(id.clone()))?,
        None => manifest
            .views
            .first()
            .ok_or_else(|| DevError::NoViews(manifest.id.clone()))?,
    };

    // Where the sprout may keep files: next to it, ignored by git, like a real storage folder.
    let storage = options.sprout_dir.join(".croft-dev");
    let (data_dir, cache_dir) = (storage.join("data"), storage.join("cache"));
    let _ = std::fs::create_dir_all(&data_dir);
    let _ = std::fs::create_dir_all(&cache_dir);

    if manifest.sidecar && manifest.sidecar_command.is_none() {
        eprintln!(
            "warning: {} declares a sidecar but has no command for {}; running without it",
            manifest.id,
            crate::manifest::current_target()
        );
    }
    let fixtures = read_fixtures(&options.sprout_dir.join("dev/project"));
    let config = json!({
        "manifest": manifest,
        "files": fixtures.text,
        "binaryFiles": fixtures.binary,
        "storagePath": data_dir.display().to_string(),
        "cachePath": cache_dir.display().to_string(),
        "viewUrl": format!("/sprout/{}", view.entry.trim_start_matches('/')),
        "sidecarUrl": manifest.sidecar_command.as_ref().map(|_| "/__croft/sidecar"),
        "open": options.open,
    });

    let shared = Arc::new(Shared {
        manifest: manifest.clone(),
        sprout_dir: options.sprout_dir.clone(),
        fake_host_dir,
        sdk_dir,
        config,
        nonce: AtomicU64::new(1),
    });
    let app = Router::new()
        .route("/", get(shell_page))
        .route("/__croft/config.json", get(config_json))
        .route("/__croft/sidecar", get(sidecar_socket))
        .route("/__croft/fake-host/{*path}", get(fake_host_file))
        .route("/__croft/sprout/{*path}", get(sdk_file))
        .route("/sprout/{*path}", get(sprout_file))
        .with_state(shared);

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", options.port))
        .await
        .map_err(|source| DevError::Listen {
            port: options.port,
            source,
        })?;
    let addr = listener.local_addr().map_err(|source| DevError::Listen {
        port: options.port,
        source,
    })?;
    let (shutdown, stopped) = oneshot::channel::<()>();
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app)
            .with_graceful_shutdown(async {
                let _ = stopped.await;
            })
            .await;
    });
    Ok(DevServer {
        addr,
        manifest,
        shutdown: Some(shutdown),
        task,
    })
}

/// Runs the dev server until Ctrl-C, opening the page in the default browser if asked.
pub async fn run(options: DevOptions, open: bool) -> Result<(), DevError> {
    let server = start(options).await?;
    let url = server.url();
    println!(
        "{} {}: fake host at {url}",
        server.manifest.name, server.manifest.version
    );
    println!(
        "permissions: {}",
        if server.manifest.permissions.is_empty() {
            "none declared".to_owned()
        } else {
            server.manifest.permissions.join(", ")
        }
    );
    println!("Press Ctrl-C to stop.");
    if open {
        open_browser(&url);
    }
    let _ = tokio::signal::ctrl_c().await;
    server.stop().await;
    Ok(())
}

fn open_browser(url: &str) {
    let result = if cfg!(target_os = "macos") {
        std::process::Command::new("open").arg(url).spawn()
    } else if cfg!(target_os = "windows") {
        std::process::Command::new("cmd")
            .args(["/c", "start", "", url])
            .spawn()
    } else {
        std::process::Command::new("xdg-open").arg(url).spawn()
    };
    if result.is_err() {
        eprintln!("couldn't open a browser; open {url} yourself");
    }
}

/// What `dev/project` seeds: text files as they are, anything else as base64.
struct Fixtures {
    text: serde_json::Map<String, Value>,
    binary: serde_json::Map<String, Value>,
}

/// The files under `dev/project`, as `path inside the project` to content. A file that is valid
/// UTF-8 is text; any other (an image, a video) is kept as base64 so a media sprout can be tried.
fn read_fixtures(dir: &Path) -> Fixtures {
    fn walk(root: &Path, dir: &Path, out: &mut Fixtures, binary_bytes: &mut u64) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            if out.text.len() + out.binary.len() >= MAX_FIXTURE_FILES {
                return;
            }
            let path = entry.path();
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                walk(root, &path, out, binary_bytes);
                continue;
            }
            if meta.len() > MAX_BINARY_FIXTURE_BYTES {
                continue;
            }
            let (Ok(bytes), Ok(relative)) = (std::fs::read(&path), path.strip_prefix(root)) else {
                continue;
            };
            let name: Vec<_> = relative
                .components()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .collect();
            let name = name.join("/");
            match String::from_utf8(bytes) {
                Ok(text) if meta.len() <= MAX_FIXTURE_BYTES => {
                    out.text.insert(name, Value::String(text));
                }
                Ok(_) => {}
                Err(error) => {
                    let bytes = error.into_bytes();
                    if *binary_bytes + meta.len() <= MAX_BINARY_TOTAL_BYTES {
                        *binary_bytes += meta.len();
                        out.binary.insert(name, Value::String(BASE64.encode(bytes)));
                    }
                }
            }
        }
    }
    let mut out = Fixtures {
        text: serde_json::Map::new(),
        binary: serde_json::Map::new(),
    };
    walk(dir, dir, &mut out, &mut 0);
    out
}

// ---- HTTP ---------------------------------------------------------------------------------

fn response(status: StatusCode, content_type: &str, body: impl Into<axum::body::Body>) -> Response {
    let mut response = (status, body.into()).into_response();
    let headers = response.headers_mut();
    if let Ok(value) = HeaderValue::from_str(content_type) {
        headers.insert(header::CONTENT_TYPE, value);
    }
    // A sandboxed frame has an opaque origin, so its module scripts are fetched with CORS.
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        HeaderValue::from_static("*"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

fn not_found() -> Response {
    response(
        StatusCode::NOT_FOUND,
        "text/plain; charset=utf-8",
        "Not found",
    )
}

async fn shell_page() -> Response {
    response(StatusCode::OK, "text/html; charset=utf-8", SHELL_HTML)
}

async fn config_json(State(shared): State<Arc<Shared>>) -> Response {
    response(
        StatusCode::OK,
        "application/json",
        shared.config.to_string(),
    )
}

async fn fake_host_file(
    State(shared): State<Arc<Shared>>,
    UrlPath(path): UrlPath<String>,
) -> Response {
    static_file(&shared.fake_host_dir, &path)
        .await
        .unwrap_or_else(not_found)
}

async fn sdk_file(State(shared): State<Arc<Shared>>, UrlPath(path): UrlPath<String>) -> Response {
    static_file(&shared.sdk_dir, &path)
        .await
        .unwrap_or_else(not_found)
}

/// The sprout's own files. HTML gets an import map (so `@srctool/sprout` resolves in the
/// browser) and a CSP close to the real host's: own origin only, no network (ADR-18).
async fn sprout_file(
    State(shared): State<Arc<Shared>>,
    UrlPath(path): UrlPath<String>,
) -> Response {
    let Some(file) = resolve(&shared.sprout_dir, &path).await else {
        return not_found();
    };
    let Ok(bytes) = tokio::fs::read(&file).await else {
        return not_found();
    };
    let content_type = content_type(&file);
    if !content_type.starts_with("text/html") {
        return response(StatusCode::OK, content_type, bytes);
    }
    let nonce = format!(
        "{:x}{:x}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or_default(),
        shared.nonce.fetch_add(1, Ordering::Relaxed)
    );
    let html = inject_import_map(&String::from_utf8_lossy(&bytes), &nonce);
    let mut response = response(StatusCode::OK, content_type, html);
    let csp = format!(
        "default-src 'none'; script-src 'self' 'nonce-{nonce}'; style-src 'self' 'unsafe-inline'; \
         img-src 'self' data: blob:; media-src 'self' blob:; font-src 'self'; connect-src 'none'; \
         base-uri 'none'; form-action 'none'"
    );
    if let Ok(value) = HeaderValue::from_str(&csp) {
        response
            .headers_mut()
            .insert(header::CONTENT_SECURITY_POLICY, value);
    }
    response
}

fn inject_import_map(html: &str, nonce: &str) -> String {
    let tag = format!(
        "<script type=\"importmap\" nonce=\"{nonce}\">{{\"imports\":{{\"@srctool/sprout\":\"/__croft/sprout/index.js\"}}}}</script>"
    );
    let lower = html.to_ascii_lowercase();
    match lower.find("<head>").map(|at| at + "<head>".len()) {
        Some(at) => format!("{}{tag}{}", &html[..at], &html[at..]),
        None => format!("{tag}{html}"),
    }
}

async fn static_file(root: &Path, relative: &str) -> Option<Response> {
    let file = resolve(root, relative).await?;
    let bytes = tokio::fs::read(&file).await.ok()?;
    Some(response(StatusCode::OK, content_type(&file), bytes))
}

/// A file inside `root`: no `..`, no dotfiles, no `node_modules`, and no symlink out.
async fn resolve(root: &Path, relative: &str) -> Option<PathBuf> {
    let mut joined = root.to_path_buf();
    for part in Path::new(relative).components() {
        match part {
            Component::Normal(name) => {
                let name = name.to_string_lossy();
                if name.starts_with('.') || name == "node_modules" {
                    return None;
                }
                joined.push(&*name);
            }
            _ => return None,
        }
    }
    let canonical = tokio::fs::canonicalize(&joined).await.ok()?;
    let root = tokio::fs::canonicalize(root).await.ok()?;
    (canonical.starts_with(&root) && canonical.is_file()).then_some(canonical)
}

fn content_type(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
    {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "map" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "txt" | "md" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

// ---- Sidecar relay ------------------------------------------------------------------------

async fn sidecar_socket(State(shared): State<Arc<Shared>>, upgrade: WebSocketUpgrade) -> Response {
    let Some(command) = shared.manifest.sidecar_command.clone() else {
        return not_found();
    };
    let dir = shared.sprout_dir.clone();
    upgrade.on_upgrade(move |socket| relay(socket, command, dir))
}

/// Starts the sidecar and passes JSON-RPC between its stdio and the page, until either ends.
async fn relay(socket: WebSocket, command: Vec<String>, dir: PathBuf) {
    let Some((program, args)) = command.split_first() else {
        return;
    };
    let spawned = Command::new(program)
        .args(args)
        .current_dir(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        // Sidecar logs go to this terminal; stdout carries the protocol.
        .stderr(Stdio::inherit())
        .kill_on_drop(true)
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(error) => {
            eprintln!(
                "couldn't start the sidecar `{}`: {error}",
                command.join(" ")
            );
            return;
        }
    };
    let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        return;
    };
    let mut to_sidecar = FramedWrite::new(stdin, MessageCodec::default());
    let mut from_sidecar = FramedRead::new(stdout, MessageCodec::default());
    let (mut to_page, mut from_page) = socket.split();

    loop {
        tokio::select! {
            item = from_sidecar.next() => match item {
                Some(Ok(Ok(message))) => {
                    let text = message.to_value().to_string();
                    if to_page.send(WsMessage::Text(text.into())).await.is_err() {
                        break;
                    }
                }
                Some(Ok(Err(bad))) => eprintln!("the sidecar sent a message that isn't JSON-RPC: {}", bad.error),
                Some(Err(error)) => {
                    eprintln!("the sidecar's framing is broken: {error}");
                    break;
                }
                None => break,
            },
            incoming = from_page.next() => match incoming {
                Some(Ok(WsMessage::Text(text))) => {
                    let Ok(value) = serde_json::from_str::<Value>(text.as_str()) else {
                        continue;
                    };
                    match Message::from_value(value, Transport::View) {
                        Ok(message) => {
                            if to_sidecar.send(message).await.is_err() {
                                break;
                            }
                        }
                        Err(bad) => eprintln!("the page sent a message that isn't JSON-RPC: {}", bad.error),
                    }
                }
                Some(Ok(WsMessage::Close(_))) | None | Some(Err(_)) => break,
                Some(Ok(_)) => {}
            },
        }
    }
    // Dropping the child kills it; the page asked for shutdown and exit first if it could.
    let _ = to_page.close().await;
}
