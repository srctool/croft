---
tags: [croft, overview]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# Croft

> [!NOTE]
> **One sentence**
> **Croft** is an open, modular desktop workspace. It starts as an empty container, and you install the tools you need as plugins (**sprouts**): small apps such as **Farmhand** (agent chat), **Tend** (code), **Graft** (Git), **Pollen** (API testing) and **Greenhouse** (devices), or a stream deck someone else wrote. You pick which parts of each to include, set Croft up per kind of work as **fields** (Software, Streaming…), and anyone can write their own sprouts.

> [!WARNING]
> **Design only**
> Nothing is built. The first milestone is the container (L1, [Roadmap](03%20-%20Project/01%20-%20Roadmap.md)). Kotlin Graft stopped at G2 and is frozen as the reference; `srctool/graft` becomes Graft (ADR-41).

> [!NOTE]
> **Name**
> **Croft**, chosen 2026-11-26 (it was **Lathe** from 2026-11-24), released under **srctool** ([ADR-47](03%20-%20Project/02%20-%20Decisions.md)). The names come from the garden and the farm, like Graft. Checks still open: [Naming](03%20-%20Project/04%20-%20Naming.md).

## Where the idea came from

The plan was to port Graft to Rust and Tauri once Camouflage ships as web components. But the tools needed for daily work (review, check, test) kept growing past Git, until the port looked more like an IDE. So Croft isn't one big app. It's a container where each user picks what to install.

| | **Graft (Kotlin, stopped at G2)** | **Croft** |
|---|---|---|
| Product | a Git client | a container where Git is one sprout |
| Stack | Kotlin and Compose Desktop | Rust host on Tauri 2, Camouflage web components |
| Features | all built in | sprouts you install |
| Git | `:module:data:git`, `:module:core:git` | the [Graft](02%20-%20Sprouts/01%20-%20Graft.md), the first and reference sprout |
| Extending it | CLI and MCP for agents | a public plugin API |

## The metaphor

A **croft** is a small farm worked by the person who lives on it: your own land, set up your way. You plant what you need, and it grows into the tools you work with.

| On the farm | In the product |
|---|---|
| **Croft** | the host: windows, layout, commands, settings, permissions |
| **Fields** | spaces of work: one field per kind of work (Software, Streaming), with its own sprouts and settings |
| **Plots** | the projects open in a field: any folder where a piece of work lives |
| **Sprouts** | plugins: small apps you plant and that grow into tools |
| **Farmhand, Graft, Tend, Pollen, Greenhouse** | the first sprouts: the help who does the work (agent chat), joining branches (Git), tending the code, carrying requests (API testing), growing under glass (devices) |

## Shape of the app

```mermaid
flowchart TB
    HOST["Croft host (Rust + Tauri 2)"] --> SHELL["shell UI: Camouflage web components"]
    HOST --> BROKER["permission broker"]
    HOST --> WP["projects + events"]
    HOST --> POST["plugin API (plugin API)"]
    POST --> AGENT["Farmhand"]
    POST --> GIT["Graft"]
    POST --> ED["Tend"]
    POST --> HTTP["Pollen"]
    POST -.-> THIRD["third-party sprouts"]
    BROKER --> OS[("files, processes, network, keychain")]
```

- **The container comes first.** First start shows only a welcome tab that onboards you to install a sprout, by dropping a `.sprout` file on the window. Installed sprouts appear as icons in a dock beside the file tree. Tapping one switches the whole container to that sprout: Tend shows the editor, terminal and debugger, Graft shows Graft. Several projects can be open in one window, switched from chips in the title bar, and every sprout works on every project ([Container](01%20-%20Foundations/07%20-%20Container.md)).
- **A sprout is a mini app made of parts.** You choose parts at install and turn them on or off later (ADR-12).
- **The host does almost nothing on its own.** Everything a user works with is a sprout, and first-party sprouts use only the public API ([Vision and Scope](01%20-%20Foundations/01%20-%20Vision%20and%20Scope.md)).
- **A sprout is sandboxed web views plus an optional sidecar process** speaking JSON-RPC (proposed, [Plugin Model](01%20-%20Foundations/03%20-%20Plugin%20Model.md)).
- **Only the host touches the OS.** Sprouts declare permissions and the user approves them ([Security and Permissions](01%20-%20Foundations/05%20-%20Security%20and%20Permissions.md)).
- **Sprouts never call each other.** They share projects, events and providers ([Projects and Events](01%20-%20Foundations/04%20-%20Projects%20and%20Events.md)).

## Doc map

**Foundations**
- [Vision and Scope](01%20-%20Foundations/01%20-%20Vision%20and%20Scope.md): goals, non-goals, users, principles.
- [Architecture](01%20-%20Foundations/02%20-%20Architecture.md): stack, host, layout, processes.
- [Plugin Model](01%20-%20Foundations/03%20-%20Plugin%20Model.md): the boundary options, manifest, contribution points, lifecycle, API.
- [Projects and Events](01%20-%20Foundations/04%20-%20Projects%20and%20Events.md): open projects, resources, events, providers.
- [Security and Permissions](01%20-%20Foundations/05%20-%20Security%20and%20Permissions.md): permissions, enforcement, threats.
- [Glossary](01%20-%20Foundations/06%20-%20Glossary.md): one meaning per term.
- [Container](01%20-%20Foundations/07%20-%20Container.md): startup, welcome tab, drag-and-drop install, the sprout dock, switching focus, several projects.
- [Tech Stack](01%20-%20Foundations/08%20-%20Tech%20Stack.md): libraries and tools for the host, shell, sprout views, sidecars, repo, CI and tests.
- [Distribution](01%20-%20Foundations/09%20-%20Distribution.md): sharing sprouts without a server: pack, sign, host anywhere, list on the sprouts website, install by drag and drop.
- [Fields](01%20-%20Foundations/10%20-%20Fields.md): setups per kind of work, projects in every field, sharing fields as starter kits.
- [Host Screens](01%20-%20Foundations/13%20-%20Host%20Screens.md): every host screen and where it's specified, the settings map.
- [Agents and MCP](01%20-%20Foundations/12%20-%20Agents%20and%20MCP.md): one local MCP server in the host; sprouts contribute tools for agents.
- [App Menu](01%20-%20Foundations/15%20-%20App%20Menu.md): the menu bar; the host's menus plus the focused sprout's menu.
- [System Integration](01%20-%20Foundations/16%20-%20System%20Integration.md): sprout actions in Finder and File Explorer, through one Croft submenu the host owns.
- [Devices and Remote](01%20-%20Foundations/17%20-%20Devices%20and%20Remote.md): Croft on several devices (VPS, phone), designed for now and linked after 1.0.
- [Shared Assets and Formats](01%20-%20Foundations/18%20-%20Shared%20Assets%20and%20Formats.md): `croft-vector-ir`, `.croft/assets.lock`, atomic writes, version drift, the `.bonsai` binary, export targets.
- [Keymap](01%20-%20Foundations/14%20-%20Keymap.md): hotkeys for every command, switching sprouts, and switchers inside sprouts (profiles, environments).
- [Performance](01%20-%20Foundations/11%20-%20Performance.md): budgets, keeping storage small, what's allowed to run, freezing sprouts.

**Sprouts**
1. [Graft](02%20-%20Sprouts/01%20-%20Graft.md): Git, starting with reviewing changes across submodules.
2. [Tend (Code)](02%20-%20Sprouts/02%20-%20Tend.md): editor, terminal and git marks first; language servers, debugging, tests and language extensions later.
3. [Pollen (API tester)](02%20-%20Sprouts/03%20-%20Pollen.md): Postman-style requests saved as files in the open project.
4. [Greenhouse (Devices)](02%20-%20Sprouts/04%20-%20Greenhouse.md): iOS simulators, Android emulators and Android phone mirroring inside Croft (proposed).
5. [Farmhand (Agent chat)](02%20-%20Sprouts/05%20-%20Farmhand.md): a chat with your own Claude Code whose sessions resume in Claude Code; personal and work profiles. The first sprout to join (L3).
6. [Bloom](02%20-%20Sprouts/06%20-%20Bloom.md) (Media): a gallery for any folder of images and videos, grouped by folder, as a grid or a carousel. Joins whenever it's ready.
7. [Bale](02%20-%20Sprouts/07%20-%20Bale.md) (Archives): compress, extract, and open an archive without extracting it, from its dock icon or the file tree. Joins whenever it's ready.
8. [Petal](02%20-%20Sprouts/08%20-%20Petal.md) (Vector illustration), 9. [Bonsai](02%20-%20Sprouts/09%20-%20Bonsai.md) (Motion and state machines, with app runtimes), 10. [Trellis](02%20-%20Sprouts/10%20-%20Trellis.md) (Layout and prototyping): the design trio, sharing `croft-vector-ir` (ADR-61).

**Host development**
- [Requirements](05%20-%20Host%20Development/01%20-%20Requirements.md): users, stories, FR and NFR with IDs and milestones.
- [Architecture](05%20-%20Host%20Development/02%20-%20Architecture.md): processes, crates, core modules, data on disk, main flows.
- [Plugin API](05%20-%20Host%20Development/03%20-%20Plugin%20API.md): the v0 reference: transport, handshake, namespaces, events, errors.
- [UI Specification](05%20-%20Host%20Development/04%20-%20UI%20Specification.md): sizes, components, states, keys and focus for the H-screens.
- [Development](05%20-%20Host%20Development/05%20-%20Development.md): repository, commands, test levels, CI, release.
- [Work Breakdown](05%20-%20Host%20Development/06%20-%20Work%20Breakdown.md): L0–L9 as work items, and the host work each sprout needs.

**Sprout development**
- [Lifecycle](04%20-%20Sprout%20Development/01%20-%20Lifecycle.md): phases from idea to maintenance, the doc set every sprout has, IDs, Definition of Ready and Done.
- [Repository Template](04%20-%20Sprout%20Development/02%20-%20Repository%20Template.md): layout, toolchain, commands, the fake host.
- [Conventions](04%20-%20Sprout%20Development/03%20-%20Conventions.md): code, errors, logging, strings, accessibility, licensing.
- [Testing](04%20-%20Sprout%20Development/04%20-%20Testing.md): test levels, fixtures, platforms, budgets.
- [CI and Release](04%20-%20Sprout%20Development/05%20-%20CI%20and%20Release.md): workflows, versions, signing, release checklist.
- Each sprout's own docs: Farmhand, Graft, Tend, Pollen, Greenhouse, Bloom, Bale, Petal, Bonsai, Trellis.

**Project**
- [Roadmap](03%20-%20Project/01%20-%20Roadmap.md): prerequisites and milestones L0–L9.
- [Decisions](03%20-%20Project/02%20-%20Decisions.md): the ADR log.
- [Open Source](03%20-%20Project/03%20-%20Open%20Source.md): licenses, branding rules for forks, repositories, contributing.
- [Naming](03%20-%20Project/04%20-%20Naming.md): how the name was picked and what's left to check.

**Design**
- [Croft host mockup](https://claude.ai/artifact/K9JfSHbLPCuiBt3TVjUdpJ): onboarding (welcome, field, sprouts, review) and the Software field (Tend focused, Graft focused, installing a sprout), in Material with Atom One Dark at Compact density (ADR-37). Sprouts have their own pages: Farmhand, Graft, Tend, Pollen. Design first; the build follows it.

**Reading order:** Vision, Container, Fields, Architecture, Plugin Model, then Projects, Security and Distribution. Tech Stack before writing code. The sprouts can be read in any order.

## Risks

- **No urgent need waits on it.** The author reviews agents' work on GitHub; what Croft adds is opening a project and doing everything in one window. So the container can be built properly first (ADR-41).
- **Platform before plugins.** The host, the plugin API and a sandbox all have to exist before any sprout is useful.
- **Scope.** An editor or an API tester is each a big project. Tend embeds an existing editor component.
- **The plugin boundary** shapes everything, so it's decided in L0, before any Graft code is rebuilt.
- **Webviews differ per OS.** Camouflage's open Tauri check on Windows and Linux is the first thing to prove.

## Done when

- [ ] 1.0 runs on macOS, Windows and Linux, signed, with auto-update.
- [ ] The plugin API 1.0 is documented, and a sprout written outside srctool is listed on the sprouts website and installs by drag and drop.
- [ ] The author works with Claude Code, does his everyday Git work, edits, calls an API and runs tests in one Croft window for a week.

## Open questions

- [x] The design trio Petal, Bonsai, Trellis with `croft-vector-ir` (ADR-61); Farmhand window-scoped with workbench and companion modes (ADR-62); shared asset rules (ADR-63) (2026-11-29).
- [x] Phones and tablets connect to a device, pick a field (like Safari profiles) and use sprouts as tabs (2026-11-29, ADR-60).
- [x] The agent's runs, builds and debugging happen in Tend, visible and stoppable, with a Terminal companion beside Farmhand (2026-11-29, ADR-59).
- [x] Croft across devices: protocol designed for it before 1.0; SSH remote projects, then peer-to-peer links and a phone app after 1.0; plain words, gardening only for host and sprouts (2026-11-29, ADR-58).
- [x] Sprout actions in Finder and File Explorer, through one host-owned Croft submenu, off until turned on (2026-11-29, ADR-57).
- [x] Bale, the archive sprout: a dock icon and workbench, file tree actions, archives open without extracting (2026-11-29, ADR-56).
- [x] Bloom, the media sprout: grid and carousel for any folder; built alongside and gating nothing (2026-11-28, ADR-55).
- [x] Two docks: workbench sprouts on the left, companions on a rail at the right (2026-11-28, ADR-54).
- [x] Integrations: settings for a pair of sprouts appear only when both are on; companions show with their integrations (2026-11-28, ADR-53).
- [x] Companion views: a sprout's view can be pinned beside every sprout; Greenhouse's device mirror with device tabs is the first (2026-11-28, ADR-52).
- [x] The app menu follows the focused sprout: host menus plus one menu per sprout (2026-11-28, ADR-51).
- [x] Hotkeys: any command can get a key per field; sprouts by position or name; switchers for items inside a sprout (2026-11-28, ADR-50).
- [x] Farmhand, the agent chat sprout on the user's own Claude Code, joins first at L3, before Graft; Claude Code only for 1.0; profiles per field (2026-11-28, ADR-49).
- [x] Name: Croft, under srctool (2026-11-24, ADR-1). Trademark search pending.
- [x] Stack: Rust host on Tauri 2 with Camouflage web components (ADR-2, ADR-3).
- [x] Sprout views are iframes, one origin per sprout (2026-11-26, ADR-18).
- [x] Sprouts are shared without a server: author-hosted `.sprout` files, a listing website, install by drag and drop (2026-11-26, ADR-19).
- [x] Host screens as drawn: settings map, Sprouts page, notifications, command palette prefixes, start actions, crash recovery (2026-11-26, ADR-48).
- [x] Sprout views are TypeScript; sidecars any language, Rust for srctool's Graft and Tend (2026-11-26, ADR-22).
- [x] Fields: setups per kind of work, sprouts installed once and enabled per field, one field per window (2026-11-26, ADR-23).
- [x] Projects in every field; a sprout's state follows the project or the field (2026-11-26, ADR-24).
- [x] Performance: one target installed, big tools on demand, sprouts kept live within a memory budget and the rest frozen, budgets checked in L1 (2026-11-26, ADR-25).
- [x] No VS Code extensions; Tend starts light and grows through language extensions (2026-11-26, ADR-26).
- [x] First start is onboarding in an empty container: Blank or create your own field, add sprouts, open a project; no built-in kits or sprouts (2026-11-26, ADR-36).
- [x] srctool's sprouts follow Croft's look by rule, other sprouts by choice; host chrome is always Croft's (2026-11-26, ADR-38).
- [x] Graft is full Graft as a goal; Croft 1.0 ships with its everyday loop and the rest follows (2026-11-26, ADR-40, ADR-43).
- [x] Pollen works like Postman and Bruno, in Croft's look (2026-11-26, ADR-39).
- [x] Three levels: sprouts (mini apps), parts (built-in pieces), extensions (add-ons to one sprout) (2026-11-26, ADR-35).
- [ ] Greenhouse for simulators, emulators and mirroring, as L7 after Pollen (ADR-27, proposed; each part needs a spike).
- [x] Agents use sprouts through one local MCP server in the host (2026-11-26, ADR-28).
- [x] Look: Camouflage's Material skin in Atom One colors, at Croft's compact sizes, density per field (2026-11-26, ADR-37, replacing ADR-17).
- [x] Host and first-party sprouts are built in parallel against a published plugin API v0 (2026-11-26, ADR-44).
- [x] First-party sprouts get their own names, like Graft (2026-11-26, ADR-45); working names Tend (Code), Pollen (API tester), Greenhouse (Devices) (ADR-46).
- [x] Graft's first slice is the everyday loop: changes, stage, commit, push, pull, branches (2026-11-26, ADR-42).
- [x] Kotlin Graft stops at G2 and is the frozen reference; `srctool/graft` becomes Graft (2026-11-26, ADR-41, replacing ADR-4).
- [x] The container is the first milestone; sprouts are mini apps of parts, installed by drag and drop, switched from the dock; several projects per window (2026-11-26, ADR-11 to ADR-15).
- [x] Plugin boundary: sandboxed web views plus sidecars now, protocol ready for WebAssembly later (2026-11-26, ADR-5).
- [x] Licenses: Apache-2.0 for the host, SDKs and samples; MPL-2.0 for srctool's sprouts; GPL for Graft (2026-11-26, ADR-8, ADR-21).
- [x] Forks of srctool's sprouts must rebrand: trademark policy, own id and key, website listing rules (2026-11-26, ADR-20).
- [x] Tend embeds CodeMirror 6 (2026-11-26, ADR-32).
- [x] A sprout can show, hide or replace the shared file tree (2026-11-26).
- [x] Projects are switched from chips in the title bar, all in one window (2026-11-26, ADR-16).
- [x] The UI says "Sprouts" everywhere; the welcome tab explains it once (2026-11-26, ADR-33).
- [x] Plugin model, trust, tooling and UI details settled (2026-11-26, ADR-30 to ADR-33).
