---
tags: [croft, host-development, architecture]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 02 - Architecture

The host as it's built: processes, crates, modules, data on disk, and the main flows. The shape and reasons are in [Architecture](../01%20-%20Foundations/02%20-%20Architecture.md) and [Tech Stack](../01%20-%20Foundations/08%20-%20Tech%20Stack.md).

## Processes

```mermaid
flowchart TB
    subgraph APP["croft (Tauri app process)"]
        CORE["core (Rust): broker, projects, sprouts, sidecars, PTYs, fs, http, secrets, settings, MCP router, jobs"]
        SHELLW["shell webview (TypeScript)"]
        FR["sprout iframes (sprout://id/)"]
    end
    SC["sidecar processes (one per active sprout)"]
    MCP["croft mcp (shim, started by an agent)"]
    ACT["croft action (from Finder or Explorer helper)"]
    SHELLW <-- "tauri-specta commands + events" --> CORE
    FR <-- "postMessage via shell bridge" --> SHELLW
    SC <-- "JSON-RPC over stdio" --> CORE
    MCP <-- "local socket + token" --> CORE
    ACT <-- "local socket + token" --> CORE
```

- **One app process per user**, several windows. A second launch passes its arguments to the first and exits.
- **Core and shell** are separate layers inside the app (ADR-58): the shell only talks to the core through typed commands and events, so a shell can later talk to a core on another device.
- Sprout iframes never talk to the core directly: the shell's **bridge** forwards their `postMessage` calls with the frame's sprout id attached, which the broker trusts (the frame can't forge it).

## Crates and packages (`srctool/croft`)

| Unit | Holds |
|---|---|
| `crates/croft-protocol` | plugin API types, JSON Schemas, JSON-RPC codec with LSP framing, error codes; shared with sidecars |
| `crates/croft-core` | everything below "Core modules"; no Tauri dependency, so it runs headless (`croft serve`, R1) and in tests |
| `crates/croft-host` | the Tauri app: windows, menus, custom protocol `sprout://`, the clipboard and a view's full screen (both run where the user is; the broker in `croft-core` checks first), tauri-specta commands wiring `croft-core` to the shell |
| `crates/croft-cli` | `croft` binary: `mcp`, `action`, `serve` (R1), `open` |
| `crates/sprout` | Rust SDK for sidecars (`srctool-sprout`) |
| `crates/sprout-cli` | `sprout`: new, dev, validate, pack, keygen, sign; includes the fake host |
| `packages/shell` | the shell UI: title bar, dock, file tree, companion area, palette, settings, installer, onboarding |
| `packages/sprout` | TypeScript SDK for views (`@srctool/sprout`) and Node/Bun sidecars |
| `packages/fake-host` | the in-memory plugin API used by `sprout dev --browser` and the shell's own tests |
| `sprouts/sample-*` | L1 samples (Notes, Clock) |

## Core modules (`croft-core`)

| Module | Responsibility | Milestone |
|---|---|---|
| `paths` | per-OS folders for data, cache, logs, tool cache | L1 |
| `settings` | TOML settings per scope (Croft, field, sprout-in-field), schemas, atomic writes, change events | L1 |
| `fields` | fields, enabled sprouts and parts, look, keymap, recent projects; `.croft-field` import and export | L1 (export L8) |
| `projects` | open projects per window, active project, roots and kinds, selection, per-project state store | L1 |
| `sprouts` | installed sprouts, manifests, versions side by side, enable per field, dev mode, uninstall | L1 |
| `package` | `.sprout` reading, minisign verification, key pinning, unpacking only the current target | L1 |
| `serve` | the `sprout://` protocol: files, CSP headers, theme token injection; from L2 the stream route `/.croft/stream/<token>` with Range requests, for files (ADR-70) | L1 |
| `lifecycle` | activation, hidden and shown, freeze and restore, the live memory budget, crash and backoff | L1 |
| `sidecars` | spawn with a cleaned environment, framing, request routing, idle stop, `keepAlive` | L2 |
| `broker` | permission checks for every call, grants, prompts, project trust, audit log | L2 |
| `api` | the plugin API handlers by namespace, calling the modules above through the broker | L2 |
| `events` | typed topics, subscriptions per sprout, schema checks | L2 |
| `resources` | URI parsing, openers ranking and defaults | L2 |
| `providers` | interface registry: who provides what version, calls between sprouts through the host | L2 |
| `fs` | reads, writes, watches (`notify`, debounced), streaming URLs with ranges, `localPath` for sidecars with `fs.direct` (ADR-64) | L2 |
| `process`, `pty` | allowed executables (`tokio::process`), PTYs (`portable-pty`) | L2 |
| `http` | requests for sprouts (`reqwest`), per-host approval, cookie jars | L2 |
| `secrets` | OS keychain (`keyring`), names namespaced per sprout and field | L2 |
| `jobs` | background work with progress and cancel, shown in the status bar | L2 |
| `streams` | binary streams from sidecars to views, pulled with `streams.read`: a bounded buffer per stream, `write` waits when it's full (ADR-70) | L2 |
| `mcp` | the MCP router: tool registry from manifests, allowed agents per field, activity log, socket server for `croft mcp` | L2 |
| `keymap`, `menus` | bindings per field, switchers, menu model rebuilt on focus | L2 |
| `companions`, `integrations` | companion rail state, integration availability | L2 |
| `updates` | sprout update checks; host updates via Tauri updater | L8 |
| `system` | Finder and Explorer helper registration, `croft action` handling | L9 |
| `devices` | device identity, pairing, links (SSH, QUIC) | R1–R2 |

## Data on disk

| What | Where (macOS; Windows and Linux follow their conventions) |
|---|---|
| Croft settings | `~/Library/Application Support/Croft/settings.toml` |
| Fields | `…/Croft/fields/<field-id>/field.toml`, `keymap.toml`, `sprouts/<sprout-id>/settings.toml` |
| Installed sprouts | `…/Croft/sprouts/<sprout-id>/<version>/` (current and previous) |
| Sprout data (`storage`) | `…/Croft/data/<field-id>/<sprout-id>/` |
| Per-project state | `…/Croft/state/<field-id>/<project-hash>.json` |
| Grants and pinned keys | `…/Croft/trust.toml` |
| Caches | `~/Library/Caches/Croft/` (sprout caches, tool cache) |
| Logs | `~/Library/Logs/Croft/` (one file per window and per sidecar, rotated) |
| Secrets | the OS keychain, `croft/<field>/<sprout>/<name>` |

## Main flows

### Install a `.sprout`

```mermaid
sequenceDiagram
    participant U as User
    participant S as Shell
    participant C as Core
    U->>S: drop file
    S->>C: install.inspect(path)
    C->>C: verify signature, read manifest, check api version, pinned key
    C-->>S: signer, parts, permissions, memory, size
    S->>U: installer (H15)
    U->>S: Install (parts chosen)
    S->>C: install.commit(parts)
    C->>C: unpack current target, register, enable in field
    C-->>S: sprout installed → dock icon
```

### A view calls the API

1. The view calls `fs.read` through `@srctool/sprout` (`postMessage`).
2. The shell bridge adds the frame's sprout id and forwards to the core.
3. The broker checks the sprout's declared permissions, grants and project trust; if a prompt is needed, the shell shows it and the call waits.
4. The `fs` module reads; the result goes back the same way. Denials return `-32000` and are logged.

### Focus a sprout

The shell asks the core to focus; `lifecycle` freezes least recently used sprouts if the expected memory would pass the budget, sends `hidden` to the old sprout and `shown` (or restores) the new one; the shell swaps the workbench and rebuilds the app menu.

## Threading

Tokio runtime in the core; one task per sidecar connection; file watching and HTTP on the runtime; the shell is single-threaded and never blocks on the core (every command is async).

## Errors

Host error codes follow the shared form (`croft-broker-check-denied`, `croft-package-verify-badSignature`) and the shared JSON-RPC ranges ([Conventions](../04%20-%20Sprout%20Development/03%20-%20Conventions.md)). The registry lives in `croft-protocol` so sprouts and the shell agree on them.
