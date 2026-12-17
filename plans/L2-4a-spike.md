# L2-4a spike: video Range playback from `sprout://…/.croft/stream/`

Task: L2-4a (part of #29). Code: `tests/perf/spike-streams/` (throwaway, outside the workspace). Run: `.github/workflows/spike-streams.yml`, or locally `cargo run` in the folder.

Source: ADR-65, Work Breakdown L2-4, FR-49.

## What it does

A Tauri app opens one `sandbox="allow-scripts"` frame on the `sprout` protocol, with `croft_core::serve::policy` as its CSP. The frame's `<video>` points at `.croft/stream/spike`, which answers Range requests with 206, at most 256 KiB each. The clip is 20 s of H.264 MP4 (1.2 MB) with its index at the end (`fixture/make.swift` makes it). The frame loads the metadata, seeks to 17 s, plays for a second, seeks back to 3 s and then to 10.5 s, and checks the time of the frame shown where the engine has `requestVideoFrameCallback`. The process exits 1 if any step fails or no 206 was served.

## Findings

| | macOS (WKWebView) | Windows (WebView2) | Linux (WebKitGTK) |
|---|---|---|---|
| Result | **pass** | not run yet | not run yet |

macOS 27 on an Apple silicon Mac: the webview asked for 148 ranges, all answered 206, including the end of the file first for the index. Metadata took 73 ms and each seek 23–33 ms.

## Verdict

**Open.** ADR-65 needs all three. Windows and Linux run in CI from the pull request.
