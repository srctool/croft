---
tags: [croft, sprouts, git]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 01 - Graft

> [!TIP]
> **Development docs**
> This note is the summary. The development-ready docs (requirements, architecture, protocol, UI specification, development, roadmap, decisions) are in Graft.

> [!NOTE]
> **One sentence**
> Graft is **all of Graft inside Croft**: every feature in Graft's design notes, built as a Croft sprout in the `srctool/graft` repository. It's the first sprout, and the reference for how sprouts are written.

## Full Graft, in Croft

The goal is **feature parity with Graft**, all 33 feature notes (Graft, [ADR-40](../03%20-%20Project/02%20-%20Decisions.md)). It's built in Graft's own milestone order:

| Graft release | Matches | Includes |
|---|---|---|
| first slice (Croft L4) | the everyday loop from G1–G3 | changes and diff, stage and commit, push and pull, switch branches, graph |
| with Croft 1.0 | the everyday loop | the first slice, polished; Croft 1.0 doesn't wait for more (ADR-43) |
| releases after Croft 1.0 | the rest of G1–G8 | stash, shelves, worktrees, submodule actions, profiles, SSH, local history, changelists, merge and rebase tools, GitHub PRs and issues, My Work |
| later releases | G9, G10 | agent worktrees and review, CI, stacks, fixup and absorb, bisect, patches, config editor, history rewriting |

Graft is still in development, so its design notes are the spec. When a Graft note changes, the sprout follows it. The mockup draws the sprout from those notes ([Croft host mockup, Graft page](https://claude.ai/artifact/K9JfSHbLPCuiBt3TVjUdpJ#page-graft)).

## Graft's window, inside Croft

| Graft (Kotlin app) | Graft in Croft |
|---|---|
| title bar with toolbar | Croft's title bar (field, project chips) stays on top; Graft's **toolbar** is the first row of its workbench: branch selector, undo and redo, Pull, Push, Branch, Shelve, Stash, the repo's profile, search |
| repo tabs | **Croft's project chips**: each repository or worktree is a project |
| left panel (Local, Remote, Worktrees, Shelves, Stashes, PRs, Issues, Stacks, Agents, Tags, Submodules) | the side area, **replacing the file tree** |
| center: graph; diffs, PRs, compare open in the center with a breadcrumb back | the main area, the same way |
| right panel: WIP changes and commit box, or commit details | a right area inside the workbench |
| bottom tool window: Git log, Operations, CI | the workbench's bottom area |
| status bar | status items in Croft's status bar: branch and ahead/behind, profile, guards, background tasks |
| Home and My Work tabs | a Home view in the main area when no repository is the active project |
| look: Graft's own skin | Croft's look (Material, One Dark, Compact, ADR-37 and ADR-38) |

Kotlin Graft stopped at G2 and is frozen as the sprout's reference (Graft, [ADR-41](../03%20-%20Project/02%20-%20Decisions.md)). The JVM code can't run as a sprout, so the sprout is a rewrite. What moves is Graft's design, and the Kotlin app's fixtures and known bugs become the sprout's tests.

## What carries over

| From Graft | Into the sprout |
|---|---|
| Drive the real `git` CLI, never a Git library (Graft ADR-2) | the sidecar runs `git` through the host's `process` permission |
| Git output parsers (`-z` formats) and their fixtures | rewritten in Rust in the sidecar; the same fixtures test both |
| One write at a time per repository (Graft ADR-3) | a write queue per root in the sidecar |
| Selection and patch model (stage by file, hunk, line) | same model |
| Op log, undo, Local History, commit guards | same behavior and storage formats where possible |
| Shelves as refs under `refs/graft/shelves/` (Graft ADR-5) | same refs, so shelves made with Kotlin Graft still show up in the sprout |
| Provider SPI (GitHub first) | implements Croft's `hosting` provider interface |
| Feature notes and Done-when checks | the sprout's acceptance tests |

## Graft's architecture in a sprout

Graft's layers fall on either side of the sprout's process boundary: the Rust sidecar below, the TypeScript views above, and the host taking what an app shell used to do (from the "Graft app vs lathe project" chat).

| Graft (Kotlin) | In Graft | Carries over |
|---|---|---|
| `:module:core:git`: `GitRunner`, write queue, `GitException` | Rust sidecar | almost as is |
| `:module:data:git`: commands, parsers, repositories, models | sidecar | yes, the same source → repository layering |
| use cases (`ShelveUseCase`, `PushUseCase`) | sidecar | yes |
| `RepositorySession` with `StateFlow<RepoSnapshot>` | one session per project root in the sidecar, pushing snapshot events to the views | yes, same idea |
| feature view models (Event → Action → State + Effect) | TypeScript in the views | yes, Croft's view convention (ADR-9) |
| one file each for Page, State, Event, Effect | the same files per view | yes |
| error codes `module-layer-function-type` | already Croft's | yes |
| `:app:desktop`, `:module:navigation`, the hosts | Croft's workbench and contribution points | no, the host does it |
| `core:security`, `preference`, `configuration`, `notification`, `watcher`, `network` | host APIs: secrets, settings, events (`fs.changed`), `http` | no, these move to the host |
| `:module:presentation` (window and operations state) | project chips and Croft's status bar | mostly host |
| `:app:cli` over a local socket | the `graft` CLI, and MCP tools through the host | changes shape |

**Three rules that map one to one**

1. **Feature modules become parts.** `graph`, `workingcopy`, `shelves`, `worktrees`, `submodules`, `changerequests` already never import each other, so they become the sprout's parts, each owning its views and commands.
2. **"Only `api` is public" becomes "only the RPC methods are public".** Views reach the sidecar only through its JSON-RPC methods; inside Rust, a crate's `pub` items play the `api` package's role.
3. **"Features never import each other" becomes "sprouts never call each other"** (ADR-7): the same rule, one level up.

## What's split out

Some Graft features belong in other sprouts in Croft:

| Graft feature | In Croft |
|---|---|
| Diff viewer, Markdown preview | a `diff` view type in Graft; Tend can open the same resources |
| Terminal and AI agents (identity for agents) | stays in Graft: it's git config |
| CI and Actions | Graft first; may move to its own sprout |
| CLI and MCP server | the CLI stays as `graft`; the MCP tools become Graft's contributions to the host's MCP server ([Agents and MCP](../01%20-%20Foundations/12%20-%20Agents%20and%20MCP.md)) |

## First slice: the everyday loop (L4)

The author reviews agents' work on GitHub. What he wants from Croft is to **open a project and do the daily Git work in it**, so the first slice is the everyday loop, matching what Kotlin Graft's G1–G2 already cover ([ADR-42](../03%20-%20Project/02%20-%20Decisions.md)):

1. **See what changed:** the Changes view (side area), files grouped by root, submodules as nested sections; the diff tab (main area), side by side or unified.
2. **Stage and commit:** by file, hunk and line; commit and amend; commit guards on.
3. **Push and pull:** to the tracked remote, force with lease only; fetch in the background.
4. **Switch branches:** the branch popup with recent, local and remote branches; create a branch; checkout.
5. **See where you are:** the graph with commit details (read-only), and a status item for the current branch and ahead/behind.

Local history, shelves, worktrees, PRs, stacks and the rest follow in Graft's milestone order. PR review comes later, since GitHub already covers it.

## Contributions

| Kind | Items |
|---|---|
| Workbench | focusing Graft in the dock shows Graft's own layout: Changes replaces the file tree on the side, diffs and later the graph in the main area |
| Dock badge | count of changed files in the active project |
| File tree | changed-file badges, "Stage" and "Discard" actions |
| Views | `changes` (side), `graph` (main, later), `diff` view type |
| Commands | `graft.stage`, `graft.unstage`, `graft.commit`, `graft.amend`, `graft.discard` |
| Events | `git.headChanged`, `git.changesUpdated` |
| Providers | `scm`, later `hosting` |
| Permissions | `fs` project, `process` git ssh gh, `network` the hosting APIs, `secrets` tokens |

## Done when (first slice)

- [ ] A project with two nested submodules shows every changed file in one Changes view.
- [ ] A hunk staged in Croft is staged in `git status`.
- [ ] A commit made in Croft pushes to origin, and a pull brings in a teammate's commit.
- [ ] Switching branches from the popup updates the Changes view, the graph and the status item.
- [ ] The parser fixtures from Graft pass in the Rust sidecar, matching Kotlin Graft's output.
- [ ] The author does a week of everyday Git work in Croft without the terminal.

## Open questions

- [x] Sidecar in Rust (ADR-22).
- [x] License: GPL-3.0-or-later, like Graft (ADR-8, [Open Source](../03%20-%20Project/03%20-%20Open%20Source.md)).
- [x] Repository: `srctool/graft`, with Kotlin Graft frozen on an archive branch as the reference (2026-11-26, ADR-41).
- [x] First slice: the everyday loop, since agents' work is reviewed on GitHub (2026-11-26, ADR-42).
- [x] Full Graft parity doesn't block Croft 1.0: the rest ships after, in Graft's milestone order (2026-11-26, ADR-43).
