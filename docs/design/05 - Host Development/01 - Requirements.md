---
tags: [croft, host-development, requirements]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 01 - Requirements

The host's requirements, numbered so code and tests can point at them. Design is in the Foundations notes; this note turns it into checkable statements, tagged with the milestone that delivers each one ([Roadmap](../03%20-%20Project/01%20-%20Roadmap.md)). The work items are in [Work Breakdown](06%20-%20Work%20Breakdown.md).

## Users

| User | Needs |
|---|---|
| **The author** | one window for agent work, code, Git, APIs and devices, set up per kind of work |
| **A developer** | install only the tools they need; nothing heavy running in the background |
| **A sprout author** | build, test and share a sprout without any server, and trust that the API stays stable |
| **A non-developer** (streaming, media) | a clean empty app they set up with sprouts, in plain words |

## User stories

| ID | Story | Milestone |
|---|---|---|
| US-1 | As a new user, I set up my first field in a few steps and end with the sprouts I chose. | L1 |
| US-2 | As a user, I install a sprout by dropping a `.sprout` file and choose its parts. | L1 |
| US-3 | As a user, I open several projects in one window and switch between them from the title bar. | L1 |
| US-4 | As a user, I switch between sprouts from the dock and each one keeps its state. | L1 |
| US-5 | As a user, I keep work and personal setups apart as fields, each in its own window. | L1 |
| US-6 | As a user, I see what each sprout may do before it can do it, and answer prompts at run time. | L2 |
| US-7 | As a sprout author, I write a sprout against a documented API and test it without Croft. | L0–L2 |
| US-8 | As a user, my agents use my sprouts' tools through one local MCP server. | L2 |
| US-9 | As a user, I set keys for any command and use a real app menu. | L2 |
| US-10 | As a user, a companion view stays beside my work while I switch sprouts. | L2 |
| US-11 | As a user, I share a field as a file and someone else gets the same setup. | L8 |
| US-12 | As a user, updates are offered and checked, never forced, and I can roll back. | L8 |
| US-13 | As a user, I use Croft's actions from Finder and Explorer. | L9 |
| US-14 | (After 1.0) As a user, I work on a project on my VPS and use Croft on my phone. | R1–R3 |

## Functional requirements

### Window and container (L1)

| ID | Requirement |
|---|---|
| FR-1 | Start empty with onboarding: Welcome, Set up a field (Blank or Create your own), Add sprouts, Review and install, Open a project (Container › Startup). |
| FR-2 | Title bar: project tabs (shaped like a browser's) with status dots, `▾` menu, `+`, overflow; the field menu at the right beside notifications, its button an icon only; macOS overlay title bar, custom title bar on Windows and Linux. |
| FR-3 | Sprout dock on the left: one icon per workbench sprout, reorder, badges, context menu; pinned or floating with auto-hide (`mod+shift+D`); collapsed to icons or expanded with names, kept per field. |
| FR-4 | A sprout shows the project's files as a tree in its own side area, with the SDK's file tree component or its own drawing (ADR-71); a sprout opens and closes that area (`workbench.setSide`); decorations and context actions work in any tree. Until the host tree is removed it stays, with `show`, `hide` and `replace`. |
| FR-5 | Focus switching: the focused sprout's workbench fills the main area; others stay live or frozen by the memory budget. |
| FR-6 | Several projects per window; one active; per-project state restored on switch; Move to New Window. |
| FR-7 | One field per window; field menu: switch, New, New Window with Field, Duplicate, Edit, Export, Import, Delete. |
| FR-8 | Status bar with sprouts' items on the left and the host's on the right (live sprouts and memory, jobs). |
| FR-9 | Notifications: toasts and a notification center; dock badges. |
| FR-10 | Command palette `mod+shift+P` with prefixes `>`, none, `@`, `#`. |
| FR-11 | Settings as a tab: this field (Look, Keymap, Sprouts, Permissions), Croft (General, Devices, Storage, Memory, Agents, Updates, About), each sprout's own page. |
| FR-12 | Crash recovery panel per part: Restart, Show log, Turn the part off; restarts with backoff. |

### Sprouts (L1–L2)

| ID | Requirement |
|---|---|
| FR-20 | Install from a dropped `.sprout`, Browse…, or `croft://install?url=` (HTTPS only); verify the minisign signature before unpacking; pin the key. |
| FR-21 | Installer: signer, parts with defaults, permissions per part in plain words, expected memory, download size. |
| FR-22 | Dev mode: install from a folder with `sprout.toml`, reload on change, marked "Dev". |
| FR-23 | Enable and disable per field; choose parts per field; uninstall removes files, settings and secrets. |
| FR-24 | Updates: check declared sources daily (on by default, per sprout off), notify, ask again for new permissions, refuse a changed key unless confirmed; keep the previous version for rollback. |
| FR-25 | Serve each sprout's views from `sprout://<id>/` with a strict CSP; one iframe per view; pass theme tokens into frames. |
| FR-26 | Start sidecars lazily, JSON-RPC over stdio with LSP framing; stop idle ones after 5 minutes unless `keepAlive`; restart crashed ones with backoff. |
| FR-27 | Lifecycle events and `saveState` / `restoreState`; freeze by live memory budget, never the focused sprout or one whose save fails. |
| FR-28 | Extensions of a sprout's interface install only when a provider exists; version mismatch says which version is needed. |

### Plugin API and broker (L2)

| ID | Requirement |
|---|---|
| FR-40 | The plugin API v0 namespaces: commands, projects, events, fs, process, http, secrets, ui, settings, storage, lifecycle, tools, terminal, jobs, menus, switchers, companions, integrations ([Plugin API](03%20-%20Plugin%20API.md)). |
| FR-41 | Every call checked by the permission broker against the manifest and grants; denied calls return `-32000` and are logged. |
| FR-42 | Run-time prompts: Allow once, for this session, always; per host per project for network; project trust before processes run. |
| FR-43 | Openers and resources by URI; picking a default when two sprouts can open one. |
| FR-44 | Providers and interfaces: core (`scm`, `hosting`, `devices`, `testFramework`, `terminal`, `archive`) and sprout-published, versioned. |
| FR-45 | One local MCP server: `croft mcp` shim over a local socket with a per-user token; tools of enabled sprouts in the agent's field; activity log; allowed agents per field. |
| FR-46 | Keymap: every command bindable per field on a preset; switchers; scopes; conflict detection (ADR-50). |
| FR-47 | App menu: host menus plus the focused sprout's menu and sections; native on macOS, ≡ and Alt on Windows and Linux (ADR-51). |
| FR-48 | Companion area and rail; integrations decide where companions show (ADR-52–54). |
| FR-49 | PTYs for terminals; jobs with progress and cancel; binary streams for sidecars (video, thumbnails); per-sprout file streaming URLs with range support (on Linux, media elements pull the file instead, and a large ordinary MP4 can't seek, ADR-70). |

### Distribution, sharing and OS (L8–L9)

| ID | Requirement |
|---|---|
| FR-60 | `sprout` CLI: new, dev (`--browser`, `--croft`), validate, pack per target, keygen, sign. |
| FR-61 | `.croft-field` export (with options) and import through the normal installer. |
| FR-62 | Signed installers per OS; host auto-update through Tauri's updater. |
| FR-63 | System actions in Finder and Explorer through one host helper, off until turned on (ADR-57). |

### Devices (after 1.0)

| ID | Requirement |
|---|---|
| FR-80 | Core and shell split, device in resource addresses, no local assumptions in the API (built before 1.0, ADR-58). |
| FR-81 | `croft serve` headless host; Open Remote Project over SSH; port forwarding (R1). |
| FR-82 | Pairing and peer-to-peer links with relay fallback (R2). |
| FR-83 | Croft on phones and tablets: connect to a device, pick a field, sprouts as tabs (R3, ADR-60). |

## Non-functional requirements

| ID | Requirement | Source |
|---|---|---|
| NFR-1 | Installer under 20 MB. | Performance |
| NFR-2 | Cold start to the welcome tab under 1 s. On macOS the CI figure is informational; the gate is a measurement on real hardware (ADR-69). | Performance |
| NFR-3 | Switch focus to a live sprout under 100 ms; restore a frozen one under 500 ms; switch project under 300 ms. | Performance |
| NFR-4 | Memory with no sprouts under 150 MB on macOS and Windows and under 350 MB on Linux, counted as private memory over Croft and its webview processes (ADR-69); each extra live view under 50 MB; an idle Rust sidecar under 20 MB; inactive fields 0 MB. | Performance |
| NFR-5 | Views can't reach the network, the shell's DOM or other sprouts; only the host touches the OS. | Security |
| NFR-6 | Nothing installs or updates without a verified signature and the user's yes. | Distribution |
| NFR-7 | No Croft account or server is needed for anything. | ADR-19 |
| NFR-8 | Keyboard-only use of every host screen; screen-reader labels; 4.5:1 contrast in One Dark and One Light. | Conventions |
| NFR-9 | macOS, Windows and Linux at parity; Windows 10+ and current Ubuntu LTS. | ADR-2 |
| NFR-10 | Plugin API stable within a major version; deprecations one major ahead. | Plugin Model |

## Acceptance checks

L1's checks are the Container note's [Done when (L1)](../01%20-%20Foundations/07%20-%20Container.md) plus the budgets measured on all three OSes. Later milestones' checks are in the [Roadmap](../03%20-%20Project/01%20-%20Roadmap.md)'s "Done when" column; each is broken into tests in the Work Breakdown.
