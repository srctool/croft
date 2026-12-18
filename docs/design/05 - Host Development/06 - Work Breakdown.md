---
tags: [croft, host-development, roadmap]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 06 - Work Breakdown

The host's milestones from the [Roadmap](../03%20-%20Project/01%20-%20Roadmap.md) broken into work items, bottom to top: `croft-protocol` → `croft-core` → `croft-host` commands → shell. Each item names the requirements it covers ([Requirements](01%20-%20Requirements.md)).

## L0 Paper design and the contract

| # | Work item | Covers |
|---|---|---|
| L0-1 | ADR-5 accepted (done); this folder reviewed | — |
| L0-2 | `croft-protocol`: codec with LSP framing, `initialize` handshake, error codes | FR-40 |
| L0-3 | Plugin API v0 schemas for every namespace; Rust and TS types generated | FR-40 |
| L0-4 | `@srctool/sprout` and `srctool-sprout` SDKs on the schemas | US-7 |
| L0-5 | Fake host (`packages/fake-host`) and `sprout dev --browser` | US-7 |
| L0-6 | Manifest schema and `sprout validate` | FR-60 |
| L0-7 | Publish v0 (tagged) so sprout tracks can start | ADR-44 |

## L1 Container

| # | Work item | Covers |
|---|---|---|
| L1-1 | Tauri app skeleton, three-OS CI, signed dev builds | NFR-9 |
| L1-2 | Spike: cost of one cross-origin iframe per webview; memory reporting accuracy | Performance › What L1 measures first |
| L1-3 | `paths`, `settings` (TOML scopes, atomic writes) | FR-11 |
| L1-4 | `fields`: create, switch, one field per window, New Window with Field | FR-7 |
| L1-5 | `package`: read `.sprout`, minisign verify, key pinning, unpack current target | FR-20 |
| L1-6 | `sprouts`: install, enable per field, parts, dev mode, uninstall | FR-21–FR-23 |
| L1-7 | `serve`: `sprout://` protocol, CSP, theme tokens into frames | FR-25 |
| L1-8 | Shell: title bar with field menu and project chips (overlay on macOS, custom elsewhere) | FR-2 |
| L1-9 | Shell: onboarding H1–H5 and drop overlay H6 | FR-1 |
| L1-10 | Shell: dock (pinned, floating, auto-hide), badges, context menu | FR-3 |
| L1-11 | `projects` and the shared file tree with show, hide, replace | FR-4, FR-6 |
| L1-12 | `lifecycle`: focus, hidden and shown, freeze and restore, live memory budget | FR-5, FR-27 |
| L1-13 | Installer H15, Configure parts H16, Sprouts page H14 | FR-21, FR-23 |
| L1-14 | Status bar, toasts and notification center | FR-8, FR-9 |
| L1-15 | Command palette with prefixes | FR-10 |
| L1-16 | Settings tab with Look, Storage, Memory pages | FR-11 |
| L1-17 | Sample sprouts Notes and Clock | Roadmap › L1 samples |
| L1-18 | Budgets measured on three OSes | NFR-1–NFR-4 |

**Done when:** Container's "Done when (L1)" checks plus NFR-1–NFR-4 on all three OSes.

## L2 Plugin API v0 in the real host

| # | Work item | Covers |
|---|---|---|
| L2-1 | Core and shell split enforced; device in resource addresses; no local paths in views | FR-80 |
| L2-2 | `sidecars`: spawn, framing, routing, idle stop, `keepAlive`, crash and backoff, recovery panel | FR-26, FR-12 |
| L2-3 | `broker`: checks, grants, run-time prompts H18, project trust, audit log; `system.open` with the extra confirmation for executable types (ADR-67) | FR-41, FR-42 |
| L2-4 | First the stream spikes (done: ADR-65's Range spike and its pull follow-up, giving ADR-70). Then API namespaces: commands, projects, events, fs (+ watch, stream URLs, `localPath`), process, terminal (PTY), http (+ per-host approval, cookies), secrets, ui (+ full screen, resource menu, ADR-67), fs `reveal`, clipboard, settings, storage, lifecycle, tools, jobs, streams (+ `read`); pulling a file for Linux media and the SDK's media helper (ADR-70) | FR-40, FR-49 |
| L2-5 | `resources` and openers; defaults; `openers.open` targets `system` and `ask` (Open With picker); `openers.handle` to the opener's view, held until `initialized`, with the grant on hand-off; opener keys `view` and `access` (ADR-67) | FR-43 |
| L2-6 | `providers`: interface registry, versioned, calls between sprouts | FR-44 |
| L2-7 | `mcp`: `croft mcp` shim, socket and token, tool registry, allowed agents, activity log, Agents page H22 | FR-45 |
| L2-8 | `keymap` with switchers, Keymap page H25 | FR-46 |
| L2-9 | `menus`: native menu on macOS, ≡ and Alt on Windows and Linux | FR-47 |
| L2-10 | `companions` and `integrations`: rail, area, pop-out window, integrations settings | FR-48 |
| L2-11 | Extensions of sprout interfaces; version mismatch | FR-28 |
| L2-12 | Views and workbench layouts: `[[contributes.workbench.layouts]]`, `workbench.setLayout`, `current`, `layoutChanged`; layouts as a switcher with keys, menu items and restore per project (ADR-68) | FR-5, FR-46, FR-47 |

**Done when:** a sprout is denied a permission it didn't declare; a sample sprout opens a file in the other; the fake host and the real host pass the same API contract suite.

## L3–L7: host work each sprout needs

| Joins | Sprout | Host work to have ready |
|---|---|---|
| L3 | Farmhand | MCP tool routed to a sprout's sidecar (permission bridge); `process` with env per call; `keepAlive` while running |
| L4 | Graft | file tree decorations and actions; `scm` provider; dock badges; `fs.changed` on `.git/` |
| L5 | Tend | PTYs at speed; Terminal companion; MCP `act` tools asking per session |
| L6 | Pollen | `http` complete for API clients (redirects, TLS options, cookies, timing) |
| L7 | Greenhouse | binary streams at video rates; companion pop-out; per-sprout `os` parts |
| any | Bloom, Bale | stream URLs with ranges (pulled on Linux, ADR-70); jobs with per-job write grants; system actions later |

## L8 Website and public beta · L9 1.0

| # | Work item | Covers |
|---|---|---|
| L8-1 | `sprout` CLI complete: new, pack per target, keygen, sign | FR-60 |
| L8-2 | `.croft-field` export and import; starter kits | FR-61 |
| L8-3 | Update checks and rollback | FR-24 |
| L8-4 | Listings repo, checks, static website | Distribution |
| L9-1 | Plugin API 1.0 frozen; docs site | NFR-10 |
| L9-2 | Signed installers, host auto-update | FR-62 |
| L9-3 | System actions in Finder and Explorer | FR-63 |
| L9-4 | Accessibility and performance passes | NFR-3, NFR-8 |

## After 1.0

R1–R4 (Croft ADR-58, ADR-60) are planned in [Devices and Remote](../01%20-%20Foundations/17%20-%20Devices%20and%20Remote.md).
