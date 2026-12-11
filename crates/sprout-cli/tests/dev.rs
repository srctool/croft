// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! US-7: `sprout dev --browser` serves a sprout's views next to the fake host and runs its
//! sidecar. The browser is played by a raw HTTP client and a WebSocket client; the sidecar is
//! the Rust sample from `srctool-sprout`, so this also checks the two ends of the protocol
//! against each other.

use std::path::{Path, PathBuf};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use sprout_cli::dev::{self, DevError, DevOptions, DevServer};
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;

/// A repository checkout with the packages "built": the server only needs these files to exist.
fn fake_assets() -> TempDir {
    let root = tempfile::tempdir().expect("tempdir");
    for (dir, file) in [
        ("packages/fake-host/dist", "shell.js"),
        ("packages/sprout/dist", "index.js"),
    ] {
        std::fs::create_dir_all(root.path().join(dir)).expect("mkdir");
        std::fs::write(root.path().join(dir).join(file), format!("// {file}\n")).expect("write");
    }
    root
}

fn write(root: &Path, path: &str, text: &str) {
    write_bytes(root, path, text.as_bytes());
}

fn write_bytes(root: &Path, path: &str, bytes: &[u8]) {
    let path = root.join(path);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    std::fs::write(path, bytes).expect("write");
}

const VIEW: &str = "<!doctype html>\n<html><head><title>Notes</title></head><body><script type=\"module\" src=\"main.js\"></script></body></html>\n";

fn sprout_dir(sidecar: Option<&str>) -> TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut manifest = String::from(
        "id = \"srctool.sample\"\nname = \"Sample\"\nversion = \"0.1.0\"\napi = \"^0.2\"\nlicense = \"MIT\"\n\n[[parts]]\nid = \"main\"\npermissions = { fs = { read = [\"project\"] } }\n\n[[contributes.views]]\nid = \"main\"\npart = \"main\"\nentry = \"views/index.html\"\n",
    );
    if let Some(command) = sidecar {
        manifest.push_str(&format!("\n[sidecar]\ncommand = {command:?}\n"));
    }
    write(dir.path(), "sprout.toml", &manifest);
    write(dir.path(), "views/index.html", VIEW);
    write(dir.path(), "views/main.js", "export const hi = 1;\n");
    write(dir.path(), "dev/project/notes/a.md", "# A\n");
    write(dir.path(), ".secret", "no");
    write(dir.path(), "node_modules/dep/index.js", "no");
    dir
}

async fn start(sprout: &Path, assets: &Path) -> DevServer {
    dev::start(DevOptions {
        sprout_dir: sprout.to_owned(),
        assets_root: assets.to_owned(),
        port: 0,
        view: None,
        open: None,
    })
    .await
    .expect("starts")
}

struct Reply {
    status: u16,
    headers: String,
    body: String,
}

impl Reply {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.lines().find_map(|line| {
            line.to_ascii_lowercase()
                .starts_with(&format!("{name}:"))
                .then(|| line[name.len() + 1..].trim())
        })
    }
}

async fn get(server: &DevServer, path: &str) -> Reply {
    let mut stream = TcpStream::connect(server.addr).await.expect("connect");
    let request = format!(
        "GET {path} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
        server.addr
    );
    stream.write_all(request.as_bytes()).await.expect("write");
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).await.expect("read");
    let text = String::from_utf8_lossy(&raw).into_owned();
    let (head, body) = text.split_once("\r\n\r\n").expect("a response");
    let (status_line, headers) = head.split_once("\r\n").unwrap_or((head, ""));
    Reply {
        status: status_line
            .split_whitespace()
            .nth(1)
            .and_then(|code| code.parse().ok())
            .expect("status"),
        headers: headers.to_owned(),
        body: body.to_owned(),
    }
}

#[tokio::test]
async fn us7_the_server_serves_the_shell_the_config_and_the_sprouts_views() {
    let assets = fake_assets();
    let sprout = sprout_dir(None);
    let server = start(sprout.path(), assets.path()).await;

    let page = get(&server, "/").await;
    assert_eq!(page.status, 200);
    assert!(page.body.contains("/__croft/fake-host/shell.js"));
    assert!(page.body.contains("importmap"));

    let config: Value =
        serde_json::from_str(&get(&server, "/__croft/config.json").await.body).expect("json");
    assert_eq!(config["manifest"]["id"], "srctool.sample");
    assert_eq!(config["manifest"]["permissions"], json!(["fs.read"]));
    assert_eq!(config["viewUrl"], "/sprout/views/index.html");
    assert_eq!(config["sidecarUrl"], Value::Null);
    assert_eq!(config["files"], json!({ "notes/a.md": "# A\n" }));
    assert!(Path::new(config["storagePath"].as_str().expect("path")).is_absolute());

    assert_eq!(
        get(&server, "/__croft/fake-host/shell.js").await.body,
        "// shell.js\n"
    );
    assert_eq!(
        get(&server, "/__croft/sprout/index.js").await.body,
        "// index.js\n"
    );
    server.stop().await;
}

#[tokio::test]
async fn us7_binary_fixtures_are_seeded_as_base64_beside_the_text_ones() {
    let assets = fake_assets();
    let sprout = sprout_dir(None);
    // Not UTF-8, so `read_to_string` would skip it: a PNG signature start and a NUL.
    write_bytes(
        sprout.path(),
        "dev/project/img/pixel.png",
        &[0x89, 0x50, 0x4e, 0x47, 0x00, 0xff],
    );
    let server = start(sprout.path(), assets.path()).await;
    let config: Value =
        serde_json::from_str(&get(&server, "/__croft/config.json").await.body).expect("json");
    assert_eq!(config["files"], json!({ "notes/a.md": "# A\n" }));
    assert_eq!(
        config["binaryFiles"],
        json!({ "img/pixel.png": "iVBORwD/" })
    );
    server.stop().await;
}

#[tokio::test]
async fn us7_the_view_csp_allows_the_blob_urls_the_fake_host_gives_for_media() {
    // `fs.streamUrl` in the fake host returns a `blob:` URL, so images and media must allow it;
    // nothing wider (no http origin, no network) is allowed (ADR-18).
    let assets = fake_assets();
    let sprout = sprout_dir(None);
    let server = start(sprout.path(), assets.path()).await;
    let view = get(&server, "/sprout/views/index.html").await;
    let csp = view.header("content-security-policy").expect("a CSP");
    assert!(csp.contains("img-src 'self' data: blob:;"), "{csp}");
    assert!(csp.contains("media-src 'self' blob:;"), "{csp}");
    assert!(!csp.contains("http:"), "{csp}");
    assert!(csp.contains("connect-src 'none'"), "{csp}");
    server.stop().await;
}

#[tokio::test]
async fn us7_html_gets_an_import_map_and_a_strict_csp_and_every_file_allows_cors() {
    let assets = fake_assets();
    let sprout = sprout_dir(None);
    let server = start(sprout.path(), assets.path()).await;

    let view = get(&server, "/sprout/views/index.html").await;
    assert_eq!(view.status, 200);
    assert!(
        view.body
            .contains("\"@srctool/sprout\":\"/__croft/sprout/index.js\"")
    );
    // The import map comes first, so it applies to the module scripts after it.
    assert!(view.body.find("importmap") < view.body.find("main.js"));
    let csp = view.header("content-security-policy").expect("a CSP");
    assert!(csp.contains("connect-src 'none'"), "{csp}");
    assert!(csp.contains("default-src 'none'"), "{csp}");
    let nonce = csp
        .split("'nonce-")
        .nth(1)
        .and_then(|rest| rest.split('\'').next())
        .expect("a nonce");
    assert!(view.body.contains(&format!("nonce=\"{nonce}\"")));

    // A sandboxed frame has an opaque origin, so its module scripts need CORS.
    let script = get(&server, "/sprout/views/main.js").await;
    assert_eq!(script.header("access-control-allow-origin"), Some("*"));
    assert!(
        script
            .header("content-type")
            .expect("type")
            .starts_with("text/javascript")
    );
    assert_eq!(view.header("access-control-allow-origin"), Some("*"));
    server.stop().await;
}

#[tokio::test]
async fn us7_the_server_only_serves_files_inside_the_sprout() {
    let assets = fake_assets();
    let sprout = sprout_dir(None);
    let server = start(sprout.path(), assets.path()).await;
    for path in [
        "/sprout/.secret",
        "/sprout/node_modules/dep/index.js",
        "/sprout/../sprout.toml",
        "/sprout/%2e%2e/sprout.toml",
        "/sprout/views",
        "/sprout/nope.js",
        "/__croft/sprout/../fake-host/dist/shell.js",
        "/__croft/fake-host/..%2f..%2fsprout.toml",
    ] {
        assert_eq!(get(&server, path).await.status, 404, "{path}");
    }
    server.stop().await;
}

#[tokio::test]
async fn us7_a_sprout_without_views_or_with_unbuilt_assets_says_what_to_do() {
    let assets = fake_assets();
    let empty = tempfile::tempdir().expect("tempdir");
    write(
        empty.path(),
        "sprout.toml",
        "id = \"a.b\"\nname = \"B\"\nversion = \"1.0.0\"\napi = \"^0.2\"\nlicense = \"MIT\"\n",
    );
    let error = dev::start(DevOptions {
        sprout_dir: empty.path().to_owned(),
        assets_root: assets.path().to_owned(),
        port: 0,
        view: None,
        open: None,
    })
    .await
    .err()
    .expect("no views");
    assert!(matches!(error, DevError::NoViews(_)), "{error}");

    let sprout = sprout_dir(None);
    let error = dev::start(DevOptions {
        sprout_dir: sprout.path().to_owned(),
        assets_root: assets.path().to_owned(),
        port: 0,
        view: Some("other".into()),
        open: None,
    })
    .await
    .err()
    .expect("unknown view");
    assert!(matches!(error, DevError::UnknownView(_)), "{error}");

    let unbuilt = tempfile::tempdir().expect("tempdir");
    let error = dev::start(DevOptions {
        sprout_dir: sprout.path().to_owned(),
        assets_root: unbuilt.path().to_owned(),
        port: 0,
        view: None,
        open: None,
    })
    .await
    .err()
    .expect("not built");
    assert!(error.to_string().contains("pnpm -r build"), "{error}");

    let missing = dev::start(DevOptions {
        sprout_dir: PathBuf::from("/definitely/not/here"),
        assets_root: assets.path().to_owned(),
        port: 0,
        view: None,
        open: None,
    })
    .await
    .err()
    .expect("no manifest");
    assert!(missing.to_string().contains("sprout.toml"), "{missing}");
}

/// `cargo test` builds the examples into `target/<profile>/examples`; where the test binary
/// sits relative to that depends on cargo's build-dir layout, so look in every ancestor.
fn sample_sidecar() -> PathBuf {
    let name = format!("sample_sidecar{}", std::env::consts::EXE_SUFFIX);
    let exe = std::env::current_exe().expect("test binary path");
    exe.ancestors()
        .map(|dir| dir.join("examples").join(&name))
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| {
            panic!(
                "build the example first (`cargo test --workspace`); looked above {}",
                exe.display()
            )
        })
}

type Socket = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<TcpStream>>;

async fn send(socket: &mut Socket, value: Value) {
    socket
        .send(Message::Text(value.to_string().into()))
        .await
        .expect("send");
}

async fn recv(socket: &mut Socket) -> Value {
    loop {
        let message = tokio::time::timeout(Duration::from_secs(10), socket.next())
            .await
            .expect("an answer in time")
            .expect("open")
            .expect("ws");
        if let Message::Text(text) = message {
            return serde_json::from_str(text.as_str()).expect("json");
        }
    }
}

#[tokio::test]
async fn us7_the_relay_runs_the_sidecar_and_passes_json_rpc_both_ways() {
    let assets = fake_assets();
    let sprout = sprout_dir(Some(&sample_sidecar().display().to_string()));
    let server = start(sprout.path(), assets.path()).await;
    let config: Value =
        serde_json::from_str(&get(&server, "/__croft/config.json").await.body).expect("json");
    assert_eq!(config["sidecarUrl"], "/__croft/sidecar");

    let (mut socket, _) =
        tokio_tungstenite::connect_async(format!("ws://{}/__croft/sidecar", server.addr))
            .await
            .expect("websocket");

    // The page plays the host: initialize first, as the real host does.
    send(
        &mut socket,
        json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "apiVersion": "0.1.0", "sprout": { "id": "srctool.sample", "version": "0.1.0" },
            "field": { "id": "software" }, "device": { "id": "local" }, "locale": "id-ID", "theme": {} } }),
    )
    .await;
    assert_eq!(
        recv(&mut socket).await,
        json!({ "jsonrpc": "2.0", "id": 1, "result": { "capabilities": { "notes": true } } })
    );
    send(&mut socket, json!({ "method": "initialized" })).await;

    // A request without "jsonrpc", as a view's bridge may send it, is accepted.
    send(&mut socket, json!({ "id": 2, "method": "notes.count" })).await;
    assert_eq!(
        recv(&mut socket).await,
        json!({ "jsonrpc": "2.0", "id": 2, "result": { "count": 3 } })
    );

    // The sidecar asks the page for a file; the page answers.
    send(&mut socket, json!({ "jsonrpc": "2.0", "id": 3, "method": "notes.read", "params": { "uri": "croft://local/demo/notes/a.md" } })).await;
    let ask = recv(&mut socket).await;
    assert_eq!(ask["method"], "fs.read");
    assert_eq!(
        ask["params"],
        json!({ "uri": "croft://local/demo/notes/a.md" })
    );
    send(&mut socket, json!({ "jsonrpc": "2.0", "id": ask["id"], "result": { "content": "# A\n", "encoding": "utf8" } })).await;
    assert_eq!(
        recv(&mut socket).await,
        json!({ "jsonrpc": "2.0", "id": 3, "result": { "content": "# A\n", "encoding": "utf8" } })
    );

    send(
        &mut socket,
        json!({ "jsonrpc": "2.0", "id": 4, "method": "shutdown" }),
    )
    .await;
    assert_eq!(
        recv(&mut socket).await,
        json!({ "jsonrpc": "2.0", "id": 4, "result": null })
    );
    send(&mut socket, json!({ "jsonrpc": "2.0", "method": "exit" })).await;
    server.stop().await;
}

#[tokio::test]
async fn us7_a_sprout_without_a_sidecar_has_no_relay() {
    let assets = fake_assets();
    let sprout = sprout_dir(None);
    let server = start(sprout.path(), assets.path()).await;
    assert!(
        tokio_tungstenite::connect_async(format!("ws://{}/__croft/sidecar", server.addr))
            .await
            .is_err()
    );
    server.stop().await;
}

#[test]
fn us7_declared_commands_reach_the_fake_host() {
    let manifest = sprout_cli::manifest::DevManifest::parse(
        "id = \"srctool.sample\"\nname = \"Sample\"\nversion = \"0.1.0\"\napi = \"^0.2\"\n\
         license = \"Apache-2.0\"\n\
         [[contributes.commands]]\nid = \"sample.refresh\"\npart = \"main\"\ntitle = \"Refresh\"\n",
        "sprout.toml",
    )
    .expect("valid");
    assert_eq!(
        serde_json::to_value(&manifest).expect("json")["commands"],
        json!([{ "id": "sample.refresh", "title": "Refresh" }])
    );
}

#[tokio::test]
async fn us7_layouts_openers_and_the_open_uri_reach_the_fake_host() {
    let assets = fake_assets();
    let sprout = sprout_dir(None);
    let mut manifest = std::fs::read_to_string(sprout.path().join("sprout.toml")).expect("read");
    manifest.push_str(
        "\n[[contributes.workbench.layouts]]\nid = \"grid\"\npart = \"main\"\ntitle = \"Grid\"\nviews = [\"main:main\"]\n\n[[contributes.openers]]\npart = \"main\"\nid = \"image\"\nview = \"main\"\n",
    );
    write(sprout.path(), "sprout.toml", &manifest);
    let server = dev::start(DevOptions {
        sprout_dir: sprout.path().to_owned(),
        assets_root: assets.path().to_owned(),
        port: 0,
        view: None,
        open: Some("croft://local/demo/a.png".to_owned()),
    })
    .await
    .expect("starts");
    let config: Value =
        serde_json::from_str(&get(&server, "/__croft/config.json").await.body).expect("json");
    assert_eq!(
        config["manifest"]["layouts"],
        json!([{ "id": "grid", "title": "Grid" }])
    );
    assert_eq!(
        config["manifest"]["openers"],
        json!([{ "id": "image", "view": "main" }])
    );
    assert_eq!(config["open"], json!("croft://local/demo/a.png"));
    server.stop().await;
}
