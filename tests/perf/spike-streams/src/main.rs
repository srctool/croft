// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! L2-4a spike (ADR-65): a sandboxed sprout frame plays and seeks a video that the host serves with
//! Range requests on `sprout://<id>/.croft/stream/<token>`. The page reports what it saw, the host
//! adds the ranges it was asked for, and the process exits 0 only if the video really seeked.
//!
//! Follow-up, after Range playback failed on WebKitGTK: the frame also pulls the bytes over RPC
//! (`streams.read`, ADR-65's named fallback) and plays them from a `blob:` URL and through Media
//! Source. Throwaway code: nothing here is a design.

use std::collections::HashMap;
use std::sync::Mutex;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use croft_core::serve;
use serde_json::{Value, json};
use tauri::{AppHandle, State, http};

const ID: &str = "spike.streams";
const CLIP: &[u8] = include_bytes!("../fixture/clip.mp4");
/// The most one 206 carries, so a seek can't be served out of one whole-file answer.
const CHUNK: usize = 256 * 1024;
/// The same clip as one fragment per second, which Media Source needs (`fixture/fragment.swift`).
const FRAGMENTED: &[u8] = include_bytes!("../fixture/clip-frag.mp4");
/// What the throughput measure pulls.
const BENCH: usize = 32 * 1024 * 1024;

const VIEW: &str = include_str!("../ui/view.html");
const VIEW_JS: &str = include_str!("../ui/view.js");

/// What the webview asked for, in order.
#[derive(Default)]
struct Asked {
    /// The stream route's ranges.
    ranges: Mutex<Vec<Value>>,
    /// The first few URIs exactly as the handler got them.
    uris: Mutex<Vec<String>>,
    /// How far each pulled stream has been read.
    cursors: Mutex<HashMap<String, usize>>,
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

/// The next part of a stream: at most `max` bytes (never more than [`CHUNK`]) from `at`, and
/// whether that was the last of it. The stream id is `<source>#<n>`; `None` for an unknown source.
fn chunk(stream_id: &str, at: usize, max: usize) -> Option<(Vec<u8>, bool)> {
    let (source, _) = stream_id.split_once('#')?;
    let (clip, len) = match source {
        "progressive" => (CLIP, CLIP.len()),
        "fragmented" => (FRAGMENTED, FRAGMENTED.len()),
        "bench" => (CLIP, BENCH),
        _ => return None,
    };
    let start = at.min(len);
    let end = len.min(start + max.min(CHUNK));
    // Only the bench is longer than its clip, so it goes round it.
    let mut data = Vec::with_capacity(end - start);
    while data.len() < end - start {
        let from = (start + data.len()) % clip.len();
        let take = (end - start - data.len()).min(clip.len() - from);
        data.extend_from_slice(&clip[from..from + take]);
    }
    Some((data, end == len))
}

/// `streams.read { streamId, maxBytes }` → `{ data, done }`, with `data` in base64 as JSON-RPC
/// would carry it.
#[tauri::command]
fn stream_read(
    asked: State<'_, std::sync::Arc<Asked>>,
    stream_id: String,
    max_bytes: usize,
) -> Result<Value, String> {
    let mut cursors = asked.cursors.lock().map_err(|_| "poisoned".to_string())?;
    let at = cursors.entry(stream_id.clone()).or_default();
    let (data, done) = chunk(&stream_id, *at, max_bytes).ok_or("unknown stream")?;
    *at += data.len();
    Ok(json!({ "data": STANDARD.encode(data), "done": done }))
}

/// Adds a summary of the ranges asked for to the page's result, writes it where CI collects it, and quits:
/// 0 when both pulled methods played and seeked (and, off Linux, Range playback still does), 1
/// otherwise. Range playback is known to fail on WebKitGTK, so it is only recorded there.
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
    let range_pass = ranged > 0 && result["methods"]["range"]["pass"] == true;
    result["methods"]["range"]["pass"] = range_pass.into();
    let pass = result["methods"]["blob"]["pass"] == true
        && result["methods"]["mse"]["pass"] == true
        && (range_pass || cfg!(target_os = "linux"));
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
        .invoke_handler(tauri::generate_handler![finish, stream_read])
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
    fn fr49_pulled_chunks_add_up_to_the_stream() {
        let mut got = Vec::new();
        loop {
            let (data, done) = chunk("fragmented#1", got.len(), usize::MAX).expect("a stream");
            assert!(data.len() <= CHUNK);
            got.extend(data);
            if done {
                break;
            }
        }
        assert_eq!(got, FRAGMENTED);
        let (last, done) = chunk("bench#1", BENCH - 10, CHUNK).expect("a stream");
        assert_eq!((last.len(), done), (10, true));
        assert_eq!(chunk("other#1", 0, CHUNK), None);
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
