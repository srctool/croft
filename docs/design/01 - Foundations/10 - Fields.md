---
tags: [croft, foundations, fields]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 10 - Fields

> [!NOTE]
> **One sentence**
> A **field** sets up Croft for one kind of work: which sprouts are on, how they're configured, and how the window looks. A "Software" field has Tend, Graft and Pollen; a "Streaming" field has a stream deck, scene and recording sprouts. Every field works on **projects**: folders where a piece of work lives ([ADR-23, ADR-24](../03%20-%20Project/02%20-%20Decisions.md)).

## What a field holds

| A field holds | Software | Streaming |
|---|---|---|
| **Enabled sprouts** and their parts | Tend (editor, terminal, debug), Graft, Pollen | stream deck, scenes, recorder, chat overlay |
| **Sprout settings** | Tend's font size, Pollen's timeout | the overlay's colors, the recorder's format |
| **Look** | theme and density (One Dark, Compact) | One Light, Comfortable |
| **Keymap** | JetBrains keys | streaming hotkeys |
| **Dock** | order, pinned or floating | |
| **Recent projects** | repositories | stream setups, recording sessions |
| **Secrets** | GitHub token for work | streaming platform keys |

**Sprouts are installed once and enabled per field.** The `.sprout` lives in one place and updates once; each field keeps its own on/off switch, part choices and settings for it. Disabling a sprout in one field doesn't touch the others.

## Projects in every field

A project is **any folder where a piece of work lives**: a code repository, a stream setup (scenes, overlays, recordings), a video edit, a design. Sprouts save what belongs to the work inside it ([Projects and Events](04%20-%20Projects%20and%20Events.md)).

| Field | A project is | Saved inside it |
|---|---|---|
| Software | a repository | code, `api/` requests, `.croft/code/run.toml` |
| Streaming | a show or a session | scene layouts, overlays, recordings, chat logs |
| Video editing | an edit | timeline, cuts, exports |

So the project switcher and file tree work the same in every field ([Container](07%20-%20Container.md)). The same folder can be opened in two fields; each field keeps its own state for it, and what's saved in the folder is shared because it lives there.

### Sprouts choose where their state lives

```toml
[scope]
state = "project"    # Tend, Graft, Pollen, scenes, recorder
# state = "field"    # a clock, a chat overlay, a stream deck
```

| `state` | When the user switches projects | Examples |
|---|---|---|
| `project` (default) | the sprout's tabs, layout and selection switch to that project's (ADR-16) | Tend's open files, the recorder's session |
| `field` | the sprout keeps the same state; it can still read the active project | a chat overlay that stays connected, a stream deck's buttons |

A `field` sprout may still save into the active project when the user asks (for example "Save chat log to project").

## In the window

```
┌───────────────────────────────────────────────────────────────┐
│ ● ● ●  ◧ Software ▾ │ [ croft ▾ ]  [ graft • ]  [ camouflage ] + │
├──┬────────────┬───────────────────────────────────────────────┤
│◆ │ croft      │                                               │
│◆ │  src/      │      focused sprout's workbench                  │
│◆ │  docs/     │                                               │
│+ │            │                                               │
└──┴────────────┴───────────────────────────────────────────────┘
```

| Piece | Behavior |
|---|---|
| **Field menu** (title bar, at the right beside notifications) | its button works like a browser's profile button: a circle filled with the active field's color, holding its icon, with the names in the menu. Icons come from a fixed set (Material Symbols) with a color. Menu: switch field, New Field… (`mod+alt+N`), New Window with Field… (`mod+shift+N`), Duplicate, Edit (name, icon, color, look), Export…, Import a .croft-field…, Delete…. Fields open in another window are marked. |
| **Switching** | swaps the dock, settings, look, keymap and open projects in place; sprouts only enabled in the old field stop unless another window uses them |
| **Window-scoped sprouts** | a sprout with `scope = "window"` (Farmhand) isn't part of any field's dock settings and keeps running across switches; its chats stay pinned to their own field's project ([ADR-62](../03%20-%20Project/02%20-%20Decisions.md)) |
| **One field per window** | two kinds of work at once means two windows: "New Window with Field…". This is the one case where Croft opens another window. |
| **Keyboard** | `mod+alt+S` field switcher. The field's keys are in `keymap.toml`, a preset plus your changes ([Keymap](14%20-%20Keymap.md)) |

## First start

The window starts empty, and **onboarding** sets up the first field ([Container](07%20-%20Container.md), ADR-36):

1. **Welcome**, or drop a `.croft-field` file to skip ahead.
2. **Set up a field:** Blank, or Create your own field (name, icon, color). No kits are built in.
3. **Add sprouts:** dropped `.sprout` files, Browse…, or Find sprouts on the website; skippable.
4. **Review and install:** parts and permissions per sprout.
5. **Open a project:** optional.

**New Field…** in the field menu runs the same flow from step 2.

## Sharing a field

A field exports as a small **`.croft-field`** file, so a whole setup can be shared without a server ([Distribution](09%20-%20Distribution.md), ADR-19):

```toml
# software.croft-field
name = "Software"
icon = "code"          # from the fixed icon set
color = "blue"

[look]
skin = "material"
density = "compact"
theme = "one-dark"
keymap = "jetbrains"

[[sprouts]]
id = "srctool.tend"
download = "https://github.com/srctool/burin/releases/latest"
public_key = "RWQ…"
parts = ["editor", "terminal", "run-debug", "tests"]

[[sprouts]]
id = "srctool.graft"
download = "https://github.com/srctool/graft/releases/latest"
public_key = "RWQ…"

[settings."srctool.tend"]
fontSize = 13
```

- **Dropping it on Croft** offers to create the field, fetch the **latest release** of each listed sprout from its link (kits never pin versions) (each through the normal installer, signature and permissions), and apply the settings.
- **Choosing what goes in:** sprouts with their links, chosen parts, look and keymap are on by default; **sprout settings** are optional.
- **Never exported:** secrets, recent projects, history, caches, and dev-mode sprouts. A field file is safe to post.
- **List on the website** from the export dialog opens a pull request with the field as a starter kit.
- **Croft ships no kits.** The sprouts website lists fields as **starter kits** next to sprouts, so a sprout author can share a whole setup ("Rust development", "Streaming with OBS").

## What's shared and what's per field

| Data | Scope |
|---|---|
| Installed sprout files | shared by all fields |
| Sprout on/off, parts, settings, history, caches | per field |
| Secrets | per field and per sprout, in the OS keychain |
| Look, keymap, dock | per field |
| Open and recent projects | per field |
| Data a sprout saves in a project | in the project folder, seen by every field that opens it |
| Host settings (updates, telemetry off, language) | shared |

## Open questions

- [x] A project suggesting its field (`.croft/project.toml` saying "opens best in Streaming"): **nice to have, after 1.0**. Until then the user picks the field (2026-11-26).
- [x] Field icons: a **fixed set** from Material Symbols, plus a color (2026-11-26).
- [x] Starter kits always install the **latest** release of each sprout; no version pinning (2026-11-26).
