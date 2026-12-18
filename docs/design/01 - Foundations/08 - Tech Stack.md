---
tags: [croft, foundations, stack]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 08 - Tech Stack

The libraries and tools for each layer. Decided items link their ADR; everything else is **proposed** and can change until L1 starts. Crate and package names are checked when the repo is set up, not before.

## Shape

```mermaid
flowchart TB
    subgraph HOST["host (Rust, Tauri 2)"]
        CORE["core: projects, sprouts, permissions, settings"]
        IO["files, processes, PTY, keychain"]
    end
    subgraph SHELL["shell (TypeScript, Lit 3, Camouflage Material)"]
        UI["dock, file tree, switcher, installer, welcome tab"]
        FRAMES["one iframe per sprout view"]
    end
    SIDE["sprout sidecars (any language)"]
    SHELL <-- "tauri-specta typed commands + events" --> HOST
    FRAMES <-- "postMessage, @srctool/sprout" --> UI
    SIDE <-- "JSON-RPC 2.0 over stdio" --> HOST
```

## Decided

| Layer | Choice | ADR |
|---|---|---|
| Host | Rust on **Tauri 2** | [ADR-2](../03%20-%20Project/02%20-%20Decisions.md) |
| UI | **Camouflage web components** (TypeScript, Lit 3) | [ADR-3](../03%20-%20Project/02%20-%20Decisions.md) |
| Look | Material skin in Atom One colors, Croft's compact component themes | [ADR-37](../03%20-%20Project/02%20-%20Decisions.md) |
| Sprout views | **an iframe per view**, each sprout on its own origin | [ADR-18](../03%20-%20Project/02%20-%20Decisions.md) |
| Install and sharing | local `.sprout` files; no Croft server | [ADR-19](../03%20-%20Project/02%20-%20Decisions.md) |

## Host (Rust)

| Need | Pick | Why |
|---|---|---|
| Async runtime | **Tokio** | Tauri runs on it already |
| Errors | `thiserror` | typed errors; codes in Sinew's `module-layer-function-type` format (ADR-9) |
| Logging | `tracing` | structured logs and spans; one log per window and per sidecar |
| Serialization | `serde`, `serde_json` | everything crossing a boundary |
| Settings, manifests | TOML (`toml`) | readable files the user can edit and commit (ADR-10) |
| Caches | SQLite (`rusqlite`) | only for caches, never as the source of truth |
| Secrets | `keyring` | macOS Keychain, Windows Credential Manager, Secret Service on Linux |
| File tree | `ignore` | ripgrep's walker: fast, honors `.gitignore` |
| File watching | `notify` | cross-platform watcher; events debounced before `fs.changed` |
| Processes | `tokio::process` | sidecars and allowed executables, with a cleaned environment |
| Terminal | `portable-pty` | a real PTY on all three OSes, for Tend's terminal part |
| `.sprout` packages | `zip` + `minisign-verify` | a signed zip; signature checked before anything is unpacked ([Distribution](09%20-%20Distribution.md)) |
| Updates of the host | Tauri updater plugin | signed host updates; sprouts update separately |

## Host ↔ shell

| Need | Pick | Why |
|---|---|---|
| Typed calls | **`tauri-specta`** | generates TypeScript types for Rust commands and events, so the two sides can't drift |
| Serving sprout files | a Tauri custom protocol, `sprout://<sprout-id>/…` | each sprout gets its own origin; the host sets the CSP on every response; file URLs are served on the same origin under `/.croft/stream/<token>` with Range requests, so the CSP needs no network source; sidecar streams, and file media on Linux, are pulled over RPC (ADR-70) |
| Window chrome | Tauri's overlay title bar on macOS; custom title bar on Windows and Linux | for the project switcher ([Container](07%20-%20Container.md)) |

## Shell (TypeScript)

| Need | Pick | Why |
|---|---|---|
| Components | Camouflage Web, `skin-material`, plus Croft's component-theme file (Compact and Comfortable) | ADR-3, ADR-37 |
| Icons | Material Symbols, outlined | ADR-37 |
| Build | **Vite** | documented by both Lit and Tauri |
| Packages | **pnpm** workspaces | shell, SDK and sample sprouts in one repo |
| Language | TypeScript, strict | same as Camouflage Web |
| State | Lit context + a small store module | no framework on top of Lit; views follow Sinew's Event → Action → State + Effect as a convention |
| Lint, format | **Biome** | one fast tool for linting and formatting (ADR-32) |

## Sprout views

| Need | Pick | Why |
|---|---|---|
| Isolation | **iframe** with `sandbox="allow-scripts"`, served from `sprout://<sprout-id>/` | the same-origin rule keeps sprouts apart; no access to the shell's DOM; cheaper than a webview per sprout (ADR-18) |
| Policy | strict CSP per sprout: no network, no `eval`, only the sprout's own origin | network goes through the host's `http` with permissions |
| Theme | the host passes the field's `--camo-*` values (colors, type, component sizes) into each frame and updates them on theme change; plus an optional `@srctool/sprout/base.css` for sprouts not built on Camouflage | ADR-38: srctool's sprouts follow it by rule, others by choice |
| SDK | **`@srctool/sprout`** | typed client for the plugin API over `postMessage` |
| Sprouts' own UI | TypeScript; srctool's sprouts use Camouflage Web; others any web stack, in their own style if they like | every sprout's UI is web, whatever its sidecar is written in (ADR-38) |

## Sidecars

| Need | Pick | Why |
|---|---|---|
| Protocol | **JSON-RPC 2.0 over stdio**, framed with `Content-Length` headers like LSP | proven, language-neutral, easy to log and replay |
| First-party sidecars | **Rust**, only where needed: Graft and Tend; Pollen has none | shares crates with the host (parsers, protocol types) |
| Third-party sidecars | any language; compiled binaries per OS, or a script plus a declared runtime | [Plugin Model](03%20-%20Plugin%20Model.md), ADR-22 |
| Terminals | the host's PTY (`portable-pty`) behind the `terminal` permission, not a sidecar | any sprout can open one |
| SDKs | Rust crate first (`srctool-sprout`); then one TypeScript SDK that runs on both Node and Bun, since the protocol is plain stdio; docs recommend `bun build --compile` for single-binary sidecars (ADR-32) | same protocol as views, so one spec |
| Later | the same protocol in a WASM runtime | ADR-5 option B |

## Inside first-party sprouts

| Sprout | Library | Why |
|---|---|---|
| Tend | views: CodeMirror 6 (leaning), xterm.js over the host's PTY; Rust sidecar: Debug Adapter Protocol, LSP, test runs | [Tend](../02%20-%20Sprouts/02%20-%20Tend.md) |
| Graft | views in TypeScript; `git` CLI driven by a Rust sidecar | [Graft](../02%20-%20Sprouts/01%20-%20Graft.md) |
| Pollen | views only, no sidecar; the host's `http`; `.http` files | [Pollen](../02%20-%20Sprouts/03%20-%20Pollen.md) |
| Greenhouse | Rust sidecar: emulator gRPC, `adb` with a scrcpy-style server, `simctl`; views decode H.264 with WebCodecs | [Greenhouse](../02%20-%20Sprouts/04%20-%20Greenhouse.md) |

## Repository

`srctool/croft` holds the host, protocol, SDKs, CLI and sample sprouts. Each first-party sprout has **its own repository** (`srctool/graft`, and its own name for each other sprout, ADR-45) and builds against published SDK versions (ADR-34).

```
croft/
├── Cargo.toml              Cargo workspace
├── package.json            pnpm workspace
├── crates/
│   ├── croft-host/         the Tauri app
│   ├── croft-protocol/     plugin API types, JSON-RPC codec (shared with sidecars)
│   └── sprout/          Rust SDK for sidecars
├── packages/
│   ├── shell/              dock, file tree, switcher, installer, welcome tab
│   └── sprout/          TypeScript SDK for views
├── sprouts/
│   ├── sample-notes/       L1 sample
│   └── sample-clock/       L1 sample
├── tools/
│   └── sprout-pack/           packs and signs a folder into a .sprout
└── docs/
```

`sprout-pack` is a small CLI (`sprout pack`, `sprout sign`, and `sprout dev --browser`, which runs a sprout's views in a normal browser against the **fake host**, ADR-32) so anyone can build and test a `.sprout` without Croft's servers ([Distribution](09%20-%20Distribution.md)).

## CI and release

| Need | Pick |
|---|---|
| CI | GitHub Actions, macOS, Windows and Linux |
| App builds | `tauri-action`: `.dmg`, `.msi` or NSIS, AppImage and `.deb` |
| Signing | Apple notarization, Windows code signing, minisign for the updater |
| Checks | `cargo clippy`, `cargo fmt`, `tsc`, lint, tests, generated `tauri-specta` types up to date |

## Tests

| Level | Tool | Note |
|---|---|---|
| Rust unit and snapshot | `cargo test`, `insta` | manifests, permission checks, protocol framing |
| TypeScript unit | Vitest | shell stores, SDK |
| Components | Vitest in a browser, or Playwright on the shell | shell UI against a fake host |
| End to end | WebdriverIO + `tauri-driver` | Windows and Linux only; `tauri-driver` has no macOS support |
| macOS | the shell in Chromium and WebKit with a **fake host** (the same typed commands, in memory) | covers most UI; a short manual check list for the real app |

## Open questions

- [x] Biome (2026-11-26, ADR-32).
- [x] One TypeScript SDK for Node and Bun; docs recommend `bun build --compile` (2026-11-26, ADR-32).
- [x] The fake host ships for authors as `sprout dev --browser` (2026-11-26, ADR-32).
