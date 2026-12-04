---
tags: [croft, sprout-development, sdlc]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 01 - Lifecycle

How a first-party sprout goes from an idea to a release and is kept healthy after it. Every srctool sprout (Farmhand, Graft, Tend, Pollen, Greenhouse, Bloom, Bale) follows this; third-party authors may use it as a template. The other notes in this folder cover the repository, conventions, testing, and CI and release.

## Phases

```mermaid
flowchart LR
    I["1 Idea"] --> D["2 Decide"]
    D --> R["3 Requirements"]
    R --> X["4 Design"]
    X --> B["5 Build"]
    B --> T["6 Test"]
    T --> S["7 Release"]
    S --> M["8 Maintain"]
    M -. "feedback, bugs" .-> R
```

| Phase | Output | Where | Gate to the next phase |
|---|---|---|---|
| **1 Idea** | a short description: what problem, for whom, how it fits Croft | a chat, then the sprout's summary note in `croft/02 - Sprouts` | the author wants to pursue it |
| **2 Decide** | an ADR in Croft's log: name, place in the roadmap, how it fits (workbench, companion, integrations) | [Croft Decisions](../03%20-%20Project/02%20-%20Decisions.md) | ADR accepted |
| **3 Requirements** | user stories (`US-n`), functional requirements (`FR-n`) per part, non-functional requirements (`NFR-n`), out of scope, acceptance criteria | `projects/<sprout>/01 - Requirements` | **Definition of Ready** (below) for the first milestone |
| **4 Design** | architecture, protocol (RPC methods, events, MCP tools), UI specification with mockup artboards, storage formats, sprout-level ADRs | `02 - Architecture`, `03 - Protocol`, `04 - UI Specification`, `07 - Decisions` | design reviewed against the requirements; every FR of the milestone maps to a screen or a method |
| **5 Build** | code in the sprout's own repository, milestone by milestone, bottom to top (sidecar crate, protocol, views) | `srctool/<sprout>`; plan in `06 - Roadmap` | each task meets the **Definition of Done** |
| **6 Test** | automated tests at every level, the milestone's acceptance checks, performance budgets | [Testing](04%20-%20Testing.md) and the sprout's `05 - Development` | all required checks green on three OSes |
| **7 Release** | a signed `.sprout` per platform on GitHub Releases, changelog, listing updated | [CI and Release](05%20-%20CI%20and%20Release.md) | release checklist done |
| **8 Maintain** | triaged issues, security fixes, updates for new plugin API versions | the sprout's GitHub issues | — |

The vault holds **ideation and design**; the repository holds **code, tests and the docs that ship with it**. When a design note becomes code, the repo's `docs/` links back to the vault note it came from.

## The doc set of each sprout

Every first-party sprout has the same notes under `projects/<sprout>/`, so a developer knows where to look:

| Note | Answers |
|---|---|
| `00 - Overview` | what it is, its status, the doc map, done-when |
| `01 - Requirements` | who it's for, user stories, FR and NFR with IDs, acceptance criteria |
| `02 - Architecture` | parts, components, data flow, host APIs used, permissions, storage, errors |
| `03 - Protocol` | sidecar RPC methods and events, MCP tools, interfaces provided and used, schemas |
| `04 - UI Specification` | every screen with its states, keyboard, menus, accessibility, links to mockup artboards |
| `05 - Development` | repository layout, toolchain, commands, tests and fixtures specific to this sprout |
| `06 - Roadmap` | milestones broken into work items, dependencies on host milestones, risks and spikes |
| `07 - Decisions` | the sprout's own ADR log (decisions that don't affect Croft as a whole) |

Graft keeps its longer layout (one note per feature) because it was designed before Croft; its notes map onto the same set (Graft).

## IDs and traceability

| ID | Meaning | Example |
|---|---|---|
| `US-n` | a user story: "As … I want … so that …" | `US-3` resume a chat in the terminal |
| `FR-n` | a functional requirement, tagged with its part | `FR-12 [chat]` stream replies as they arrive |
| `NFR-n` | performance, security, accessibility, platform, reliability | `NFR-2` first token shown within 300 ms of arrival |
| `AC-n` | an acceptance check for a milestone | `AC-4` a chat started in Farmhand resumes with `claude --resume` |
| `M-n` | a sprout milestone (each sprout numbers its own) | `M1` first usable version |

Code and tests mention the ID they cover (`// FR-12`, `test("FR-12 streams replies…")`), so each requirement can be traced to code and checked. A requirement that no test covers is a known gap, listed in the milestone.

## Definition of Ready (a milestone can start)

- [ ] Its user stories and FRs are written, with acceptance checks.
- [ ] Every screen it adds has a mockup artboard or a UI spec entry with its states.
- [ ] Every sidecar method and event it adds is in `03 - Protocol`, with request, result and errors.
- [ ] The host APIs it needs exist in plugin API v0, or are listed as host work with a milestone (L-n).
- [ ] Permissions it needs are listed and justified.
- [ ] Risks that could stop it have a spike, and the spike is done.

## Definition of Done (a task or milestone is finished)

- [ ] Code merged to `main` with review; CI green on macOS, Windows and Linux.
- [ ] Tests at the right levels ([Testing](04%20-%20Testing.md)), named after the IDs they cover.
- [ ] States handled: loading, empty, error, offline where relevant, frozen and restored ([Host Screens](../01%20-%20Foundations/13%20-%20Host%20Screens.md)).
- [ ] Keyboard reachable, labelled for screen readers, passes contrast (ADR-37 colors).
- [ ] No new permission without updating the manifest and `02 - Architecture`.
- [ ] Performance budgets in the sprout's NFRs met on the reference machine.
- [ ] User-facing strings follow UX Writing rules.
- [ ] Changelog entry under "Unreleased".
- [ ] The vault note it came from is updated if the design changed while building.

## Branches, reviews and versions

| Topic | Rule |
|---|---|
| **Branches** | short-lived feature branches off `main`; squash or rebase merge; `main` is always releasable |
| **Commits** | Conventional Commits (`feat:`, `fix:`, `docs:`…), signed off for the DCO ([Conventions](03%20-%20Conventions.md)) |
| **Reviews** | every change reviewed; agents' changes reviewed hunk by hunk in Graft like anyone's |
| **Versions** | SemVer for the sprout. A minor version may add parts, commands and settings; a major version may remove them or need a newer plugin API. `api = "^1.0"` in `sprout.toml` states the plugin API it needs. |
| **Issue labels** | `type:` bug, feature, chore · `area:` part name · `priority:` p0–p3 · `good first issue` |

## Maintenance

| Duty | How often |
|---|---|
| Triage new issues | weekly |
| Security reports | answered within 3 working days; fixes released as patch versions; advisories on GitHub |
| Dependency updates | Renovate PRs weekly; security updates at once |
| New plugin API minor | test against it within a month of its release |
| New OS or toolchain release (Xcode, Android SDK, WebView2) | for sprouts that depend on it (Greenhouse), a check within two weeks |
| Deprecations | announced one minor version ahead, removed in the next major |
