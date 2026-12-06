# L1-2 spike: iframe cost and memory reporting per webview

Task: L1-2 (#9). Code: `tests/perf/spike-iframes/` (throwaway, outside the workspace). Run: `.github/workflows/spike-iframes.yml` on GitHub-hosted runners (macOS arm64, Windows Server, Ubuntu under `xvfb`; debug build, software rendering on Linux). Raw results: `tests/perf/spike-iframes/results/{macos,ubuntu,windows}.json` (process lists left out).

Source: Performance › *What L1 measures first* (1, 2, 3), ADR-18, ADR-25, Requirements NFR-4 and NFR-5.

**Limits.** CI runners, not the reference machine (M1 MacBook Air); a debug build; memory is the OS's resident set, which counts shared pages (macOS and Linux) or the working set (Windows). Treat the numbers as ratios, not budgets. Item 4 of *What L1 measures first* (cold start with 10 sprouts and 5 fields) cannot be measured before fields and sprouts exist; it moves to L1-18.

## Findings

| | macOS (WKWebView) | Linux (WebKitGTK) | Windows (WebView2) |
|---|---|---|---|
| Processes, 1 / 5 / 10 distinct-origin frames | 3 / 3 / 3 | 3 / 3 / 3 | 10 / 10 / 10 (baseline 7) |
| Extra process per sprout | **none** | **none** | **none**; the first sandboxed frame adds 3 once |
| Memory, baseline → 1 → 10 frames (MB) | 176 → 183 → 189 | 533 → 536 → 540 | 305 → 463 → 484 |
| Per extra empty frame | ~0.5–1 MB | ~0.3–0.7 MB | ~2 MB (after the first) |
| 10 frames from one shared origin vs 10 distinct | +5 MB vs +13 MB (noise) | similar | similar |
| A frame holding 50 MB | +50 MB | +49 MB | +50 MB |
| After closing that frame (0.7 s later) | no drop | no drop | no drop (one earlier run dropped 100 MB) |
| Restore of a frame with 50 MB of state | 11–22 ms | 25–30 ms | 25–26 ms |
| First frame load | 79 ms | 14 ms | 54 ms |
| Memory of one frame readable? | **no** (`performance.memory` and `measureUserAgentSpecificMemory` absent; one WebContent process for all frames) | **no** (same) | JS heap only (`performance.memory`); `measureUserAgentSpecificMemory` absent |
| URL form that loads | `sprout://<id>/…` | `sprout://<id>/…` | **`http://sprout.localhost/<id>/…`** only; `http://<id>.sprout.localhost/` does not load |
| Origin the frame sees | `sprout://<id>`, one per id | `sprout://<id>`, one per id | `http://sprout.localhost` for **every** sprout |
| `sandbox="allow-scripts"`: `localStorage` | refused (`SecurityError`) | refused | refused |
| `sandbox="allow-scripts allow-same-origin"`: `localStorage` | works | works | works, **and shared by every sprout** |
| ES module script from a sandboxed frame | loads (with `Access-Control-Allow-Origin: *`) | loads | loads |
| Frame reads the parent's DOM | no | no | no |

## What it means

1. **Iframes are cheap (ADR-18 holds on cost).** No OS adds a process per sprout; ten sprouts cost under 20 MB over one. The fixed cost of the first sandboxed frame is real on Windows (3 more processes, about 160 MB on this runner), so it belongs in the baseline, not in "each extra live view".
2. **Origin isolation differs per OS (R-2).** On macOS and Linux each sprout has its own origin. On Windows all sprouts share `http://sprout.localhost`, and the sprout id has to go in the path. What keeps sprouts apart on all three OSes is the sandbox: without `allow-same-origin`, storage is refused. So **`allow-same-origin` must never be set**, and the CSP `'self'` on Windows covers every sprout's files, not only one's. Static files of other sprouts could be fetched by URL (with CORS `*`); sprouts' installed files aren't secret, but this is a gap to close in L1-7 (for example by not sending `Access-Control-Allow-Origin` for module scripts only where the sandbox needs it, or by checking the request's origin and path).
3. **Freezing does not give memory back quickly.** Unloading a frame did not lower the resident size within a second on any OS. The live memory budget therefore can't be checked by watching the process size after a freeze; it has to count what each sprout was measured to cost when it was opened (NFR-4 already defines the per-view cost as the difference with the view open and closed).
4. **Per-frame memory can't be read on WebKit.** All frames share one WebContent process and no API exposes a frame's size. "Measured beats declared" (Performance › Expected memory) is available as: the process difference at open time (works everywhere), plus the JS heap through `performance.memory` on WebView2.
5. **The baseline budget is not met by any webview as measured here** (176 / 533 / 305 MB against "no sprouts under 150 MB"), partly because the numbers count shared pages and a debug build. The method for NFR-4 has to be fixed before L1-18: private memory (macOS `phys_footprint`, Linux PSS, Windows private working set) of all Croft processes.
6. **Freeze and restore are fast** in this synthetic case (about 30 ms against the 500 ms budget). Real restore time depends on what a sprout does in `restoreState`; L1-12 measures it with the samples.

## Verdict

- **ADR-18 (iframe per view, sandboxed, one origin per sprout): go**, with one question for the user: on Windows the per-sprout origin is not possible (R-2). Proposal: keep ADR-18's decision (sandboxed iframe per view, no `allow-same-origin`), amend its wording to "one sandbox per sprout; a URL origin per sprout where the OS allows it, otherwise the sprout id in the path", and serve with the checks in point 2. This is a contract change, so it needs your decision.
- **Default live memory budget (the smaller of 600 MB or 15% of RAM): unchanged**, but it counts declared or open-time-measured memory per sprout, not process size after a freeze (point 3).
- **NFR-4's measuring method: to be written down** (point 5). I'd rule it in L1-18's plan unless you want it as an ADR note first.
