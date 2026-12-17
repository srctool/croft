---
tags: [croft, foundations, container, ux]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 07 - Container

The container is what Croft is with no sprouts installed: a window, a welcome tab, a file tree and a sprout installer. It's milestone L1 ([Roadmap](../03%20-%20Project/01%20-%20Roadmap.md), [ADR-11](../03%20-%20Project/02%20-%20Decisions.md)).

## What the host has without any sprout

| Host feature | Shown when |
|---|---|
| **Welcome tab** | at first start, and whenever no sprout is installed |
| **Field menu** (create, switch, export fields) | always, in the title bar; first start creates the first field ([Fields](10%20-%20Fields.md)) |
| **Sprout installer** (install, uninstall, configure parts) | always reachable from the welcome tab and the command palette; drag and drop works anywhere in the window |
| **Sprout dock** (icons of installed sprouts) | once at least one sprout is installed |
| **File tree** | once a sprout is installed and a project is open |
| **Projects** (open, close, switch) | once a sprout is installed |

The file tree and projects exist only to serve sprouts, so the host keeps them hidden until a sprout is there to use them.

## Startup

**The container starts empty.** No dock, no file tree, no project switcher: the first start is **onboarding**, a short guided setup inside the window that ends with a field and its sprouts ([ADR-36](../03%20-%20Project/02%20-%20Decisions.md)).

```mermaid
flowchart LR
    W["1 Welcome"] --> S["2 Set up a field"]
    S --> B["3 Add sprouts"]
    B --> R["4 Review and install"]
    R --> P["5 Open a project (optional)"]
    P --> D["done: dock + file tree appear"]
    W -. "drop a .croft-field" .-> R
```

| Step | Shows | The user can |
|---|---|---|
| **1 Welcome** | one line on what Croft is: "Croft starts empty. Set it up for the work you do." and "Sprouts are plugins: small apps you install into Croft." | Get started; or **drop a `.croft-field` file** to jump to step 4 with everything filled in |
| **2 Set up a field** | two choices: **Blank** (a field named "My field", finish now and add sprouts later) or **Create your own field** (guided: name, icon from the fixed set, color, and a short "What is this field for?" note) | pick one; rename, icon and color can change any time |
| **3 Add sprouts** | a drop area for `.sprout` files, Browse…, and **Find sprouts on the website** (opens the sprouts website; its one-click install links come back here). Each added sprout shows its signer, size and expected memory | add or remove sprouts; **Skip, add sprouts later** |
| **4 Review and install** | one screen per sprout: parts to choose and permissions in plain words, as in the installer; then a progress list while files download and install | change parts; Back; Install |
| **5 Open a project** | the installed sprouts, Open Folder…, recent folders (none on first start), and **start actions** sprouts add (Graft adds Clone a repository…) | open or clone one or more projects; **Skip** |

- **Done:** the dock appears with the new sprouts, the field shows in the title bar, and the first sprout is focused. If a project was opened, the file tree and project switcher appear.
- **Every step but install can be skipped or gone back from.** Skipping step 3 still creates the field; the welcome tab then offers "Add your first sprout".
- **The same flow, from step 2,** runs for **New Field…** in the field menu ([Fields](10%20-%20Fields.md)).
- **Nothing is built in.** Croft ships no starter kits and no sprouts, not even srctool's; every field starts from the user's choices. Kits (`.croft-field`) and sprouts come from the website or from files the user has.
- **Offline:** onboarding works fully with dropped `.sprout` and `.croft-field` files; only "Find sprouts on the website" needs a network.
- Later starts restore each window's field, its projects and the last focused sprout.
- With sprouts installed and no project open, the welcome tab offers Open Folder and recent projects.

## Installing by drag and drop

1. The user drops a `.sprout` file anywhere on the window. The window shows a drop overlay ("Install sprout").
2. The installer opens with the sprout's name, icon, publisher, version and signature state.
3. **Choose parts:** a checklist of the sprout's parts. Required parts are checked and locked. Defaults come from the manifest ([Plugin Model](03%20-%20Plugin%20Model.md)).
4. **Permissions** for the chosen parts only, in plain words. Unchecking a part removes its permissions from the list.
5. Install. The icon appears in the dock.

Dropping a newer version of an installed sprout is an update; an older one asks before downgrading. "Browse…" in the welcome tab and the installer does the same as a drop. Dropping a **folder** with a `sprout.toml` installs it in dev mode, for sprout authors. There is no store: authors host `.sprout` files anywhere, and srctool's website only links to them ([Distribution](09%20-%20Distribution.md)).

## The Sprouts page

Settings › Sprouts lists every installed sprout for this field: version, signer, parts on, live memory, an **on or off switch for this field**, and Configure, Update or Reload (for dev-mode sprouts). Below it are sprouts installed but only used in other fields. Install from file…, Find on the website and Check for updates sit at the top.

## The sprout dock

There are two docks ([ADR-54](../03%20-%20Project/02%20-%20Decisions.md)): the **sprout dock** on the left for sprouts that take over the main area, and the **companion rail** on the right for views that sit beside them (below, under Companion area). A sprout with both, such as Greenhouse, has an icon in each.


| Mode | Behavior |
|---|---|
| **Pinned** (default) | a vertical strip at the left edge, beside the file tree |
| **Floating** | a small movable bar; can auto-hide to give the container more room, and shows on hover at its edge or with a shortcut |

- One icon per installed sprout **with a workbench**, in the user's order (drag to reorder). Companion-only sprouts aren't here.
- The dock ends with the installer icon.
- **Collapsed or expanded:** collapsed (the default) shows icons only; expanded shows each name beside its icon. A button in the title bar beside the project tabs expands or collapses it; a right click on it offers Expanded or Collapsed, and Docked or Floating (an icon's menu offers the same); each field keeps its choice. The companion rail takes the same two states when it's built.
- Right-click a sprout icon: Configure parts…, Disable in this field, Show in Sprouts, Check for updates, Pin or float the dock, Auto-hide, Uninstall….
- **Floating dock:** drag it anywhere; with auto-hide on it hides after 2 seconds and comes back when the pointer reaches its edge or with `mod+shift+D`.
- **Badges** on a dock icon come from its sprout (Graft's changed files) or the host (an update waiting, a crashed part).

## Switching focus

**Tapping a sprout icon switches the whole container to that sprout.** Each sprout has its own workbench: the layout of views it shows.

| Sprout | Its workbench |
|---|---|
| Tend | file tree, editor tabs, terminal, run and debug, tests |
| Graft | Graft's screens: changes, graph, branches, PRs |
| Pollen | collections, request tabs, responses, environments |
| Any third-party sprout | whatever it declares |

- **Switching keeps state.** The focused sprout stays live, and recently used ones stay live within a memory budget; beyond it, the least recently used are frozen (state saved, view unloaded) and restored when tapped, so going back shows exactly what was there ([Performance](11%20-%20Performance.md)). A sprout is told it's hidden so it can pause work.
- **The file tree is the host's**, shared by all sprouts. A sprout's workbench chooses one of three: show the tree, **hide** it, or **replace** it with its own side view (Graft shows Changes in its place). A sprout can also add actions and badges to the tree (Graft marks changed files). Decided 2026-11-26. Selecting a file sets the shared selection, so switching from Graft to Tend keeps the same file in focus.
- **Moving between sprouts.** "Open in Tend" from Graft's diff switches focus to Tend with that file open. This goes through openers, not through the sprouts knowing each other ([Projects and Events](04%20-%20Projects%20and%20Events.md)).
- Keyboard: `mod+1…9` focuses the nth sprout in the dock; `mod+alt+]` and `mod+alt+[` go to the next and previous; `mod+alt+;` goes back to the last one. Each sprout also has its own Focus command you can bind, which follows the sprout wherever it sits in the dock. All keys can be changed per field ([Keymap](14%20-%20Keymap.md)).

## Status bar, notifications and the command palette

| Piece | Behavior |
|---|---|
| **Status bar** | sprouts' status items on the left (branch, test summary); the host's on the right: live sprouts and their memory, background tasks with progress, a part restarting. Clicking the memory item opens Settings › Memory. |
| **Notifications** | toasts at the bottom right for things that need attention (an update ready, a helper restarting, an agent's `act` tool, a sprout frozen); a notification center in the title bar keeps the list with a count. Sprouts post through the `ui` API; the host decides how loud each one is. |
| **Command palette** | `mod+shift+P` anywhere. With `>` it lists commands from the host and every sprout, grouped by source; with no prefix it finds files and symbols; `@` finds projects and `#` fields. |

## Companion area

Some views are useful beside **every** sprout: a running device while you edit in Tend or chat in Farmhand. A sprout can offer such a view as a **companion**, and when you pin it the host shows it at the right edge of the window, outside the sprout's workbench, so it stays when you switch sprouts ([ADR-52](../03%20-%20Project/02%20-%20Decisions.md)).

```
┌ dock ┬ file tree ┬ focused sprout's workbench ───────┬ companion ──────┬ rail ┐
│ Farm │           │ Tend, Farmhand, Graft… (changes) │ Greenhouse:     │ [▯]● │
│ Tend │           │                                  │ Pixel 8 │iPhone │ [≡]  │
│ Graft│           │                                  │  [ screen ]     │      │
│ Green│           │                                  │                 │      │
└──────┴───────────┴──────────────────────────────────┴─────────────────┴──────┘
 left: sprouts that take over                          right: companions beside them
```

| | |
|---|---|
| **Companion rail** | a strip at the right edge with one icon per companion in this field; tap to open or close it. Shown only when a companion is installed. Badges come from the sprout (a running device). |
| **Opens and closes** | on its own beside the sprouts it has an integration with, and closed beside others. Tapping its rail icon opens it beside any sprout; **Keep open** in its menu leaves it open everywhere. Each project remembers it. |
| **Integrations decide** | which sprouts it opens beside on its own: those it has an **integration** with in this field, plus its own sprout ([ADR-53](../03%20-%20Project/02%20-%20Decisions.md)). Greenhouse's companion shows beside Tend, Farmhand and Graft when they're installed, and not beside Pollen. Each integration row in settings can turn it off for that sprout. |
| **Docked, collapsed, popped out** | docked at the right edge with a draggable width; collapsed to a thin strip with the sprout's icon; or popped out into a small always-on-top window, for a second screen |
| **Several companions** | one shows at a time; switch with the rail |
| **Cost** | a pinned companion keeps its sprout live (it isn't frozen). It pauses when collapsed, hidden or minimized. |
| **Safety** | it's still the sprout's sandboxed view, with the sprout's permissions and nothing more |
| **Keys** | Toggle <companion> for each one; `⌥⌘K` toggles the last one used; Pop Out Companion |

## App menu

Croft has a real app menu: the macOS menu bar, or a ≡ button in the title bar on Windows and Linux. The host owns it, and the focused sprout adds a menu of its own and sections in File, Edit, View and Help, so the menu changes when you switch sprouts ([App Menu](15%20-%20App%20Menu.md)).

## When something breaks

- **A part or sprout crashes:** its area shows an inline panel: what stopped, **Restart**, **Show log**, **Turn the part off**. The rest of the sprout and Croft keep working.
- **A sidecar or helper keeps crashing:** restarts with backoff, shown in the status bar and a notification ("attempt 2 of 5"); after the last attempt it stops and asks.
- **Nothing is lost:** a frozen or crashed view restores from its saved state ([Performance](11%20-%20Performance.md)).

Every screen is listed in [Host Screens](13%20-%20Host%20Screens.md).

## Window layout

Two directions: **projects along the top, sprouts down the left.** You choose which project, then which tool ([ADR-16](../03%20-%20Project/02%20-%20Decisions.md)).

```
┌──────────────────────────────────────────────────────────┐
│ ● ● ●  ╭ croft ▾ ╮ graft •  camouflage  +           🔔  ◧  │  project tabs; notifications, field menu
├──┬────────────┬──────────────────────────────────────────┤
│◆ │ croft      │                                          │
│◆ │  src/      │      focused sprout's workbench             │
│◆ │  docs/     │      (Tend, Graft, Pollen…)          │
│  │            │                                          │
│+ │            │                                          │
└──┴────────────┴──────────────────────────────────────────┘
 dock  file tree        container
```

The file tree shows only the active project. A sprout can hide it or replace it with its own side view; the switcher stays either way.

## Multiple projects

A window can have **several projects open**, and one is **active**. Croft doesn't open a new window per project, and doesn't use macOS window tabs: every project lives in one window and shares its sprouts, dock and settings.

### The project switcher

| Piece | Behavior |
|---|---|
| **Tabs** in the title bar | one per open project, in the user's order (drag to reorder); drawn like a browser's tabs: the active one takes the content's color and flows into it, the others are flat |
| **Status dot** on a tab | set by sprouts through the API: changed files from Graft, failing tests from Tend; one dot, the most urgent wins |
| **`▾` menu** on the active tab | all open projects (including ones that overflow), recent projects, Open Folder…, Close Project, **Move to New Window** (a second window in the same field with that project, ADR-33), Reveal in Finder |
| **`+`** | Open Folder… |
| **Overflow** | when tabs don't fit, the rest move into the `▾` menu |
| **Keyboard** | `mod+P` quick switch with search; `ctrl+tab` next project |
| **Drag a folder** onto the title bar | opens it as a project (a `.sprout` file dropped anywhere installs instead) |

- On macOS the tabs sit in the title bar beside the traffic lights (Tauri's overlay title bar). On Windows and Linux they sit in a custom title bar with the window buttons at the right.
- With no project open, the switcher shows only `+` and the welcome tab offers Open Folder and recent projects.

### Per-project state

Each project remembers **where you were in it**:

| Remembered per project | Example |
|---|---|
| the focused sprout | `croft` was in Tend, `graft` was in Graft |
| each sprout's open tabs and layout | Tend's open files, Pollen's open requests |
| selection and file tree expansion | the same file is selected when you come back |
| active parts are **not** per project | they're per field: turning a part off affects every project in that field |

Switching projects restores that project's focused sprout and its state. Sprouts with `state = "field"` (a chat overlay, a stream deck) keep their state across projects ([ADR-24](../03%20-%20Project/02%20-%20Decisions.md)). Enabled sprouts and their settings belong to the field ([Fields](10%20-%20Fields.md)).

### Sprouts and projects

- Sprouts act on the active project: Graft shows its repository, Pollen shows its collections. Changing the active project sends `project.activated` to every sprout.
- All installed sprouts work on every project. One project can use Tend, Graft and Pollen at the same time.
- **Sprout data lives in the project.** Pollen saves requests and environments as files inside the open project, so they're committed and reviewed with the code ([ADR-10](../03%20-%20Project/02%20-%20Decisions.md)).

## Done when (L1)

- [ ] First start shows only onboarding: no dock, file tree or project switcher until a field and its sprouts exist.
- [ ] "Create your own field" with three dropped `.sprout` files ends with those sprouts in the dock, each installed with the chosen parts.
- [ ] "Blank" ends onboarding at once with an empty field and the welcome tab offering "Add your first sprout".
- [ ] Dropping a `.croft-field` file on the welcome step goes straight to review and install.
- [ ] Dropping a sample `.sprout` installs it with only the chosen parts; its icon appears in the dock.
- [ ] Turning a part off in Configure parts removes its views and commands without reinstalling.
- [ ] Two projects open at once as tabs in the title bar; switching restores each project's focused sprout, tabs and selection.
- [ ] Chips overflow into the `▾` menu; `mod+P` switches projects.
- [ ] Switching between two sample sprouts keeps each one's state.
- [ ] The dock works pinned and floating (auto-hide).
- [ ] Uninstall removes the icon, the sprout's files and its secrets.

## Open questions

- [x] Several projects in one window, switched from the title bar, not separate windows (2026-11-26, ADR-16).
- [x] Inactive projects keep saved state, not live views; switching rebuilds them, within 300 ms (2026-11-26, ADR-25, [Performance](11%20-%20Performance.md)).
- [x] "Move to New Window": yes, a second window in the same field with that project (2026-11-26, ADR-33).
