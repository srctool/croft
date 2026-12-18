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

The `spike (ubuntu-latest)` check was left red on purpose; the follow-up below changes what it checks.

## Follow-up: video pulled over `streams.read`

Same app. The frame now pulls the bytes itself through `postMessage` and a Tauri command, `streams.read { streamId, maxBytes }` → `{ data, done }`, with `data` in base64. Three cases, each of which has to load, seek and play:

- **blob:** pull the whole clip, then play it from a `blob:` URL.
- **Media Source:** append the clip as it arrives (64 KiB reads), playing before it has all come. It needs fragmented MP4 (`fixture/clip-frag.mp4`, made by `fixture/fragment.swift`).
- **Media Source, out of order:** append seconds 16–20, seek and play, then append seconds 2–6, seek back and play: what reading from an offset would need.

### Results

CI run 50176812090 on srctool/croft#130 (GitHub-hosted runners, optimized build). Raw: `results/ubuntu-rpc.json`, `results/windows-rpc.json`.

| | Linux (WebKitGTK, `ubuntu-latest`) | Windows (WebView2, Edge 158) | macOS (WKWebView, local Mac only) |
|---|---|---|---|
| `blob:` play and seek | **pass** | **pass** | pass in 2 of 5 repeats (see below) |
| Media Source play and seek | **pass**, `srcObject` only | **pass**, `blob:` URL | pass, `srcObject` only |
| Media Source, out of order | **pass** | **pass** | pass |
| Range playback (the old case) | fail (media error 4) | pass | pass in 4 of 5 repeats |
| Each seek, `blob:` / Media Source | 16–118 ms / 10–33 ms | 12–15 ms / 12–16 ms | |
| `streams.read`, 32 MiB | 68 MiB/s | 41 MiB/s | 32–232 MiB/s |

- **Media Source attach.** WebKit refuses a `MediaSource` given as a `blob:` URL inside the sandboxed frame (opaque origin) and accepts `video.srcObject`. Chromium takes the URL. A helper has to try both.
- **macOS repeats.** 3 of 5 back-to-back local runs hit `timeout waiting for seeked`, in `blob:` (three times) and Range (once). The slow runs were also slow in `streams.read`, so a throttled window is the likely cause; not proven. The first CI run on macOS passed both Media Source cases and failed `blob:` and Range with "asked 3 s, shown 17.9 s": a paused video sent no frame after the old one. The frame check now plays until one arrives (`ui/view.js`).
- **Not tested.** A file too large to hold in memory; sound (the clip is video only); MKV or WebM; finding the fragment for a given time in a real file.

### Verdict

Pulling bytes over RPC plays and seeks on WebKitGTK, through `blob:` and through Media Source. Neither gives what Range gave: `blob:` needs the whole file in memory, and Media Source needs fragmented media. **A large ordinary MP4 can't be played with seeking on Linux** unless something remuxes it.

### Replacement for ADR-65 (chosen by the user 2026-12-18; not yet in the design notes)

- **Sidecar streams are pulled, on every OS:** `streams.read { streamId, maxBytes }` → `{ data, done }`. The reply waits until there is data; the host's buffer per stream stays bounded and `streams.write` waits when it is full. `streams.url` is not added.
- **File media:** `fs.streamUrl` keeps the Range URL on macOS and Windows. On Linux the SDK's helper pulls instead: `blob:` up to a size limit (to be measured), Media Source for fragmented media, and an error that says why for anything else. This needs a way to pull a file (a stream opened on a URI, with an `offset`), to be designed in `croft-protocol`.
- **Never loopback,** as before. A binary frame on the sidecar's stdio stays "later".

Not chosen: pull on every OS and drop Range, one path to build and test, but no OS could then seek a large ordinary MP4.

Also for the decision: the CSP sends `connect-src 'none'` (`croft_core::serve::CSP`), so a view likely can't `fetch` a `sprout://` URL as ADR-65 describes; not tested here. `streams.read` doesn't need it.

### The check

The job now fails only if `blob:` or Media Source can't play and seek, or if Range stops working off Linux. Range on Linux is recorded only, so the `milestone/l2` to `develop` PR isn't failed by it. The spike and its workflow still go once L2-4c serves streams.
