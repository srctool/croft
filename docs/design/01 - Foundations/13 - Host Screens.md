---
tags: [croft, foundations, ux, screens]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 13 - Host Screens

Every host screen, what it's for, and the note that specifies it. The [Croft host mockup](https://claude.ai/artifact/K9JfSHbLPCuiBt3TVjUdpJ#page-host) draws each one; this note is the written spec that goes with it ([ADR-48](../03%20-%20Project/02%20-%20Decisions.md)). Sprout screens live on their own pages (Graft, Tend, Pollen) and in their sprout notes.

## The journey

```mermaid
flowchart LR
    A["first start: onboarding 1–5"] --> B["field ready: no project"]
    B --> C["working: project open, sprout focused"]
    C --> D["switch: fields, projects, sprouts, commands"]
    C --> E["manage sprouts: install, parts, updates, permissions"]
    C --> F["settings: look, storage, memory, agents"]
    C --> G["share a field, recover from problems"]
```

## Screens

| # | Screen | Shows | Spec |
|---|---|---|---|
| H1 | **Welcome** | empty window: what Croft is, Get started, drop hint | [Container](07%20-%20Container.md) |
| H2 | **Set up a field** | Blank or Create your own field: name, icon, color, purpose | [Fields](10%20-%20Fields.md) |
| H3 | **Add sprouts** | drop area, Browse…, Find sprouts on the website, added sprouts with signer, size, memory | [Distribution](09%20-%20Distribution.md) |
| H4 | **Review and install** | per sprout: parts, permissions, memory; total download | [Plugin Model](03%20-%20Plugin%20Model.md) |
| H5 | **Open a project** | installed sprouts, Open folder…, sprouts' own start actions (Graft's Clone) | Container, below |
| H6 | **Dropping a sprout** | drop overlay for a `.sprout`, a `.croft-field` or a folder | Container |
| H7 | **Field ready, no project** | dock, no file tree; open, clone, recent projects in this field; the field's sprouts | Container |
| H8 | **Sprout focused** | the workbench: title bar, dock, file tree, sprout views, status bar | Container, sprout notes |
| H9 | **Floating dock** | the dock as a movable bar with auto-hide; a sprout's dock menu | Container |
| H10 | **Field menu** | fields, New, New window, Duplicate, Edit, Export, Import, Delete | [Fields](10%20-%20Fields.md) |
| H11 | **Project menu** | find, open projects with status dots, recent, Open folder, Move to new window, Reveal, Close | Container |
| H12 | **Command palette** | commands from the host and every sprout, grouped by source, with prefixes | Container, below |
| H13 | **Two windows** | one field per window | Fields |
| H14 | **Sprouts in this field** | installed sprouts, on or off per field, parts, memory, updates, dev mode, sprouts only in other fields | Plugin Model, below |
| H15 | **Installing a sprout** | the installer after a drop: signer, parts, permissions, memory | Plugin Model |
| H16 | **Configure parts** | parts for this field, with memory and new permissions shown before applying | Plugin Model |
| H17 | **Update** | new version with new permissions; a changed signing key | [Distribution](09%20-%20Distribution.md) |
| H18 | **Permission prompt** | a run-time request: always for this project, this session, once, or no | [Security and Permissions](05%20-%20Security%20and%20Permissions.md) |
| H19 | **Settings › Look** | theme, density, fonts, accent for this field | Settings, below; ADR-37 |
| H20 | **Settings › Storage** | usage by part, sprout caches, the tool cache, rollback versions | [Performance](11%20-%20Performance.md) |
| H21 | **Settings › Memory** | live budget, live and frozen sprouts, external tools, Freeze and Stop | Performance |
| H22 | **Settings › Agents** | connect lines for agents, allowed tools per agent, blocked agents, activity | [Agents and MCP](12%20-%20Agents%20and%20MCP.md) |
| H23 | **Export a field** | what to include, the file preview, list on the website | Fields, below |
| H24 | **Notifications and recovery** | notification center, toasts, dock badges, a crashed part | Container, below |
| H25 | **Settings › Keymap** | preset, search by name or key, commands by source, recording a key, scope, conflicts | [Keymap](14%20-%20Keymap.md) |
| H26 | **App menu (macOS)** | the menu bar with Farmhand focused: host menus, the Farmhand menu with the Profile submenu, keys from the keymap | [App Menu](15%20-%20App%20Menu.md) |
| H27 | **App menu (Windows, Linux)** | the ≡ button in the title bar, and the menu row shown with `Alt` | [App Menu](15%20-%20App%20Menu.md) |
| H28 | **Companion docked** | Greenhouse's device mirror at the right edge with Tend focused, then with Farmhand focused | [Container](07%20-%20Container.md#companion-area) |
| H29 | **Companion popped out** | the device mirror in its own small window | Container |
| H30 | **A sprout's Integrations** | one row per available partner sprout, with its settings; nothing for partners not installed | [ADR-53](../03%20-%20Project/02%20-%20Decisions.md) |
| H31 | **Settings › General › System integration** | Croft in the file manager on or off, a switch per sprout action, the field for system actions, Open With types, Remove | [System Integration](16%20-%20System%20Integration.md) |
| H32 | **Open Remote Project** (after 1.0) | SSH hosts from `~/.ssh/config`, the folder, and the steps: connect, find or install Croft there, start `croft serve`, open | [Devices and Remote](17%20-%20Devices%20and%20Remote.md) |
| H33 | **A remote project** (after 1.0) | the project chip and file tree marked with the device, the link's latency in the status bar, the Ports tab with ports forwarded both ways | [Devices and Remote](17%20-%20Devices%20and%20Remote.md) |
| H34 | **Settings › Devices** (after 1.0) | this device and paired ones with how they're linked (here, SSH, direct, relay), and the Pair dialog with a QR code and a code | [Devices and Remote](17%20-%20Devices%20and%20Remote.md) |
| H35 | **Phone: connect** (after 1.0) | paired devices with their state, Pair a device | [Devices and Remote](17%20-%20Devices%20and%20Remote.md) |
| H36 | **Phone: pick a field** (after 1.0) | the device's fields as cards, like Safari's profiles | [Devices and Remote](17%20-%20Devices%20and%20Remote.md) |
| H37 | **Phone: sprouts as tabs** (after 1.0) | the field's sprouts as cards with previews, like Safari's tab overview | [Devices and Remote](17%20-%20Devices%20and%20Remote.md) |
| H38 | **Phone: in a sprout** (after 1.0) | Bloom streaming from the laptop; bottom bar "sprout · project" like Safari's address bar | [Devices and Remote](17%20-%20Devices%20and%20Remote.md) |
| H39 | **Tablet** (after 1.0) | sidebar with device and fields, sprouts as tabs on top, a companion in a split | [Devices and Remote](17%20-%20Devices%20and%20Remote.md) |

## Settings map

Settings open as a **tab in the main area** of the window, so "this field" always means the field in that window, and a change can be checked beside your work. Short, focused decisions (Configure parts, the installer, permission prompts, export) stay dialogs. Settings are in groups, so it's always clear what a change affects:

| Group | Pages | Applies to |
|---|---|---|
| **This field** | Look, Keymap, Sprouts, Permissions | the field in this window |
| **Croft** | General, Storage, Memory, Agents, Updates, About | the whole app, every field |
| **A sprout's own** | its settings schema (for example Tend › Parts, Editor, Terminal, Extensions, Run configurations) | that sprout in this field |

## States every host screen handles

| State | Shows |
|---|---|
| Loading | skeleton rows, no spinner under 300 ms |
| Empty | one sentence on why, plus the action that fills it |
| Offline | the sprouts website and update checks say they're offline; everything local keeps working |
| A sprout is frozen | its last state as a still image, restored on focus |
| A sprout or part crashed | an inline panel in its area: Restart, Show log, Turn the part off |

## Open questions

- [x] Settings open as a tab in the main area, not a separate window; focused tasks stay dialogs (2026-11-26, ADR-48).
