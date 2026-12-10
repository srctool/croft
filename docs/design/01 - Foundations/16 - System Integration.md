---
tags: [croft, foundations, os, integration]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 16 - System Integration

Sprouts can offer actions in the OS file manager, so you can right-click a file in **Finder** or **File Explorer** and choose, for example, *Croft › Compress with Bale* or *Croft › Open in Bloom*. **The host does the OS side** and sprouts only declare actions ([ADR-57](../03%20-%20Project/02%20-%20Decisions.md)). Drawn in the [System integration row of the mockup](https://claude.ai/artifact/K9JfSHbLPCuiBt3TVjUdpJ#page-host): Finder, File Explorer, a background job, and the settings.

## What shows

```
right-click a folder in Finder
  …
  Croft ▸  Compress with Bale…
           Open in Bloom
           ─────────────
           Open in Croft
```

- **One Croft entry with a submenu.** No sprout gets its own top-level item.
- The submenu lists the actions of sprouts that are installed and turned on in the default field (below), and only those that fit what's selected: Extract Here appears on archives, Open in Bloom on folders and media.
- **Open With › Croft** is offered for file types that any installed sprout opens (archives, images, `.http`…).

## Declaring an action

```toml
[[contributes.systemActions]]
id = "extractHere"
part = "browse"
title = "Extract Here"
command = "bale.extractHere"      # an ordinary command, with the selected paths
matches = ["*.zip", "*.7z", "*.tar.*", "*.rar"]
runs = "background"               # background | window
```

| `runs` | Means |
|---|---|
| **background** | Croft runs the command without showing a window (starting in the background if it isn't running), as a job; a system notification says when it's done or failed, with **Show** to open the result |
| **window** | Croft comes to the front, in the right field, and the sprout opens the files (Open in Bale, Open in Bloom), through its opener: the host hands them over with `openers.handle` (`reason: "systemAction"`), the same path as the file tree and **Open With › Croft** (ADR-67) |

The command gets the selected paths as its argument. Paths outside any open project are fine: the action works on them directly, with the same permission rules as dropping files on the window (Bale may write only where it extracts or saves): a hand-off grants the sprout exactly those files for the session, read or, if its opener edits, write (ADR-67).

## Per platform

| OS | How the host does it | Notes |
|---|---|---|
| **macOS** | a **Finder Sync extension** inside Croft's app bundle adds the Croft submenu to Finder's right-click menu | the user turns it on once in System Settings › Login Items & Extensions; Croft opens that page for them. Needs Croft signed and notarized. |
| **macOS, fallback** | **Quick Actions** (Services) listed in the app bundle | appear under Quick Actions in the right-click menu; used if the extension is off |
| **Windows 11** | a small **shell extension** (`IExplorerCommand`) registered with a sparse package identity, so it shows in the modern right-click menu | the classic registry entries are also written, so it works under "Show more options" and on Windows 10 |
| **Linux** | Nautilus (GNOME Files) extension, Dolphin service menu, Nemo action, written for the file managers found | there's no single standard; others get "Open With" only |
| **All** | file type registration for **Open With › Croft** | a standard part of the installer |

The shell side is one small, signed helper that the host owns, the same for every sprout. It passes the action and paths to Croft through `croft action <sprout>.<id> <paths…>` (the same local socket and token as `croft mcp`), and never loads sprout code into Finder or Explorer.

## Your control

Settings › General › **System integration** (Host Screens H31):

| Setting | |
|---|---|
| **Show Croft in the file manager** | the whole thing; **off until you turn it on** |
| **Actions** | each sprout's actions with a switch, so you can keep Compress and hide Open in Bloom |
| **Field for system actions** | which field's sprouts and settings they use, when you have several; default: the last field used |
| **Open With** | which file types list Croft |
| **Remove** | takes every entry out of the OS; uninstalling Croft does the same |

## Rules

- **Only the host touches the OS** ([Security and Permissions](05%20-%20Security%20and%20Permissions.md)). Installing a sprout never changes Finder or Explorer by itself; a new sprout's actions appear only after the whole feature is on, and the Sprouts page shows which ones a sprout adds.
- **Nothing runs on hover.** The menu is built from manifests the host already has; a sprout runs only when you pick its action.
- **Background actions are visible:** every one is a job in Croft's background tasks and gives a notification.

## When

It needs Croft signed (and notarized on macOS), which comes with the signed installers in 1.0 (L9). So it lands **with or right after 1.0**, with Bale (Compress, Extract Here, Extract to…, Open) and Bloom (Open in Bloom) as the first sprouts using it.

## Open questions

- [x] Sprouts can add actions to Finder and File Explorer through one host-owned Croft submenu (2026-11-29, ADR-57).
- [ ] Which Linux file managers to support first (Nautilus and Dolphin are the likely pair).
- [ ] Should a background action be able to ask a question (an archive's password) without opening the window? Drawn as a notification whose button opens a small Croft dialog, not the whole window.
