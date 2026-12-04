---
tags: [croft, host-development, development]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 05 - Development

How to build, test and release the host in `srctool/croft`. Libraries per layer are in [Tech Stack](../01%20-%20Foundations/08%20-%20Tech%20Stack.md); shared code conventions in [Conventions](../04%20-%20Sprout%20Development/03%20-%20Conventions.md).

## Repository

```
croft/
├── Cargo.toml                 workspace: croft-protocol, croft-core, croft-host, croft-cli, sprout, sprout-cli
├── package.json               pnpm workspace: shell, sprout (SDK), fake-host
├── crates/…                   (Architecture › Crates and packages)
├── packages/…
├── sprouts/sample-notes, sample-clock
├── tests/
│   ├── fixtures/sprouts/      signed and unsigned .sprout files, bad signatures, wrong api versions
│   ├── fixtures/fields/       .croft-field files
│   ├── e2e-shell/             Playwright on the shell with the fake core (Chromium, WebKit)
│   ├── e2e-app/               WebdriverIO + tauri-driver (Windows, Linux)
│   └── perf/                  budget measurements
├── tools/
└── docs/                      API docs generated from croft-protocol schemas
```

## Toolchain

Rust stable (pinned), Node LTS, pnpm, Tauri 2 CLI, Biome, and per OS: Xcode command line tools (macOS), WebView2 runtime and MSVC (Windows), `webkit2gtk-4.1` and build essentials (Linux).

## Everyday commands

| Command | Does |
|---|---|
| `pnpm install` | shell and SDK dependencies |
| `pnpm tauri dev` | runs Croft with hot reload of the shell |
| `pnpm shell:dev` | the shell alone in a browser against the **fake core** (in-memory typed commands), for fast UI work and macOS UI tests |
| `cargo test` | protocol, core and CLI tests |
| `pnpm test` | shell and SDK unit tests (Vitest) |
| `pnpm e2e:shell` | Playwright on the shell with the fake core |
| `pnpm e2e:app` | tauri-driver end to end (Windows, Linux) |
| `pnpm perf` | measures the budgets (Requirements NFR-1–NFR-4) |
| `cargo run -p sprout-cli -- dev --browser sprouts/sample-notes` | the fake host for sprout authors |

## Test levels (host-specific)

| Level | Covers |
|---|---|
| Protocol | codec and framing (partial reads, huge messages), schemas round trip, generated types up to date |
| Core unit | manifests, signature checks and key pinning, broker decisions table, budget and freeze policy, keymap conflicts, menu model |
| Core integration | real sidecars (samples), crash and backoff, idle stop, PTYs, file watching, the MCP socket with a fake agent |
| Shell | every H-screen in its states with the fake core; keyboard paths; `axe-core` |
| App end to end | install from a dropped file, onboarding, two projects, switching, freeze and restore, uninstall (Windows, Linux) |
| Manual (macOS) | the same flows in the real app, VoiceOver |
| Performance | budgets on three OSes in CI, re-checked on the reference machine before release |

**Broker tests are table-driven:** one row per (permission, scope, grant, trust state) with the expected decision, so every rule in [Security and Permissions](../01%20-%20Foundations/05%20-%20Security%20and%20Permissions.md) has a test.

## CI

| Job | Runs on |
|---|---|
| `check` (fmt, clippy, Biome, tsc, unit and integration tests, schema types) | macOS, Windows, Linux |
| `e2e-shell` | Linux (Chromium, WebKit), macOS (WebKit) |
| `e2e-app` | Windows, Linux |
| `perf` | three OSes, nightly; fails when a budget is exceeded by over 10% |
| `licenses`, `dco` | Linux |

## Release

`tauri-action` builds `.dmg` (universal), `.msi` and NSIS, AppImage and `.deb`; Apple notarization and Windows code signing with secrets in protected environments; minisign for the updater. Versions follow the milestones (0.x until L9, 1.0 at L9). The release checklist mirrors the sprouts' ([CI and Release](../04%20-%20Sprout%20Development/05%20-%20CI%20and%20Release.md)) plus: installer size, cold start, upgrade from the previous version keeps fields and sprouts.
