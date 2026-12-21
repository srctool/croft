# Headless Croft for AI development and debugging (draft)

Milestone branch `milestone/headless-dev`, cut from `develop` (v0.6.0, 9d8238f). Tracked as srctool/croft#221. Wiki's request, outside the standby rule. Planning only: no code until Wiki answers the decision below.

Goal: an agent can load a sprout from a local folder, call the host API (sidecars, processes, storage, events), read logs, and drive the sprout's UI in a hidden window (click, type, screenshot), through a CLI or MCP.

## What exists
- `croft-core` has no Tauri and runs headless in tests (ADR-58).
- `croft-cli` has `mcp` (works, for agents) and `serve` (listed, not built; R1 in Devices and Remote, after 1.0).
- `croft-core/src/mcp.rs`: the agent socket with a token; sprouts contribute `mcpTools`.
- `sidecars.rs` has `log_path`; `fs.watch` exists (notify).
- `sprout dev` runs a sprout in a browser against the fake host; `packages/shell` e2e drives the shell in Playwright.
- #176 (dev folders, reload on save) is closed; I found no reload code on develop. Dev folders are registered in `dev-sprouts.toml`.

## Shared with #176
Dev folder registration and reload on save are the same work. This milestone does them; #176 is not reopened separately.

## Tasks (after the UI decision)
- **H1 headless core:** `croft serve --headless` (the R1 entry point, without the remote part): starts `croft-core`, loads dev folders, runs sidecars, serves the host API over the agent socket with the token, and reloads a dev sprout on save (#176).
- **H2 logs and host API tools:** `croft` subcommands or MCP tools for: list sprouts, start/stop a sidecar, call a sidecar method, read a sidecar log, read events.
- **H3 UI driver:** the chosen engine (below) renders the shell in a hidden window; `croft ui` or MCP tools: screenshot, click, type, wait for an element.
- **H4 contract checks:** the fake host and the headless host pass the same contract suite (AGENTS §4).

## Defaults (no decision needed)
- Permissions: an agent calls the host API with the sprouts' declared permissions; no extra rights.
- Dev folders: loaded only when the user registers them (`dev-sprouts.toml`), never discovered.
- Token: the same agent token as `croft mcp`; no new account.

## Decision for Wiki
The UI driver's engine. See the issue comment for the options and the pick.
