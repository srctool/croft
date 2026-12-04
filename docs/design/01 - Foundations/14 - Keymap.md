---
tags: [croft, foundations, keyboard]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 14 - Keymap

Every action in Croft is a **command**, and any command can get a hotkey. That includes switching sprouts and switching things **inside** a sprout, such as Farmhand's Claude Code profiles or Graft's git identities. You set keys in **Settings › Keymap**, per field ([ADR-50](../03%20-%20Project/02%20-%20Decisions.md)).

## What you can bind

| Kind | Commands | Default keys (`mod` is ⌘ on macOS, Ctrl elsewhere) |
|---|---|---|
| **Sprouts by position** | Focus the 1st…9th sprout in the dock | `mod+1…9` |
| **A sprout by name** | Focus Farmhand, Focus Graft… (one per installed sprout; it follows the sprout, not its place in the dock) | none; set your own |
| **Next and previous sprout** | in dock order | `mod+alt+]`, `mod+alt+[` |
| **Last sprout** | back to the sprout you used before | `mod+alt+;` |
| **Fields and projects** | field switcher, project quick switch, next project | `mod+alt+S`, `mod+P`, `ctrl+tab` |
| **A sprout's commands** | whatever it declares: `graft.commit`, `farmhand.newChat` | the sprout's defaults |
| **Switchers inside a sprout** | Switch profile…, Next profile, and **Switch to Work** / **Switch to Personal**, one per item | the sprout's default for the picker; items have none |

## Switchers: hotkeys for items inside a sprout

Some sprouts have a list of things you switch between: Farmhand's **profiles**, Graft's **git identities**, Pollen's **environments**, Greenhouse's **device tabs**. Those items change at run time, so they can't be written in the manifest as fixed commands. A sprout declares a **switcher** instead, and the host makes the commands:

```toml
[[contributes.switchers]]
id = "profile"
part = "profiles"
title = "Profile"                 # "Switch profile…", "Next profile"
keybinding = "mod+alt+P"          # opens the picker
```

| The host makes | Id | Key |
|---|---|---|
| a picker: **Switch profile…** | `farmhand.switcher.profile` | the declared default |
| **Next profile**, **Previous profile** | `farmhand.switcher.profile.next` / `.previous` | none |
| **Switch to <item>**, for every item the sprout reports | `farmhand.switcher.profile:work` | none; set your own, like `ctrl+alt+1` for Personal and `ctrl+alt+2` for Work |

- An item's command uses the item's **id**, not its name, so renaming "Work" to "Office" keeps the key.
- When an item is removed, its key stays in the keymap, marked "item missing", until you remove it or the item comes back.
- The sprout tells the host which item is current, so the picker and the command palette show a check.

## Where a key works

Each binding has a **scope**:

| Scope | Works when | Default for |
|---|---|---|
| **Anywhere in the window** | any sprout is focused | host commands (sprouts, fields, projects) |
| **In this sprout** | that sprout is focused | a sprout's own commands and switchers |
| **In a view** | a `when` condition is true (an editor has focus, a diff is open) | commands that declare `when` |

You can widen a sprout's command to **anywhere**. Then the key works from any sprout: it focuses the sprout first, then runs the command. For example, `ctrl+alt+2` from Tend switches Farmhand to the Work profile and shows Farmhand. Widening to anywhere is your choice per binding. A sprout can't make its own keys global.

## Settings › Keymap

A page in the field's settings group ([Host Screens](13%20-%20Host%20Screens.md) H25):

| Piece | Behavior |
|---|---|
| **Preset** | JetBrains (default for the Software field), VS Code, or Croft. Your changes sit on top of the preset. |
| **Search** | by command name, or by key: "Find by key" listens for a key and lists what uses it |
| **List** | grouped by source: Croft, then each sprout. Each row has the command, its key, its scope, and a mark if you changed it. |
| **Set a key** | click the key cell and press the keys. A second key can be added to the same command. |
| **Conflicts** | shown while recording: "`mod+alt+P` is used by Tend › Introduce parameter, in the editor". The scopes don't overlap here, so both can stay. If they overlap, you choose Replace or Cancel. |
| **Reserved** | keys the OS owns (`⌘Q`, `⌘Tab`, `⌘H`) can't be set; the field says so |
| **Reset** | per row, per sprout, or the whole field |

## Stored as a file

Keys are a plain TOML file in the field, so they're exported with the field ([Fields](10%20-%20Fields.md)):

```toml
# keymap.toml in the field's folder
preset = "jetbrains"

[[bind]]
command = "croft.focusSprout:srctool.farmhand"
key = "mod+alt+F"

[[bind]]
command = "farmhand.switcher.profile:work"
key = "ctrl+alt+2"
scope = "anywhere"

[[unbind]]
key = "mod+alt+["               # free it for something else
```

`mod` is saved as `mod`, so a field moves between macOS and Windows or Linux unchanged.

## Not in 1.0

- **System-wide hotkeys** that work while Croft isn't in front, which a streaming sprout would want. They need an OS-level permission and their own prompt. Later, with ADR-50 revisited.
- **Chords** (`mod+K mod+S`). Only the JetBrains and VS Code presets use them, so 1.0 loads chords from presets but can't record new ones.

## Open questions

- [x] Hotkeys for sprouts and for items inside a sprout, set per field in Settings › Keymap (2026-11-28, ADR-50).
- [ ] System-wide hotkeys, and their permission.
- [ ] Recording chords.
