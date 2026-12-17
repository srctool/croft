// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! L2-4a spike (ADR-65): a sandboxed sprout frame plays and seeks a video that the host serves with
//! Range requests on `sprout://<id>/.croft/stream/<token>`. The page reports what it saw, the host
//! adds the ranges it was asked for, and the process exits 0 only if the video really seeked.
//! Throwaway code: nothing here is a design.

use std::sync::Mutex;

use croft_core::serve;
use serde_json::{Value, json};
use tauri::{AppHandle, State, http};

const ID: &str = "spike.streams";
const CLIP: &[u8] = include_bytes!("../fixture/clip.mp4");
/// The most one 206 carries, so a seek can't be served out of one whole-file answer.
const CHUNK: usize = 256 * 1024;

const VIEW: &str = include_str!("../ui/view.html");
const VIEW_JS: &str = include_str!("../ui/view.js");

/// What the webview asked for, in order.
#[derive(Default)]
struct Asked {
    /// The stream route's ranges.
    ranges: Mutex<Vec<Value>>,
    /// The first few URIs exactly as the handler got them.
    uris: Mutex<Vec<String>>,
}

/// The part of the clip a `Range` header names, as inclusive bounds. `None`: not satisfiable (or
/// not a single byte range, which no media player sends).
fn range(header: &str, len: usize) -> Option<(usize, usize)> {
    let (from, to) = header.strip_prefix("bytes=")?.split_once('-')?;
    let (start, end) = match (from.parse::<usize>(), to.parse::<usize>()) {
        (Ok(start), Ok(end)) => (start, end.min(len.checked_sub(1)?)),
        (Ok(start), Err(_)) if to.is_empty() => (start, len.checked_sub(1)?),
        (Err(_), Ok(last)) if from.is_empty() && last > 0 => {
            (len.saturating_sub(last), len.checked_sub(1)?)
        }
        _ => return None,
    };
    (start <= end && start < len).then_some((start, end.min(start + CHUNK - 1)))
}

fn stream(request: &http::Request<Vec<u8>>, asked: &Asked) -> http::Response<Vec<u8>> {
    let header = request
        .headers()
        .get("range")
        .and_then(|value| value.to_str().ok());
    let base = http::Response::builder()
        .header("Content-Type", "video/mp4")
        .header("Content-Security-Policy", serve::policy(ID))
        .header("Access-Control-Allow-Origin", "*")
        .header("Accept-Ranges", "bytes")
        .header("Cache-Control", "no-store");
    let (status, builder, body) = match header.map(|h| range(h, CLIP.len())) {
        None => (
            200,
            base.header("Content-Length", CLIP.len()),
            CLIP.to_vec(),
        ),
        Some(Some((start, end))) => (
            206,
            base.header(
                "Content-Range",
                format!("bytes {start}-{end}/{}", CLIP.len()),
            )
            .header("Content-Length", end - start + 1),
            CLIP[start..=end].to_vec(),
        ),
        Some(None) => (
            416,
            base.header("Content-Range", format!("bytes */{}", CLIP.len())),
            Vec::new(),
        ),
    };
    if let Ok(mut list) = asked.ranges.lock() {
        list.push(json!({ "range": header, "status": status, "bytes": body.len() }));
    }
    builder.status(status).body(body).unwrap_or_default()
}

/// The URI in the form `serve::parse_url` reads. On Windows wry hands the handler
/// `sprout://localhost/<id>/<path>` for a frame's `http://sprout.localhost/<id>/<path>`.
fn sprout_uri(uri: &str) -> String {
    uri.replacen("sprout://localhost/", "sprout://", 1)
}

fn respond(request: &http::Request<Vec<u8>>, asked: &Asked) -> http::Response<Vec<u8>> {
    let raw = request.uri().to_string();
    if let Ok(mut list) = asked.uris.lock()
        && list.len() < 4
    {
        list.push(raw.clone());
    }
    let path = serve::parse_url(&sprout_uri(&raw))
        .filter(|target| target.id == ID)
        .map(|target| target.path);
    let (body, mime) = match path.as_deref() {
        Some(".croft/stream/spike") => return stream(request, asked),
        Some("view.html") => (VIEW, "text/html; charset=utf-8"),
        Some("view.js") => (VIEW_JS, "text/javascript; charset=utf-8"),
        _ => ("", "text/plain"),
    };
    http::Response::builder()
        .status(if body.is_empty() { 404 } else { 200 })
        .header("Content-Type", mime)
        .header("Content-Security-Policy", serve::policy(ID))
        .header("Access-Control-Allow-Origin", "*")
        .body(body.as_bytes().to_vec())
        .unwrap_or_default()
}

/// Adds a summary of the ranges asked for to the page's result, writes it where CI collects it, and quits:
/// 0 when every seek landed and at least one 206 was served, 1 otherwise.
#[tauri::command]
fn finish(app: AppHandle, asked: State<'_, std::sync::Arc<Asked>>, mut result: Value) {
    let requests = asked
        .ranges
        .lock()
        .map(|list| list.clone())
        .unwrap_or_default();
    result["uris"] = asked
        .uris
        .lock()
        .map(|list| list.clone())
        .unwrap_or_default()
        .into();
    let ranged = requests.iter().filter(|r| r["status"] == 206).count();
    let pass = ranged > 0 && result["pass"] == true;
    result["pass"] = pass.into();
    result["clipBytes"] = CLIP.len().into();
    result["requests"] = json!({
        "total": requests.len(),
        "status206": ranged,
        "first": requests.iter().take(8).collect::<Vec<_>>(),
    });
    let text = serde_json::to_string_pretty(&result).unwrap_or_default();
    if let Some(path) = std::env::var_os("SPIKE_OUT") {
        let _ = std::fs::write(path, &text);
    }
    println!("SPIKE-RESULT-BEGIN\n{text}\nSPIKE-RESULT-END");
    app.exit(i32::from(!pass));
}

fn main() {
    let asked = std::sync::Arc::new(Asked::default());
    let served = asked.clone();
    let result = tauri::Builder::default()
        .manage(asked)
        .register_uri_scheme_protocol("sprout", move |_ctx, request| respond(&request, &served))
        .invoke_handler(tauri::generate_handler![finish])
        .run(tauri::generate_context!());
    if let Err(err) = result {
        eprintln!("spike failed to start: {err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fr25_the_windows_form_of_a_uri_names_the_sprout_not_localhost() {
        for uri in [
            "sprout://localhost/spike.streams/view.html",
            "sprout://spike.streams/view.html",
        ] {
            let target = serve::parse_url(&sprout_uri(uri)).expect("a sprout URI");
            assert_eq!(
                (target.id.as_str(), target.path.as_str()),
                (ID, "view.html")
            );
        }
    }

    #[test]
    fn fr49_range_headers_name_a_bounded_part_of_the_clip() {
        let len = 1_000_000;
        for (header, want) in [
            ("bytes=0-1", Some((0, 1))),
            ("bytes=0-", Some((0, CHUNK - 1))),
            ("bytes=999000-", Some((999_000, 999_999))),
            ("bytes=999000-2000000", Some((999_000, 999_999))),
            ("bytes=-100", Some((999_900, 999_999))),
            ("bytes=1000000-", None),
            ("bytes=5-4", None),
            ("bytes=-0", None),
            ("bytes=a-b", None),
            ("items=0-1", None),
        ] {
            assert_eq!(range(header, len), want, "{header}");
        }
    }
}
