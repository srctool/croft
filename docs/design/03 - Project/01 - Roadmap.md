---
tags: [croft, project]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 01 - Roadmap

The container comes first, then the plugin API, then real sprouts ([ADR-11](02%20-%20Decisions.md)).

## Prerequisites

| Needs | For | Why |
|---|---|---|
| Claude Code installed, with `stream-json` and `--resume` in headless mode | L3 | Farmhand runs the user's own Claude Code (ADR-49); spike: does the Claude desktop Code tab list its sessions |
| Camouflage web components (Camouflage Web) with the Material skin package | L1 | every view is drawn with them in the Material skin (ADR-37); the Tauri check on Windows and Linux is still open there |
| Graft's design, proven by Kotlin Graft's G1–G2 (Graft Roadmap) | L4 | met: Kotlin Graft stopped at G2 and is the frozen reference; its fixtures test the Rust parsers (ADR-41) |
| A large commit graph renders fast in a webview | L4 | spike, moved from Graft's G0 (ADR-41) |

## Milestones

| Milestone | Content | Notes | Done when |
|---|---|---|---|
| **L0 Paper design** | these notes; ADR-5 (boundary) decided; manifest v0 | [Plugin Model](../01%20-%20Foundations/03%20-%20Plugin%20Model.md), [Decisions](02%20-%20Decisions.md) | ADR-5 is Accepted |
| **L1 Container** | Tauri 2 host on macOS, Windows, Linux; welcome tab; fields (create, switch, per-field sprouts and parts, New Window with Field); drag-and-drop `.sprout` install (and dev-mode folders) with part selection and permissions; sprout dock (pinned and floating); configure parts, uninstall; several open projects switched from the title bar; shared file tree (show, hide, replace); switching focus between sprouts; two sample sprouts | [Container](../01%20-%20Foundations/07%20-%20Container.md), [Architecture](../01%20-%20Foundations/02%20-%20Architecture.md), [Tech Stack](../01%20-%20Foundations/08%20-%20Tech%20Stack.md) | every check in Container's "Done when (L1)" passes on all three OSes, and each screen in [Host Screens](../01%20-%20Foundations/13%20-%20Host%20Screens.md) that L1 covers works, within the budgets in [Performance](../01%20-%20Foundations/11%20-%20Performance.md) |
| **L2 Plugin API v0** | the host split into core and shell, resource addresses that name a device, no local assumptions (ADR-58); the full API: commands, views, workbench, projects, events, openers, providers, permission broker, `@srctool/sprout` client; sidecars over JSON-RPC | [Projects and Events](../01%20-%20Foundations/04%20-%20Projects%20and%20Events.md), [Security and Permissions](../01%20-%20Foundations/05%20-%20Security%20and%20Permissions.md) | a sprout is denied a permission it didn't declare; a sample sprout opens a file in the other sample sprout |
| **L3 Farmhand** | chat with the user's own Claude Code, sessions that resume in Claude Code, session panel, profiles, permission prompts, Croft's MCP tools passed in (ADR-49) | [Farmhand](../02%20-%20Sprouts/05%20-%20Farmhand.md) | the author does a week of agent work in Farmhand with both profiles, and resumes one of those chats in Claude Code |
| **L4 Graft: everyday loop** | changes and diff (with submodules), stage and commit, push and pull, switch branches, read-only graph (ADR-42) | [Graft](../02%20-%20Sprouts/01%20-%20Graft.md) | the author does a week of everyday Git work in Croft without the terminal; Farmhand's outputs open as diffs in Graft |
| **L5 Tend (light)** | `editor`, `terminal`, `git-gutter` (ADR-26) | [Tend](../02%20-%20Sprouts/02%20-%20Tend.md) | a fix found in review is edited and committed without leaving Croft |
| **L6 Pollen** | requests, collections, environments saved in the project; import | [Pollen](../02%20-%20Sprouts/03%20-%20Pollen.md) | one project uses Farmhand, Tend, Graft and Pollen together |
| **L7 Greenhouse** | spikes first (emulator gRPC, scrcpy-style mirroring, simulator capture, `greenhouse-sim-helper` input on the current Xcode); then `android-emulator`, `android-mirror`, `ios-simulator`, `logs`, `capture`; MCP tools for agents | [Greenhouse](../02%20-%20Sprouts/04%20-%20Greenhouse.md), ADR-27 | a Flutter app runs on an emulator and a simulator beside its code, and Claude Code in Farmhand takes a screenshot and taps through it |
| **L8 Sprouts website + public beta** | `sprout` pack and sign CLI; `.croft-field` export and import, starter kits on the website; key pinning; update checks from a sprout's declared source; the static sprouts website built from a listings repo, with the branding rules (ADR-20); `TRADEMARKS.md` reviewed; docs for sprout authors | [Distribution](../01%20-%20Foundations/09%20-%20Distribution.md), [Open Source](03%20-%20Open%20Source.md) | someone outside srctool hosts a sprout on their own GitHub, lists it, and a user installs it by drag and drop |
| **L9 1.0** | plugin API 1.0 frozen; Farmhand; system actions in Finder and File Explorer, with or right after the signed builds (ADR-57); Graft with the everyday loop; the rest of Graft (G1–G10) ships after 1.0 as Graft releases (ADR-43); signed installers, auto-update | | Overview "Done when" all checked |

## Working in parallel

The host and the first-party sprouts are built **at the same time**, in separate repositories (ADR-34, [ADR-44](02%20-%20Decisions.md)). The milestones above are integration points, not a queue: L3 to L7 are when each sprout runs inside Croft, not when work on it starts.

| Track | Can start | Before the host is ready | Joins Croft at |
|---|---|---|---|
| **Host** (`srctool/croft`) | now | L1 container, then L2 plugin API | — |
| **Contract** (`croft-protocol`, both SDKs, the fake host) | first, in L0 | manifest, RPC methods and core APIs as **plugin API v0**, published so every track builds against the same thing | L2 replaces the fake host with the real one |
| **Farmhand** (`srctool/farmhand`) | now | Rust sidecar that runs `claude` and reads its session store, tested against recorded `stream-json` output; views against the fake host | L3 |
| **Graft** (`srctool/graft`) | now | Rust sidecar: git engine, parsers tested against Kotlin Graft's fixtures; a `graft` CLI; views against the fake host | L4 |
| **Tend** | now | views on CodeMirror and xterm.js against the fake host | L5 |
| **Pollen** | now | `.http` parser, request runner, views against the fake host | L6 |
| **Bloom** (`srctool/bloom`) | now | Rust sidecar: folder walk, natural sort, thumbnail cache; grid and carousel views against the fake host | whenever ready, after L2; gates nothing (ADR-55) |
| **Bale** (`srctool/bale`) | now | Rust sidecar: read, write and test archives, stream one entry; views against the fake host | whenever ready, after L2; gates nothing (ADR-56) |
| **Petal, Bonsai, Trellis** + `croft-vector-ir` | IR first, then each | IR schemas and crate; each sprout's core and views against the fake host; Bonsai's runtimes | whenever ready, after L2; gate nothing (ADR-61) |
| **Greenhouse** | spikes now | emulator gRPC, scrcpy-style mirroring, simulator capture and `greenhouse-sim-helper`, as standalone spikes | L7 |

**Rules that keep it parallel**
- **The contract moves first.** A change to plugin API v0 lands in `croft-protocol` with a changelog entry before any sprout or the host uses it. Until 1.0 it may break, but only by a version bump every track sees.
- **The fake host is the shared test bed.** `sprout dev --browser` runs any sprout's views against it, so sprouts don't wait for L1 or L2.
- **Sidecars start as libraries.** Each sprout's Rust core is a crate with its own tests and, where useful, a CLI. Wiring it to the RPC layer is a thin step at integration.
- **Integration order is L3 → L7.** Farmhand joins first (ADR-49): it's thin, it's used every day while the rest is built, and it proves sidecars, permission prompts and the MCP server. Graft follows and proves the plugin API on the heaviest views; the others follow as the API settles.

## L1 sample sprouts

The container is proven before any real sprout exists, with two small sprouts written only for testing:

| Sample | Parts | Shows that |
|---|---|---|
| **Notes** | `list` (required), `preview` (optional) | install with part choice; turning a part off removes its view; data saved in the project |
| **Clock** | `clock` (required) | a second dock icon; switching focus keeps each sprout's state; floating dock |

## After 1.0: devices and remote

| Step | Gives |
|---|---|
| **R1** | headless host (`croft serve`) and remote projects over SSH, with port forwarding |
| **R2** | pairing and peer-to-peer links between your devices, relay fallback |
| **R3** | Croft on a phone, sprouts' views using sidecars on another device |
| **R4** | sprouts' mobile parts, WebAssembly sidecars |

See [Devices and Remote](../01%20-%20Foundations/17%20-%20Devices%20and%20Remote.md) (ADR-58).

## Later

| Item | Notes |
|---|---|
| A project suggests its field | `.croft/project.toml`; until then the user picks ([Fields](../01%20-%20Foundations/10%20-%20Fields.md)) |
| WebAssembly sprouts | the same RPC, hosted in a WASM runtime ([Plugin Model](../01%20-%20Foundations/03%20-%20Plugin%20Model.md) option B) |
| OS sandboxing for sidecars | per [Security and Permissions](../01%20-%20Foundations/05%20-%20Security%20and%20Permissions.md) |
| Tend: `lsp`, `run-debug`, `tests`, language extensions (Flutter first) | [Tend](../02%20-%20Sprouts/02%20-%20Tend.md), ADR-26 |
| Terminal-only, database client, log viewer sprouts | candidates |
| The rest of Graft (graph, sync, PRs, shelves…) as Graft releases | in Graft's milestone order |
