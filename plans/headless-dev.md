# Headless Croft for AI development and debugging

Milestone branch `milestone/headless-dev`, cut from `develop` (v0.6.0, 9d8238f). Tracked as srctool/croft#221. Wiki's request, outside the standby rule. Wiki decided the order: backend first, then the Playwright UI driver, then the hidden Tauri window with Croft's own automation bridge.

Goal: an agent loads a sprout from a local folder, calls the host API (sidecars, processes, storage, events), reads logs, and drives the sprout's UI in a hidden window (click, type, screenshot), through a CLI or MCP.

Start: after Farmhand helper Task 3 (start Croft at login) lands. Task 3's macOS backend is held on Wiki's answer to the LaunchAgent-or-`unsafe` question, so this milestone's start waits on that answer too.

## What exists
- `croft-core` has no Tauri and runs headless in tests (ADR-58).
- `croft-cli` has `mcp` (works, for agents) and `serve` (listed, not built; R1, after 1.0).
- `croft-core/src/mcp.rs`: the agent socket with a token; sprouts contribute `mcpTools`.
- `sidecars.rs` has `log_path`; `fs.watch` exists (notify).
- `sprout dev` runs a sprout in a browser against the fake host; `packages/shell` e2e drives the shell in Playwright.
- #176 (dev folders, reload on save) is closed; no reload code on develop. Dev folders are registered in `dev-sprouts.toml`.

## Tasks

**H1 Headless core and dev folders (includes #176).** `croft serve --headless` (the R1 entry point without the remote part): starts `croft-core` without a window, loads the dev folders in `dev-sprouts.toml`, runs their sidecars, and serves the agent socket with the token. Reload on save: a change in a dev folder reloads its views, and its sidecar when the sidecar code changes (`fs.watch`). Tests: a temp-dir sprout loads, a save reloads it, no network.

**H2 Agent host API.** `croft` subcommands or MCP tools over the agent socket: list sprouts, start and stop a sidecar, call a sidecar method, read a sidecar log, read events. Same permissions as the sprout's declared ones; no new rights. Tests: one table row per tool; contract checks.

**H3 UI driver through Playwright.** The shell runs in headless Chromium against the headless core over a local bridge (the core answers the shell's typed commands). `croft ui` or MCP tools: screenshot, click, type, wait for an element. Reuses the `packages/shell` e2e setup. Caveat recorded: sprout views run in Chromium here, not WebKit.

**H4 Hidden Tauri window with Croft's automation bridge.** The real app window hidden, driven by the same command set as H3, through an automation bridge Croft builds. WebKit (WKWebView) has no CDP, so this is the native part; it is checked on macOS by hand before it is trusted.

**H5 Contract suite.** The fake host and the headless host pass the same API contract suite (AGENTS §4).

## Order and checks
H1 first (it carries #176), then H2, H3, H4, with H5 alongside H2. Each task: its own worktree and branch cut from `milestone/headless-dev`, one PR into it, squash-merged on green CI. Checks: `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`, and `pnpm lint && pnpm -r build && pnpm test`.

## Defaults (no decision needed)
- Permissions: an agent calls the host API with the sprouts' declared permissions; no extra rights.
- Dev folders load only when the user registers them (`dev-sprouts.toml`), never discovered.
- Token: the same agent token as `croft mcp`; no new account.

## Rulings
- Ruling: H3 before H4 so the UI driver's command set is proven on Linux and macOS CI before the native window is added — cost if wrong: a WebKit-only bug is found later.
