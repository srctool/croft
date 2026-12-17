# L2-4a spike: video Range playback from `sprout://…/.croft/stream/`

Task: L2-4a (part of #29). Code: `tests/perf/spike-streams/` (throwaway, outside the workspace). Run: `.github/workflows/spike-streams.yml`, or locally `cargo run` in the folder.

Source: ADR-65, Work Breakdown L2-4, FR-49.

## What it does

A Tauri app opens one `sandbox="allow-scripts"` frame on the `sprout` protocol, with `croft_core::serve::policy` as its CSP. The frame's `<video>` points at `.croft/stream/spike`, which answers Range requests with 206, at most 256 KiB each. The clip is 20 s of H.264 MP4 (1.2 MB) with its index at the end (`fixture/make.swift` makes it). The frame loads the metadata, seeks to 17 s, plays for a second, seeks back to 3 s and then to 10.5 s, and checks the time of the frame shown where the engine has `requestVideoFrameCallback`. The process exits 1 if any step fails or no 206 was served.

## Findings

CI run 50005008572 on srctool/croft#128 (GitHub-hosted runners, debug build).

| | macOS (WKWebView) | Windows (WebView2, Edge 158) | Linux (WebKitGTK 2.52.6, Ubuntu 26.04) |
|---|---|---|---|
| Result | **pass** | **pass** | **fail** |
| Ranges answered with 206 | 147 | 5 | 1 |
| Metadata / each seek | 235 ms / 25–213 ms | 92 ms / 13–73 ms | never loads |
| Frame origin | `sprout://spike.streams` | `http://sprout.localhost` | `sprout://spike.streams` |

**Linux.** The webview asks for one range, then the `<video>` fails with `MEDIA_ERR_SRC_NOT_SUPPORTED` (4) and WebKit's GStreamer player logs `Loading failed, error: FormatError`. The same runner decodes the clip with `gst-launch-1.0 filesrc ! decodebin` (`gstreamer1.0-libav` installed), so it isn't a missing codec. Third-party reports ([matrix-axon#1192](https://github.com/matrix-axon/matrix-axon/issues/1192), [gouri#32](https://github.com/choism4/gouri/issues/32)) say WebKitGTK's media source takes only `http`, `https` and `blob` URLs; our log doesn't show that reason itself.

**Windows.** The protocol handler receives `sprout://localhost/<id>/<path>`, not the `http://sprout.localhost/<id>/<path>` the frame asked for. `croft_core::serve::parse_url` reads that as a sprout called `localhost`; the spike rewrites the URI first. The app does not, so it very likely serves no sprout view on Windows (not run in the app itself; `--smoke` loads no sprout). To be fixed outside this task.

## Verdict

**ADR-65 fails on Linux**, so it needs a new decision before L2-4c. Never loopback. The ADR names one fallback, pull over RPC (`streams.read { streamId, maxBytes }` → `{ data, done }`); how a `<video>` would seek on top of it (a `blob:` URL or Media Source) is not tested here.

The `spike (ubuntu-latest)` check stays red on purpose.
