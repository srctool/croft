---
tags: [croft, foundations, plugins]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 03 - Plugin Model

The plugin model is the **plugin API**: where sprouts mount and the only way they reach the host. It is the hardest design question in Croft and has to be settled before any Graft code is ported ([ADR-5](../03%20-%20Project/02%20-%20Decisions.md)).

## Boundary options

| Option | How | For | Against |
|---|---|---|---|
| **A. Web views + sidecar processes** (proposed) | views are sandboxed web bundles; logic runs in an optional separate process speaking JSON-RPC over stdio | any language for logic; a crash stays in its process; easy to permission; same idea as VS Code's extension host and LSP | a process per active sprout; RPC overhead; two halves to package |
| B. WebAssembly modules | logic runs in a WASM runtime (for example Wasmtime) inside the host, with host functions as the API | strong sandbox; one portable file per sprout; Zed does this | slower to build for; running `git` or test commands still needs host calls; the component model is still young |
| C. In-process web only | sprouts are JavaScript in the shell's webview | simplest; fastest to start | no isolation; any sprout can break or spy on another; no native work without host APIs for everything |
| D. Native libraries (`.dylib`, `.dll`, `.so`) | Rust or C ABI plugins loaded into the host | fastest | unsafe, no stable Rust ABI, one crash takes down the app; rejected |

**Decided:** A for 1.0, with the RPC protocol written so a WASM runtime (B) can host the same logic later (ADR-5). A view-only sprout (C-style, but sandboxed) is just option A without a sidecar.

## A sprout is a mini app

A sprout is a small app that lives in the container: it has an icon in the dock, its own **workbench** (the layout it shows when focused), and it can be installed and uninstalled as a unit ([Container](07%20-%20Container.md), [ADR-11](../03%20-%20Project/02%20-%20Decisions.md)).

### Languages in a sprout

A sprout has up to two halves, and only one of them is ever native code ([ADR-22](../03%20-%20Project/02%20-%20Decisions.md)):

| Half | Language | Needed |
|---|---|---|
| **Views** | **web**: HTML, CSS and TypeScript (or JavaScript), ideally with Camouflage's components | by every sprout that shows UI |
| **Sidecar** | **any language** that speaks JSON-RPC over stdio | only for work too heavy or too native for a web page |

Much of what a sidecar might do is already in the host's API: files (`fs`), processes (`process`), HTTP (`http`), secrets, and **terminals** (`terminal`, a real PTY run by the host). A sprout that only combines these needs no sidecar.

| Sprout | Views | Sidecar |
|---|---|---|
| **Graft** | TypeScript | **Rust**: runs `git`, parses its output, one write queue per repo; reuses Graft's parsers and fixtures |
| **Tend** | TypeScript (CodeMirror, xterm.js) | **Rust, small**: debug adapters, language servers, test commands and report parsing. Terminals use the host's PTY. |
| **Pollen** | TypeScript | none: requests through `http`, files through `fs` |
| **Samples** | TypeScript | `sample-clock` has a small Rust sidecar, so L1 tests one |
| **Third-party sprouts** | web | anything: Rust, Go, C#, Python, TypeScript… |

**How a sidecar ships**

| Sidecar written in | Ships as | User needs |
|---|---|---|
| Rust, Go, C#, Zig… | one compiled binary per OS target inside the `.sprout` | nothing |
| TypeScript | compiled to one binary (for example `bun build --compile`) | nothing |
| Python, Ruby, plain Node… | a script | the runtime installed; the manifest declares it, and the installer warns when it's missing |
| Later: WebAssembly | one `.wasm` file for every OS | nothing; Croft runs it (ADR-5 option B) |

Croft 1.0 doesn't bundle a JavaScript or Python runtime for sidecars. Authors compile to binaries or declare a runtime; WebAssembly closes the gap later.

### Parts

A sprout is made of **parts**: pieces the user can pick at install and turn on or off later ([ADR-12](../03%20-%20Project/02%20-%20Decisions.md)).

| Part rule | Detail |
|---|---|
| **Required or optional** | required parts are always on; optional ones have a default (on or off) |
| **Per OS** | a part may declare `os = ["macos"]`; on other systems it's hidden at install (Greenhouse's `ios-simulator`) |
| **Depends on** | a part can need another part; checking it checks its dependencies, unchecking a dependency unchecks what needs it |
| **Owns contributions** | every view, command, setting and sidecar belongs to a part; a part that's off contributes nothing |
| **Owns memory** | each part declares its expected memory, shown at install and used to free room before opening ([Performance](11%20-%20Performance.md)) |
| **Owns permissions** | permissions are declared per part, so the user approves only what the chosen parts need |
| **Per field** | parts are chosen per field: Tend in a Software field can have `run-debug` on while a Writing field has only `editor` ([Fields](10%20-%20Fields.md)) |
| **Turned on later** | enabling a part after install asks only for its new permissions; no reinstall |
| **Turned off** | its views close, its commands disappear, its sidecar stops; its settings and data are kept until uninstall |

Example, the [Tend](../02%20-%20Sprouts/02%20-%20Tend.md): `editor` (required), `terminal`, `run-debug`, `tests`, `lsp`.

### How a sprout looks

Croft can't restyle what's inside a sprout's iframe, so **a sprout's look is its author's choice** ([ADR-38](../03%20-%20Project/02%20-%20Decisions.md)):

| Sprout | Looks like Croft because |
|---|---|
| **srctool's sprouts** (Graft, Tend, Pollen, Greenhouse) | **the rule:** they're built on Camouflage Web with the field's theme, like the host (ADR-3) |
| **A third-party sprout on Camouflage** | it reads the `--camo-*` values the host passes into its frame, so it follows the field's colors, sizes and density automatically |
| **A third-party sprout on another stack** | only if it chooses: it can read the same `--camo-*` variables, or load `@srctool/sprout/base.css` (body, text, inputs, buttons, scrollbars mapped to the variables) |
| **A sprout with its own brand** | it doesn't; that's allowed |

**What always looks like Croft**, whatever the sprout: the title bar, field menu, project chips, dock (with the sprout's own icon), file tree, installer, permission prompts, notifications and dialogs the sprout asks the host to show (`ui` API). So the window stays one product even when a sprout's content area has its own style.

### Extensions

Some things you install aren't mini apps: they **add to one sprout**. The Flutter support for Tend is one. These are **extensions** ([ADR-35](../03%20-%20Project/02%20-%20Decisions.md)).

| Level | Is | Comes from | Installed | Example |
|---|---|---|---|---|
| **Sprout** | a mini app: dock icon, workbench, parts | anyone | by dropping a `.sprout` | Tend, Graft, Pollen, Greenhouse |
| **Part** | a built-in piece of a sprout, turned on or off | the sprout's author | chosen at install, toggled in Configure parts | Tend's `terminal`, `run-debug` |
| **Extension** | an add-on to one sprout | anyone | by dropping its own `.sprout` file | Flutter for Tend |

**How an extension works**
- Its manifest says which sprout interface it extends, and has no dock icon or workbench of its own:

  ```toml
  id = "srctool.tend-flutter"
  name = "Flutter"
  kind = "extension"
  extends = "srctool.tend/language@1"   # the interface Tend publishes
  ```
- A sprout that publishes an interface **accepts extensions** for it. Tend publishes `srctool.tend/language@1`; Greenhouse could publish one for new device types.
- **It shows up inside its sprout:** in the sprout's settings ("Tend → Extensions") and in the installer as "an extension for Tend", never in the dock.
- **Installing one without its sprout:** the installer offers to install a sprout that provides the interface first.
- **A version the sprout doesn't provide** (an extension for `language@2` when Tend provides `language@1`) installs but doesn't start; its row says "needs a newer Tend".
- **Everything else is the same as a sprout:** its own permissions, parts, expected memory, signature, sidecar, update source, and per-field on/off. Disabling the sprout disables its extensions.
- **Language extensions** are extensions of Tend's `language` interface: they say how to start a language server and debugger and add a few language-specific features ([Tend](../02%20-%20Sprouts/02%20-%20Tend.md)).

### Package (`.sprout`)

A sprout ships as one `.sprout` file: a zip archive with a signature. Dropping it on the window installs it ([Container](07%20-%20Container.md)).

```
code.sprout (zip)
├── sprout.toml              manifest
├── icon.svg              dock icon
├── views/                web bundles, one per view
│   ├── editor/index.html
│   └── terminal/index.html
├── sidecar/              optional, one binary per OS target
│   ├── aarch64-apple-darwin/code
│   └── x86_64-pc-windows-msvc/code.exe
└── SIGNATURE
```

Installed sprouts are unpacked into the host's data folder, one folder per sprout id and version, with **only this machine's sidecar binary** kept. A `.sprout` may hold several targets, or one (`my-sprout-0.1.0-aarch64-apple-darwin.sprout`) ([Performance](11%20-%20Performance.md)).

### Manifest (`sprout.toml`)

```toml
id = "srctool.tend"
name = "Tend"
version = "0.1.0"
api = "^1.0"                      # plugin API version it needs
license = "MPL-2.0"
icon = "icon.svg"
# forked_from = "srctool.tend"    # forks credit the original (ADR-20)

[scope]
state = "project"                  # or "field": state stays the same across projects (ADR-24)
# or "window": the sprout belongs to the window and keeps running across field switches (ADR-62, Farmhand)

[interfaces]
requires = ["scm"]                 # the installer suggests sprouts that provide it
recommends = ["devices"]
provides = ["srctool.tend/language@1"]   # an interface other sprouts can implement (ADR-30)

[workbench]                        # what the container shows when this sprout is focused
fileTree = "show"                 # "show", "hide", or "replace" with a side view
layout = ["side:tests", "main:editor", "bottom:terminal"]

[parts.editor]
required = true
title = "Text editor"
permissions = { fs = { read = ["project"], write = ["project"] } }

[parts.terminal]
default = true
title = "Terminal"
permissions = { terminal = true }

[parts.run-debug]
default = true
title = "Run and debug"
needs = ["editor"]
permissions = { process = ["user-approved"] }

[[contributes.views]]
id = "editor"
part = "editor"
area = "main"
entry = "views/editor/index.html"

[[contributes.commands]]
id = "code.save"
part = "editor"
title = "Save"
keybinding = "mod+s"
```

The manifest is **TOML**, like settings, `.croft-field` files and website listings (ADR-30). Field names are a sketch, not a contract.

**Parts are the author's.** No one adds a part to someone else's sprout; to add to a sprout, write an **extension** (below). A sprout never names another sprout as a dependency; it `requires` or `recommends` interfaces, and the installer suggests sprouts that provide them.

## Ready for other devices

Nothing in the plugin API assumes a sprout's sidecar or files are on the same machine as its views (ADR-58): views ask the host for files and streams instead of reading OS paths, resources are addressed by URI (which can name a device), and every call is async and cancellable. A sidecar with `fs.direct` may resolve a project URI to a path on its own device with `fs.localPath` (ADR-64); views never can. That lets a later Croft run a sidecar on a VPS or serve a phone ([Devices and Remote](17%20-%20Devices%20and%20Remote.md)).

## Contribution points

Every contribution names the part it belongs to.

| Point | A sprout adds | Example |
|---|---|---|
| **Workbench** | the layout shown when the sprout is focused, and whether the file tree shows, hides, or is replaced by the sprout's own side view; several named **layouts** if it has them, which the host turns into a switcher with keys, menu items and restore (ADR-68) | Tend: tree, editor, terminal; Graft: Changes in the tree's place; Bloom: Grid and Carousel |
| **Dock icon** | the icon and badge in the sprout dock | Graft: count of changed files |
| **File tree decorations** | badges and context actions on the host's file tree | Graft marks changed files |
| **Commands** | an id, title, optional keybinding and `when` condition | `graft.commit` |
| **Views** | a web view in an area: side, main, bottom | Graft's Changes, the editor's file tab |
| **View types** | a main-area tab type that opens a kind of resource | `diff`, `http-request`, `test-run` |
| **Openers** | "I can open files matching this", ranked, with the view that receives the file and whether it reads or edits it; the host hands the file over with `openers.handle` (ADR-67) | the editor opens `*.kt`, Pollen opens `*.http`, Bloom's `viewer` opens images |
| **System actions** | items in Finder's and File Explorer's right-click menu, under one Croft submenu shown by the host; off until the user turns it on ([System Integration](16%20-%20System%20Integration.md), ADR-57) | Bale's Extract Here, Bloom's Open in Bloom |
| **Integrations** | settings for working with another sprout through an interface; shown only when that sprout is installed and on in the field ([ADR-53](../03%20-%20Project/02%20-%20Decisions.md)) | Greenhouse › Integrations › Tend: devices as run targets |
| **Companion views** | a view that sits beside other sprouts, opened from the companion rail at the right edge or popped out; a sprout may have only companions and no workbench (ADR-54) ([Container](07%20-%20Container.md), ADR-52) | Greenhouse's device mirror |
| **Menus** | items in the app menu: its own menu, named after it, and a section in File, Edit, View and Help, shown while it's focused ([App Menu](15%20-%20App%20Menu.md)) | Farmhand › New Chat, Profile ▸ |
| **Switchers** | a list the sprout switches between; the host makes a picker, next and previous, and one bindable command per item ([Keymap](14%20-%20Keymap.md)) | Farmhand's profiles, Pollen's environments |
| **Status items** | a small label or icon | current branch |
| **Start actions** | an action on onboarding's last step and the field-ready screen | Graft's Clone a repository… |
| **MCP tools** | tools agents can call through the host's MCP server, marked `read` or `act` ([Agents and MCP](12%20-%20Agents%20and%20MCP.md)) | `devices_screenshot`, `graft_review_feedback` |
| **Settings** | a schema for its own settings, shown in the host's settings UI | Pollen's default timeout |
| **Context actions** | items in a file, selection or change menu | "Open in Pollen" on an OpenAPI file |
| **Providers** | an implementation of a host-defined interface | a Git hosting provider, a test framework adapter |

## Lifecycle

```mermaid
stateDiagram-v2
    [*] --> Installed: drop .sprout, choose parts
    Installed --> Active: focused, or an activation event
    Active --> Hidden: another sprout focused
    Hidden --> Active: focused again
    Hidden --> Frozen: not among the recently used (saveState)
    Frozen --> Active: focused again (restoreState)
    Active --> Inactive: project closed, idle, or disabled
    Inactive --> Active: activation event
    Active --> Crashed: sidecar exits
    Crashed --> Active: restart with backoff
    Installed --> [*]: uninstall
```

- **Activation is lazy.** A sprout starts when it's focused in the dock, or on an activation event: a project kind (`project:git`), a command, a file type.
- **Hidden keeps state.** When another sprout is focused, this sprout's views stay alive and get a `hidden` event so they can pause work.
- **Frozen saves memory.** When live sprout views exceed the live memory budget, the least recently used sprout (never the focused one) is frozen: `saveState()` is called, the iframe unloads, and `restoreState()` rebuilds it on focus. A sprout without the hooks, or whose `saveState` fails, stays hidden instead. A sprout that must keep working while hidden (recording) declares `keepAlive = true` ([Performance](11%20-%20Performance.md)).
- **Uninstall** removes the sprout's files, settings and secrets. Data the sprout wrote into projects (API collections) stays, because it belongs to the project.
- **Deactivation is clean.** The host sends `shutdown`, waits a short time, then kills the sidecar.
- **Updates** install side by side and switch on next activation.

## The API surface (plugin API)

| Namespace | Gives a sprout |
|---|---|
| `commands` | register and run commands |
| `projects` | open projects, the active one, roots, selection, active resource ([Projects and Events](04%20-%20Projects%20and%20Events.md)) |
| `events` | subscribe and publish typed events |
| `fs` | read, write and watch files, within granted scopes |
| `process` | spawn allowed executables, stream output |
| `http` | requests to allowed hosts |
| `secrets` | store and read secrets in the OS keychain, by name |
| `ui` | notifications, quick pick, input box, progress, confirm dialogs |
| `settings` | read the sprout's own settings |
| `storage` | a private folder for the sprout's data, with a size cap for caches |
| `lifecycle` | `saveState`, `restoreState`, `hidden` and `shown` events |
| `tools` | ask the host for an on-demand tool (a language server), downloaded once into Croft's tool cache |

Views call this through a small client library (`@srctool/sprout`) over `postMessage`. Sidecars call the same methods over JSON-RPC. Both are the same protocol, so one spec covers both.

## Versioning

- The plugin API is semver. A sprout declares `api = "^1.0"`, and the host refuses sprouts it can't serve.
- New methods are additive within a major version. A method is deprecated for one major before removal.

## Open questions

- [x] Boundary: A now, protocol ready for B (2026-11-26, ADR-5).
- [x] Manifest format: TOML (2026-11-26, ADR-30).
- [x] No bundled JavaScript runtime; WebAssembly covers it later (ADR-22).
- [x] Parts are fixed by the sprout's author; others extend a sprout through interfaces (2026-11-26, ADR-30).
- [x] Only through interfaces: `requires` and `recommends` in the manifest (2026-11-26, ADR-30).
- [x] The host passes Camouflage's values into each frame, since CSS properties don't cross into iframes ([Tech Stack](08%20-%20Tech%20Stack.md)).
