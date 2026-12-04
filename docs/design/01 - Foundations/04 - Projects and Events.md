---
tags: [croft, foundations, state]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 04 - Projects and Events

Sprouts never import each other (principle 4 in [Vision and Scope](01%20-%20Vision%20and%20Scope.md)). They share state through the **projects** the host has open, and through **events** the host carries. In the farm metaphor, a field holds plots: each open project is a plot.

## Projects

A project is **any folder where a piece of work lives**: a Git repository with submodules, a stream setup with its scenes and recordings, a video edit. Projects belong to a field's open and recent lists, and the same folder may be open in two fields, each with its own state ([Fields](10%20-%20Fields.md), ADR-24). A window can have **several projects open**, switched from the title bar, and one is **active** ([Container](07%20-%20Container.md)). Each project remembers its focused sprout, tabs and selection.

| Field | Meaning |
|---|---|
| `id` | stable id for the project |
| `root` | its folder; submodules are nested roots under it |
| `kinds` | tags sprouts can activate on: `git`, `node`, `gradle`, `cargo`… detected by the host or added by sprouts |
| `active` | whether it's the active project in this window |
| `selection` | what the user has selected in it: files, a change, a range |
| `activeResource` | the resource in the focused tab |

- **Where a sprout's state lives:** `state = "project"` sprouts switch tabs and selection with the project; `state = "field"` sprouts keep one state across projects. Both can read and save into the active project.
- The host owns projects. Sprouts read them, and change only `selection` and `kinds` through API calls.
- **Every sprout works on every project.** Sprouts act on the active project; when it changes, every sprout gets `project.activated`.
- **Sprout data that belongs to a project lives in the project**, under its own folder or files the sprout chooses (Pollen's `api/`, Tend's `.croft/code/`). Data that belongs to the user (settings, history, secrets) lives in the host's data folder ([ADR-10](../03%20-%20Project/02%20-%20Decisions.md)).

## Resources

Anything a sprout can open or point at is a **resource**, named by a URI:

| Scheme | Example | Opened by |
|---|---|---|
| `file:` | `file:///repo/src/Main.kt` | Tend |
| `git:` | `git:///repo/src/Main.kt?ref=HEAD~1` | Graft (a file at a commit) |
| `diff:` | `diff:///repo/src/Main.kt?left=HEAD&right=worktree` | Graft or Tend |
| `.http` request file | `file:///repo/api/login.http` | Pollen |
| `test-run:` | `test-run:///2026-11-26T10:00` | Tend (`tests` part) |

Openers (see [Plugin Model](03%20-%20Plugin%20Model.md)) decide which sprout opens a resource. Opening a resource in another sprout switches the container's focus to that sprout. If two sprouts can open it, the user picks one and can make it the default.

## Events

Typed, versioned topics. A sprout declares the topics it publishes in its manifest; any sprout may subscribe.

| Topic | Published by | Payload |
|---|---|---|
| `project.opened`, `project.closed`, `project.activated` | host | project |
| `sprout.focused`, `sprout.hidden` | host | sprout id |
| `field.switched` | host | the new field (sprouts only enabled in the old one are stopped first) |
| `selection.changed` | host | new selection |
| `fs.changed` | host | paths changed under the root |
| `git.headChanged` | Graft | root, old and new HEAD |
| `git.changesUpdated` | Graft | root, counts |
| `test.runFinished` | Tend | run id, totals |

- Topics from a sprout are namespaced by its id, so two sprouts can't collide.
- Payloads are JSON with a schema in the sprout's manifest. A breaking payload change is a new topic version (`git.headChanged@2`).
- Events are fire and forget. A sprout that needs an answer calls a provider instead.

## Providers

When one sprout needs another sprout's capability, the host defines an interface and sprouts implement it.

| Interface | Implemented by | Used by |
|---|---|---|
| `scm` (status, diff for a file) | Graft | Tend (`git-gutter`), the file tree's badges |
| `testFramework` (discover, run, parse) | adapters for JUnit, Jest, cargo test… | Tend (`tests`) |
| `hosting` (PRs, issues) | GitHub provider in Graft | any sprout |
| `devices` (list, start, install, launch, screenshot) | [Greenhouse](../02%20-%20Sprouts/04%20-%20Greenhouse.md) | Tend's language extensions, any sprout |

| `srctool.tend/language@1` (start a language server and debugger, language features) | language extensions (Flutter first) | Tend (`lsp`, `run-debug`) |

This keeps sprouts replaceable: another Git sprout could implement `scm`, and Tend keeps working.

**Who defines interfaces** (ADR-30):
- The host defines the core ones: `scm`, `hosting`, `devices`, `testFramework`.
- A sprout may publish its own, **namespaced by its id and versioned** (`srctool.tend/language@1`), with a JSON schema in its manifest. A breaking change is a new version; a sprout may provide several versions at once.

## Open questions

- [x] The host defines core interfaces; sprouts may publish namespaced, versioned ones (2026-11-26, ADR-30).
