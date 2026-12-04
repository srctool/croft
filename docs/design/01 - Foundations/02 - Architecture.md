---
tags: [croft, foundations, architecture]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 02 - Architecture

> [!WARNING]
> **Proposed**
> Nothing here is built or spiked. The stack follows the author's direction (Rust, Tauri, Camouflage web components, [ADR-2, ADR-3](../03%20-%20Project/02%20-%20Decisions.md)). The plugin boundary is a proposal ([ADR-5](../03%20-%20Project/02%20-%20Decisions.md)).

## Stack

| Part | Choice | Note |
|---|---|---|
| Host process | **Rust** | window, menus, files, processes, keychain, permissions, sprout manager |
| Shell | **Tauri 2** | the OS webview (WebKit on macOS and Linux, WebView2 on Windows), not a bundled Chromium |
| Look | **Material skin in Atom One colors**, Croft's compact sizes, JetBrains behaviors | [ADR-37](../03%20-%20Project/02%20-%20Decisions.md); the skin's base note: Material Skin |
| UI | **Camouflage web components** (TypeScript, Lit 3) | Camouflage Web. Its open W0 check, the spike page in a Tauri window on Windows and Linux, is also Croft's first risk. |
| Sprout UI | web bundles using Camouflage | an iframe per view, one origin per sprout (ADR-18, [Plugin Model](03%20-%20Plugin%20Model.md)) |
| Libraries | per layer | [Tech Stack](08%20-%20Tech%20Stack.md) |
| Sprout logic | sidecar processes over JSON-RPC, any language | proposed; WebAssembly later |
| Storage | plain files in the user's config folder; SQLite only for caches | |

## Shape

```mermaid
flowchart TB
    subgraph HOST["Croft host (Rust + Tauri)"]
        WIN["windows, layout, keymap"]
        CMD["command registry"]
        SET["settings"]
        PERM["permission broker"]
        WP["projects + event bus"]
        MGR["sprout manager: install, update, activate"]
    end
    SHELL["shell UI (Camouflage web components)"] <--> HOST
    subgraph BIT["one sprout"]
        VIEW["view bundles (web, sandboxed)"]
        SIDE["sidecar (optional process)"]
    end
    VIEW <-- "postMessage RPC" --> HOST
    SIDE <-- "JSON-RPC over stdio" --> HOST
    PERM --> OS[("files, processes, network, keychain")]
```

- **The host is the only thing that touches the OS.** Sprouts ask the host, and the permission broker checks each call against what the sprout declared and the user approved ([Security and Permissions](05%20-%20Security%20and%20Permissions.md)).
- **A sprout has up to two halves.** Its views are web bundles that draw UI. Its sidecar, if it needs one, is a separate process for heavy or native work, such as running `git` or a test command.
- **Sprouts talk only to the host.** Shared state lives in the projects model and moves over typed events ([Projects and Events](04%20-%20Projects%20and%20Events.md)).
- **Core and shell.** Inside the host, the **core** (permission broker, projects, sidecars, PTYs, file access, MCP) is kept apart from the **shell** (windows, views, menus). In 1.0 they share one process; after 1.0 a shell can use a core on another device, such as a VPS ([Devices and Remote](17%20-%20Devices%20and%20Remote.md), ADR-58).

## Layout

The full behavior (startup, welcome tab, drag-and-drop install, dock modes, switching) is in [Container](07%20-%20Container.md).

| Area | Holds | Owned by |
|---|---|---|
| Sprout dock | one icon per installed sprout, plus the installer; pinned or floating | host |
| Project switcher | chips in the title bar, one per open project | host |
| File tree | the active project; badges and actions from sprouts; a sprout can hide or replace it | host |
| Container | the focused sprout's workbench: its side, main and bottom areas | the focused sprout |
| Status bar | small items: branch, test summary | sprouts |
| Command palette | every command from the host and all sprouts | host |

The host draws the dock, file tree and frame. Tapping a sprout in the dock switches the container to that sprout's workbench; the others stay alive in the background.

## Threading and processes

- The Rust host runs async (Tokio, which Tauri already uses). No blocking call on the main thread.
- Each sidecar is its own OS process, started when the sprout activates and stopped when it deactivates or the window closes. A crashed sidecar is restarted with backoff, and its views show an error state rather than freezing the window.
- Long work reports progress through the host, so the status bar can show it for any sprout.

## Where Sinew fits

Sinew is Kotlin and Dart, so the Rust host doesn't use it. Its ideas carry over as conventions: error codes in Sinew's `module-layer-function-type` format, and view state as Event → Action → State + Effect in sprout views. Not decided ([ADR-9](../03%20-%20Project/02%20-%20Decisions.md)).

## Open questions

- [ ] Does Camouflage's web build pass in a Tauri window on Windows and Linux? (Camouflage W0.)
- [x] Several projects per window, one field per window, more windows for more fields (ADR-16, ADR-23).
- [x] The host's UI is TypeScript only; Rust has no UI layer.
