# L1-18: budgets measured

Task: L1-18 (#25). Code: `tests/perf/budgets/` (app: NFR-1, NFR-2, NFR-4), `packages/shell/e2e/perf.spec.ts` (NFR-3), `.github/workflows/perf.yml` (three OSes, nightly, on demand, and on PRs touching the perf code), `pnpm perf` (shell timings on this machine, then the judge). `check.mjs` fails a budget that is over by more than 10% (Development › CI) and writes the table to the job summary.

Source: Performance › Budgets, Where the cost is; Requirements NFR-1 to NFR-4; the method and limits of `plans/L1-2-spike.md`.

## Method (NFR-4's was open; ruled here)

| Budget | Measured how |
|---|---|
| NFR-1 installer under 20 MB | size of the installer a person downloads from `pnpm tauri build`: `.dmg` (macOS), the NSIS `-setup.exe` (Windows), `.deb` (Linux). Other formats are listed as informational |
| NFR-2 cold start under 1 s | wall clock from spawning the release binary (fresh `CROFT_HOME`, so the welcome flow) to the line `croft: shell-ready`, which the shell prints once it has rendered and reached the core. 7 launches: the first is reported on its own, the budget is judged on the median of the rest |
| NFR-3 focus, restore, project | in the shell, from the pointer-down of the click to the first frame after the sprout is shown and its views have started (focus, restore) or the project's tree is loaded (project). Real sandboxed frames of the two samples, 9 rounds, median. Run in Chromium and WebKit |
| NFR-4 memory with no sprouts under 150 MB (Linux: 350 MB) | **private memory** of the app and everything it runs, 5 s after the shell is ready: macOS `footprint` (phys_footprint) over the app and the WebKit services that started after it; Linux private memory (Private_Clean + Private_Dirty over the app and its children; PSS logged beside it, not judged) from `/proc/<pid>/smaps_rollup` over the process tree; Windows `PrivateMemorySize64` over the process tree |

## Results

macOS on one Apple-silicon machine (release build, other apps running):

| Budget | Measured | Budget | |
|---|---|---|---|
| NFR-1 installer | 6.4 MB (`.dmg`) | 20 MB | ok |
| NFR-2 cold start | 780 ms median of 4 warm launches (first launch 1.9 s; earlier runs: 600 ms median, first 3.4 s) | 1 s | ok warm; the very first launch after a build is over |
| NFR-3 focus | WebKit 33 ms, Chromium 28 ms | 100 ms | ok |
| NFR-3 restore | WebKit 155 ms, Chromium 125 ms (single rounds ranged 64 to 432 ms) | 500 ms | ok |
| NFR-3 project | WebKit 30 ms, Chromium 30 ms | 300 ms | ok |
| NFR-4 no sprouts | 96 MB (app 26, WebContent 49, GPU 14, Networking 7) | 150 MB | ok |

Windows and Linux numbers come from the `perf` workflow on GitHub-hosted runners; they are not in this note because they were not available when it was written. Fill them in from the first run's artifacts and job summaries. The spike found the baseline highest on Windows (WebView2, several processes), so that run is the one to read first.

## Not measured, and why

- **NFR-4 each extra live view (under 50 MB):** needs a sprout view opened in the real webview and the process difference read. Nothing in the app can open one from outside yet (no driver), and the L1-2 finding stands: WebKit cannot report a frame's memory, so the method is the process difference at open time. Needs a scenario hook in the host (an env-driven run that opens a sample and reports), which is not scheduled.
- **NFR-4 idle Rust sidecar (under 20 MB):** Croft runs no sidecar until L2-2 (R-3).
- **NFR-4 inactive fields 0 MB:** by construction, since only the active field has a lifecycle instance; not a measurement.
- **NFR-2 with 10 installed sprouts and 5 fields** (L1-2's open item 4): the run uses a fresh home with none. Needs fixtures seeded into `CROFT_HOME`.
- **NFR-3 in the real app:** the shell timings use the in-memory fake core, so the Rust core and the Tauri IPC are not in them. They are small next to the shell's own work, but this is a ruling, not a measurement.
- **Container's whole "Done when (L1)" list as `e2e-app` flows** (Windows, Linux) and the macOS manual list: not done here.

## What it means

No budget measured here fails on macOS. The cold start is the closest (a cold first launch is over 1 s), and the per-view and per-OS rows are still open. Nothing here reopens a design decision yet; Windows decides whether the baseline budget holds.

## Caveat: CI runners are not a strict proof (user rulings on #107)

Rulings, in the user's words: "Private mem + best-of-N", then "(b) Linux budget" and "agree".

- **Cold start (NFR-2, 1 s)** is judged on the **best of the N launches**; all samples, the median and the first launch are reported. **On macOS CI it is informational**: reported, not judged, and printed as "informational, not judged" in the job table. Its gate is a real-hardware measurement (below). On Windows and Linux it is judged on CI; Windows is close (best 878.9 ms in run 48692977759).
- **Memory with no sprouts (NFR-4)** is judged on **private memory** (Private_Clean + Private_Dirty on Linux, footprint on macOS, private bytes on Windows). **Linux has its own budget, 350 MB** (measured 275.5 and 275.4 MB in two runs, about 25% headroom, the 10% judge tolerance as before): WebKitGTK's web process alone holds about 200 MB private under a virtual display with software rendering. macOS and Windows stay at **150 MB**. Revisit the Linux figure when Linux is measured on real hardware with a GPU.
- The budgets of NFR-1 and NFR-3 are unchanged.

Shared CI runners swing: the same code measured Linux cold start at 30.9 s in one run and 836 ms in the next, and macOS at 382 ms and 2.4 s. Best-of-N is lenient: a real cold-start regression still shows in the median and the samples. **Do not tick NFR-2 or NFR-4 as "proven on CI runners".**

**Real-hardware gate for macOS cold start:** Apple-silicon Mac, release build, 2026-12-09: median 780 ms of the warm launches (first launch 1.9 s), method as in `run.mjs` (fresh `CROFT_HOME`, spawn to `croft: shell-ready`, 7 launches); budget 1 s. Memory with no sprouts on the same machine: 95.7 MB.

**Margins in run 48704272130 (7466314):** Linux cold start best 953.3 ms against 1000 ms, a margin of about 5%, so it can flip on a loaded runner (the same job measured 795 to 862 ms in earlier runs); Windows best 542.8 ms (878.9 ms in run 48692977759); Linux memory 277.1 MB against 350 MB, counted as private memory (the judged per-process `mb`; PSS, 390 MB in sum, is only logged as `pssMb`); macOS memory 67.5 MB against 150 MB; macOS cold start best 1984.9 ms, printed as "informational, not judged".
