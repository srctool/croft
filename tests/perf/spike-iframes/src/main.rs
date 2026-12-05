// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! L1-2 spike. Serves `sprout://` frames from one webview, then reports the memory of the app and
//! every webview process it can find, so the cost of an extra cross-origin iframe is measurable.
//! Throwaway code: errors are printed and the process exits, nothing here is a design.

use std::collections::{HashMap, HashSet};

use serde::Serialize;
use sysinfo::{ProcessesToUpdate, System};
use tauri::{AppHandle, http};

#[derive(Serialize)]
struct Proc {
    pid: u32,
    name: String,
    rss_mb: f64,
    /// Started by this app (a descendant), as opposed to found by name (macOS XPC services).
    child: bool,
}

#[derive(Serialize)]
struct Report {
    procs: Vec<Proc>,
    total_mb: f64,
    process_count: usize,
}

fn is_webview_process(name: &str) -> bool {
    let n = name.to_lowercase();
    n.contains("webkit") || n.contains("msedgewebview2") || n.contains("webview")
}

/// The app plus its descendants plus (macOS only: WebKit runs as XPC services, not children)
/// any WebKit process. Run the spike with no other WebKit app open.
#[tauri::command]
fn report() -> Report {
    let Ok(mut sys) = System::new() else {
        return Report {
            procs: Vec::new(),
            total_mb: 0.0,
            process_count: 0,
        };
    };
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let me = std::process::id();
    let parent: HashMap<u32, u32> = sys
        .processes()
        .iter()
        .filter_map(|(p, pr)| pr.parent().map(|pp| (p.as_u32(), pp.as_u32())))
        .collect();
    let mut tree: HashSet<u32> = HashSet::from([me]);
    loop {
        let before = tree.len();
        for (child, par) in &parent {
            if tree.contains(par) {
                tree.insert(*child);
            }
        }
        if tree.len() == before {
            break;
        }
    }
    let mut procs = Vec::new();
    for (pid, pr) in sys.processes() {
        let name = pr.name().to_string_lossy().to_string();
        // Linux lists every thread as a process; count real processes only.
        if pr.thread_kind().is_some() {
            continue;
        }
        let child = tree.contains(&pid.as_u32());
        let by_name = cfg!(target_os = "macos") && is_webview_process(&name);
        if child || by_name {
            procs.push(Proc {
                pid: pid.as_u32(),
                name,
                rss_mb: pr.memory() as f64 / 1_048_576.0,
                child,
            });
        }
    }
    procs.sort_by_key(|p| p.pid);
    let total_mb = procs.iter().map(|p| p.rss_mb).sum();
    let process_count = procs.len();
    Report {
        procs,
        total_mb,
        process_count,
    }
}

/// Writes the result where CI collects it, prints it, and quits.
#[tauri::command]
fn finish(app: AppHandle, result: serde_json::Value) {
    let text = serde_json::to_string_pretty(&result).unwrap_or_default();
    if let Some(path) = std::env::var_os("SPIKE_OUT") {
        let _ = std::fs::write(path, &text);
    }
    println!("SPIKE-RESULT-BEGIN\n{text}\nSPIKE-RESULT-END");
    app.exit(0);
}

const FRAME: &str = r#"<!doctype html><meta charset="utf-8"><title>frame</title>
<script>
const q = new URLSearchParams(location.search);
const mb = Number(q.get("mb")) || 0;
const id = q.get("id") || "?";
const ballast = [];
for (let i = 0; i < mb; i++) ballast.push(new Uint8Array(1024 * 1024).fill((i % 250) + 1));
let canReadParent = false;
try { canReadParent = !!parent.document; } catch (_) {}
// Storage is per origin: a sandboxed frame (opaque origin) must be refused, and a frame that sees
// the id another sprout stored shares its origin.
let storage = "ok", previous = null;
try { previous = localStorage.getItem("last"); localStorage.setItem("last", id); }
catch (e) { storage = e.name; }
parent.postMessage({
  kind: "ready", id, origin: location.origin, href: location.href, ballastMb: ballast.length,
  canReadParent, storage, previous, opaque: location.origin === "null",
  perfMemory: typeof performance.memory === "object",
  uaMemory: typeof performance.measureUserAgentSpecificMemory,
}, "*");
</script>
<script type="module" src="module.js?id=__ID__"></script>"#;

const MODULE: &str = r#"parent.postMessage({ kind: "module-ok", id: new URL(import.meta.url).searchParams.get("id") }, "*");"#;

/// Frames come from `sprout://<id>/…` (macOS, Linux) or `http://<id>.sprout.localhost/…` /
/// `http://sprout.localhost/<id>/…` (Windows). The id is the first label or the first path segment.
fn serve(request: http::Request<Vec<u8>>) -> http::Response<Vec<u8>> {
    let uri = request.uri();
    let host = uri.host().unwrap_or("");
    let mut path = uri.path().trim_start_matches('/').to_string();
    let id = if let Some(label) = host.strip_suffix(".sprout.localhost") {
        label.to_string()
    } else if host == "sprout.localhost" || host == "localhost" {
        let (first, rest) = path.split_once('/').unwrap_or((path.as_str(), ""));
        let id = first.to_string();
        path = rest.to_string();
        id
    } else {
        host.to_string()
    };
    let (body, mime) = match path.as_str() {
        "frame.html" => (FRAME.replace("__ID__", &id), "text/html"),
        "module.js" => (MODULE.to_string(), "text/javascript"),
        _ => (String::new(), "text/plain"),
    };
    let status = if body.is_empty() { 404 } else { 200 };
    http::Response::builder()
        .status(status)
        .header("Content-Type", mime)
        .header("Access-Control-Allow-Origin", "*")
        .body(body.into_bytes())
        .unwrap_or_default()
}

fn main() {
    let result = tauri::Builder::default()
        .register_uri_scheme_protocol("sprout", |_ctx, request| serve(request))
        .invoke_handler(tauri::generate_handler![report, finish])
        .run(tauri::generate_context!());
    if let Err(err) = result {
        eprintln!("spike failed to start: {err}");
        std::process::exit(1);
    }
}
