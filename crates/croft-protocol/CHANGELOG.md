# Changelog: the plugin API

Every change to the plugin API lands here, with a version bump, **before** the host or any sprout uses it (ADR-44). Until 1.0 a minor version may break; from 1.0 changes within a major are additive, and deprecations are announced one major ahead. The version is `croft_protocol::API_VERSION` and `@srctool/sprout`'s `API_VERSION`; sprouts declare the range they need as `api = "^0.7"` in `sprout.toml`.

A test (`fr40_every_api_version_has_a_changelog_entry`) fails when `API_VERSION` has no entry below.

## [Unreleased]

## [0.12.0], 2027-01-02

### Deprecated
- **`fields.current.mode` and `fields.changed`** (one kind of field). A field no longer has a kind; what changes is whether the sprout needs a project. `fields.current` still answers `mode`, `general` for a sprout with `needsProject = false` and `project` otherwise, so a sprout made before keeps working; `fields.changed` stays in the schema but the host never sends it.

### Added
- **`ui.doubleShift`** (Burrow). A notification to the sprout in front when the user presses Shift twice in a row (within 400 ms, no other key between) while the focus is outside its views, for example in Croft's top bar. A press inside a view is not reported: the view sees the keys itself. It is sent to every sprout, none has to ask, and a sprout that does not use it ignores it.
- **`parts.list`** (Burrow). A sprout reads which of its own parts are on in its field: `{ parts: [{ id, title?, required, on }] }`, in the manifest's order, only the parts that work on this system; a required part is always on. Read only (Settings turns parts on and off), no permission, and there is no notification: a sprout whose parts change is started again.
- **`commands.setChecked { id, checked }`** (Burrow). A sprout says whether the menu item of one of its own commands, one its `[[contributes.menus]]` entry marks `toggle = true`, shows a check mark. The host keeps it until the sprout changes it or stops, and builds the menu again. A command the sprout does not own is refused (-32000).
- **`[field] needsProject`** (srctool/croft, one kind of field). A boolean, default `true`: whether the sprout works only while a project is open. A sprout with `needsProject = false` works in any field and, with no project open, reaches only its own storage, what its manifest declares for network and programs, and `projects.open` (which asks per folder, or needs no question with the whole-computer grant). Calls on the `project` file scope then fail with "no project open". It replaces `[field] modes`, which stays accepted and deprecated: `general` in `modes` means `needsProject = false`, so a sprout made before this keeps loading and behaving as it did.
- **`contributes.tabs`, `ui.setTabs` and the tab events** (srctool/croft, the top bar follows the active sprout). A sprout that declares `[[contributes.tabs]]` (a `part`) sends its own tabs with `ui.setTabs { tabs: [{ id, title, dirty?, closable? }], activeId? }` and Croft draws them in the top bar while that sprout is the active one; a sprout without tabs keeps the project tabs. At most 32 tabs with unique ids (1 to 128 characters), titles up to 64 characters, no icons yet; `activeId`, when given, is one of the ids; the host may coalesce quick updates; no permission. The tab ids are the sprout's own and are not Croft projects. The host tells the sprout what the user did with three notifications: `ui.tabActivated { id }`, `ui.tabClosed { id }` (the strip changes only when the sprout sends the new tabs) and `ui.tabRequested {}` (the + button). Needs the next minor, `0.12.0`; no version bump in this change.
- **`icon` on `contributes.companions`** (srctool/croft, the companion rail). Optional path of the companion's own one-colour SVG. The rail draws it as a plain glyph in the theme's colour, not the sprout's tile; without it the rail uses the sprout's `icon` as a glyph, and without either a generic panel glyph. The rail never shows an initial. Needs `0.12.0`.
- **`contributes.windows`, `ui.openWindow`, `ui.windowParams` and `ui.windowClosed`** (srctool/croft, tool windows). A sprout declares `[[contributes.windows]]` (`id`, `part`, `title`, `view`, and optionally `minWidth`, `minHeight`, `width`, `height`) and opens one with `ui.openWindow { id, params? }`. The host makes a separate native window that belongs to the sprout, showing only that view, with the sprout's own permissions, field and theme and no wider access; one window per `id`, so opening it again brings it forward and sends the new `params` to the sprout's views as `ui.windowParams`. The sprout is told when it closes with `ui.windowClosed`; it also closes with the sprout. An `id` the sprout did not declare fails with `-32602`. No new permission.

### Version
- **The plugin API is `0.12.0`**, for `croft-protocol`, `srctool-sprout`, `@srctool/sprout` and `@srctool/fake-host`: additions and one deprecation under 1.0 are a minor. `api = "^0.6"` to `"^0.11"` sprouts still load; `[field] modes` and `fields.current.mode` still work.

## [0.11.0], 2026-12-30

### Added
- **`besideSelf` on `contributes.companions`** (srctool/croft, the companion rail). `besideSelf = false` keeps a companion from opening beside the sprout it belongs to; it still opens beside the sprouts it has an integration with. The default is `true`, as before. Companion rail: it lists, beside the focused sprout, only the companions that may show there (its own, unless it opted out, and those of the sprouts it has a turned-on integration with, plus the one that is open), and is hidden when there are none. Needs the next minor, `0.11.0`; not a version bump in this change.
- **`fs.read` and `fs.write` scope `"computer"`** (srctool/burrow). A sprout that declares `permissions = { fs = { read = ["computer"] } }` (and `write = ["computer"]` to change files too) can open any folder or disk with `projects.open`, with no question per folder, and read (and change) the files in what it opened. The install screen says "Read and change every file on this computer" (or "Read every file…"); pressing Install is the one yes, kept as a grant (`fs.computer`) that Settings › Permissions can revoke. An update that adds the scope to a sprout that didn't have it asks again, on its own, before it installs. Without the grant (revoked, or never given) the declaration does nothing and `projects.open` asks per folder as before. Needs the next minor, `0.11.0`; no version bump in this change.

### Version
- **The plugin API is `0.11.0`**, for `croft-protocol`, `srctool-sprout`, `@srctool/sprout` and `@srctool/fake-host`: an addition under 1.0 is a minor. `api = "^0.6"` to `"^0.10"` sprouts still load.

## [0.10.2], 2026-12-29

### Fixed
- No change to the plugin API. The `croft` command (`croft mcp`, `croft serve`) reads its folders from `CROFT_HOME` like the app, so a test run started with its own `CROFT_HOME` reaches that instance and not the user's own Croft (srctool/croft#356).

### Version
- **The plugin API is `0.10.2`**, a patch with no API change; `api = "^0.10"` sprouts load as before.

## [0.10.1], 2026-12-29

### Fixed
- No change to the plugin API. Croft finds the programs a sprout may run (`process.spawn`, `terminal.open`) in the usual places too (Homebrew's folders, `/usr/local/bin`, `~/.local/bin`, `~/.cargo/bin`) when it was started from the Dock or a launcher with the system's short `PATH`, and passes that search path to the program. A general field's empty page offers the sprouts that can open there, and the kind choice in Edit field is readable again.

### Version
- **The plugin API is `0.10.1`**, a patch with no API change; `api = "^0.10"` sprouts load as before.

## [0.10.0], 2026-12-28

### Added
- **`fs.copyTo { uri, to }`** (srctool/croft#342). Copies a file of the calling project into **another project the field has open** (`to` is a `croft://` address there). The sprout needs `fs.read`, gets **no write access** to the other project, and Croft asks the user every time, showing the destination, with only Allow once or Don't allow (permission `fs.copy`, never "always"). `-32003` when something is already there, `-32000` for a project the field hasn't open, a path that leaves it, `.git`/`.croft`, or a refusal. Files up to 4 MiB.
- **`providers.extensions { interface }`** (srctool/croft#305). The sprout that provides an interface asks for the extensions installed against it: the ones on in the current field whose `extends` names the interface (a name without a version matches every version), each with `id`, `version`, its whole `manifest` (a manifest has no tables of an extension's own: its data lives in files in `dir`) and, for the provider's sidecar only, `dir`, the folder its files are in. Any other sprout gets `-32000`. A change notification isn't part of this yet: ask again when it needs the list (a change notification can follow).
- **`projects.open` in a general field, and `projects.close { projectId }`** (field modes, srctool/croft#292). In a general field Croft manages no projects: `projects.open` makes the folder a **hidden project of the calling sprout**, shown nowhere and seen by no other sprout, and `projects.list`, `projects.active` and `projects.roots` answer for the sprout's own folders only. `uri` becomes optional there: with it Croft asks once per folder as before; without it Croft shows the system folder picker, which is the consent (cancelled: `-32001`). `projects.close` ends one of them (`-32004` in a project field). Everything that works on a project (`fs`, `openers`, `process.cwdPath`, state, `croft://` addresses) works on a hidden one unchanged. A project field is as before, with `uri` required.
- **`fields.current` and `fields.changed`** (field modes, srctool/croft#291). `fields.current` answers `{ id, name, mode }` for the field the calling sprout is on in; `mode` is `"project"` (Croft manages projects) or `"general"` (each sprout opens the folders it needs). It needs no permission. `fields.changed { mode }` tells each sprout on in the field when the field's mode is edited. A client that treats an unknown mode as `"project"` keeps working if a mode is added later.
- **Manifest `[field] modes = ["project", "general"]`** (default `["project"]`): the kinds of field the sprout works in. Croft doesn't offer a sprout in a field of a kind it doesn't list (the dock hides it), so every sprout that exists today stays project-only until its author opts in. A 0.6 to 0.9 host refuses a manifest with unknown keys, so a sprout with `[field]` declares `api = "^0.10"`.

### Version
- **The plugin API is `0.10.0`**, for `croft-protocol`, `srctool-sprout`, `@srctool/sprout` and `@srctool/fake-host`: an addition under 1.0 is a minor. `api = "^0.6"` to `"^0.9"` sprouts still load.

## [0.9.0], 2026-12-26

### Added
- **`companions.dock { viewId }` and `companions.openWorkbench { viewId }`** (Farmhand's two modes; srctool/croft#314). `dock` moves the sprout from its workbench to its companion: Croft focuses the sprout focused before it and shows the companion there, and keeps showing it beside whichever sprout is focused next until the sprout hides it or the user closes it. `openWorkbench` moves it back: the companion closes and Croft focuses the calling sprout. Both need an open project (what the project keeps) and a declared companion, as `show`; `dock` with no earlier sprout leaves the focus where it is.
- **`contributes.settings` entries of kind `number`, `text`, `path`, `choice` and `switch`** (srctool/croft#252), beside `button`. Each has `key`, `label` and `default` of the kind's type; a number may have `min`, `max`, `step`, a choice needs `options = [{ value, label }]` and its default is one of them, a path may have `mode = "file" | "folder"`. A wrong default is refused at install. Croft shows them under the sprout in Settings, keeps the value in the field's settings, `settings.get` answers the default until the user sets one, and `settings.changed { key, value }` is sent when the user changes it.
- **`mcp.call` carries `caller { agent, chat? }`** (Tend names an agent's terminal tab after its chat; srctool/croft#251). `agent` is the name the agent's MCP client gave; `chat { id, title? }` is there only when the client said it, in the `tools/call` request's `_meta["croft/chat"]`, and is never guessed. Old hosts don't send `caller`, so a sprout treats it as optional.
- **Topic `<farmhand id>.agent.command` and its payload type `AgentCommandPayload { agent, chat?, command, cwd?, output? }`** (srctool/croft#251). It is published by Farmhand (a sprout topic, not a host one) so another sprout, such as Tend, can mirror an agent's own shell commands read only; it subscribes with `events.subscribe`. Documented here and in the SDK types; the host adds no method.
- **`terminal.open` takes `command { program, args? }` and `env`** (Tend's agent run tabs; srctool/croft#250). With `command` the terminal runs that program in place of a shell (`shell` is ignored), ends with it, and `terminal.exit` carries its exit code. The program is allowed as `process.spawn` allows one: a name on the search path must be in the sprout's `process` permission, a path is only a program in the sprout's own storage (`process = ["storage"]`). `env` is a string map added to the terminal's environment; names starting with `CROFT_` (any case) and malformed names are refused with `-32602` `croft-terminal-open-invalid`. Without `command` and `env` nothing changes.
- **`companions.show { viewId }` and `companions.hide { viewId }` are served** (Farmhand's two modes; srctool/croft#281). The methods were in the schema and the fake host but the real host answered `-32601`. `viewId` is the `id` of a `[[contributes.companions]]` the calling sprout declared and the field has on; anything else is `-32002` `croft-companions-call-notFound`. `show` opens it beside the sprout that asked (as the rail icon does, and expands a collapsed area), `hide` closes it if it is the open one and keeps it from opening by itself again. What shows is kept with the open project, as when the user uses the rail, so with no project open the call is `-32002` `croft-companions-call-noProject`. No schema change, so no version bump on its own.
- **`projects.worktrees { projectId? }` → `{ worktrees: [{ uri, branch?, head?, current }] }`** (Tend's worktree pill; srctool/croft#275). The worktrees of the repository the project is in, the main one first; each `uri` is a `file://` address `projects.open` takes, `branch` is absent for a detached head, `current` marks the project. Empty for a project that isn't in a git repository. The host reads the git directory, so a sprout in a linked worktree needs no access outside its project. Needs the permission to read the project's files (`fs` read). Errors: `-32002` `croft-api-projects-worktrees-notFound` for a project that isn't open, `-32000` `croft-broker-call-denied` without the permission.
- **`projects.open { uri }` → `{ project }`** (Graft's and Tend's worktree switching; srctool/croft#260). Opens the folder `uri` (a `file://` address of a folder on this device) as a project in the calling window's field, or activates it when it already is one, and makes it the active project. A folder that already is a project of the field needs no question. Any other folder is new access, so the user is asked at run time, once per folder: **Allow once**, **Allow for this session** or **Always allow** (permission `projects.open`, listed under Settings › Permissions with the folder). No manifest declaration is needed. A "no", or nobody to ask, is `-32000` `croft-broker-call-denied`; a `uri` that isn't a `file://` address is `-32602` `croft-projects-open-invalid`; a folder that doesn't exist, or isn't one, is `-32002` `croft-projects-open-notFound`. The host then tells the sprouts through the usual `project.opened` and `project.activated` topics.
- **Host topic `sidecar.restarted { sproutId, after }`** (srctool/croft#266, Graft's report: a sidecar stopped for being idle came back without its open repository). Sent to the sprout's views that subscribed (`events.subscribe`), once the new sidecar process is up, whenever a process starts after an earlier one in this run ended. `after` says why the earlier one ended: `idle`, `crash` or `restart`. The first start of a run is not a restart. The sprout reopens what it kept in the sidecar from the state it saved itself. No new method; an event a sprout doesn't subscribe to costs it nothing.
- **Manifest key `icon_art`**: the color art of a sprout's tile, a square full-bleed SVG inside the package, at most 64 KiB. Optional; `icon` is still needed for the one-color and tinted styles. A 0.6 to 0.8 host refuses a manifest with unknown keys, so a sprout with `icon_art` declares `api = "^0.9"`; validation warns otherwise.

### Changed
- **A companion view hears what its sprout's other views hear** (Tend and Graft; srctool/croft#249, #277). `terminal.data`, `terminal.exit`, `settings.changed` and the other notifications of the plugin API, and every topic the companion subscribed to with `events.subscribe` (a sidecar's publishes, other sprouts' events, `project.activated`, `project.closed`, `fs.changed`), were delivered to the sprout's workbench views only, and not at all when the workbench was not mounted. They now also reach the sprout's companion frames, whether or not the workbench is mounted. A companion that was frozen has no frame and hears nothing until it is shown again, as before. No method or schema change, so no version bump on its own.
- **The plugin API is `0.9.0`**, for `croft-protocol`, `srctool-sprout`, `@srctool/sprout` and `@srctool/fake-host`: an addition under 1.0 is a minor. `api = "^0.6"`, `"^0.7"` and `"^0.8"` sprouts still load.
- **A sidecar is not stopped for being idle while any view of its sprout is loaded** (shown or hidden, not frozen); the five idle minutes count from the moment the last view froze. A sprout's `keepAlive` is unchanged. No API change: it only makes the idle stop rarer.
- **`openers.open` takes an address with a query** (Farmhand's Review in Graft; srctool/croft#253). `croft://<device>/<project>/<path>?<query>`: the host finds the file by the path alone, access checks and opener matching never see the query, and `openers.handle` receives the address as written, query included, so one call can hand an opener several files (`?review=a.rs&review=b.rs`). The handed access is still for the file the path names: reading the others needs the opener's own `fs` permission. Every other call that takes an address (`fs.*`, `process.spawn` `cwd`, `projects` selections) refuses one with a query (`-32000`). A change to the wording of the contract, so no version bump on its own.
- **`[scope] state = "window"` is honoured** (Farmhand; ADR-62; srctool/croft#254). The manifest already accepted it, but the host kept such a sprout's saved state per field. It is now one state per window, whatever field or project the window shows: `lifecycle.saveState` is stored under the window, restored for that window, and dropped when the window closes (the first window's stays across restarts). No API method or schema change, so no version bump on its own. A window-scoped sprout's views and sidecar also stay running across a field switch in that window (srctool/croft#255, #256): its views stay mounted under the field they were opened under, and its sidecar calls keep carrying that field. It is not part of any field's dock, so a field that doesn't enable it shows it only while it has the focus.

## [0.8.1], 2026-12-23

No change to the plugin API: a patch release of the host and tooling (srctool/croft#221, headless development).

### Changed
- **The plugin API is `0.8.1`**, for `croft-protocol`, `srctool-sprout`, `@srctool/sprout` and `@srctool/fake-host`. The contract sprouts see is unchanged; `api = "^0.8"` sprouts load as before.

## [0.8.0], 2026-12-21

### Added
- **`process.spawn` takes `cwdPath`: an absolute folder outside the open project** (Farmhand srctool/farmhand#66; srctool/croft#237). Never together with `cwd`. The folder must exist; Croft follows links and asks about the real folder. The user is asked at run time, once per folder: **Allow once**, **Allow for this session** or **Always allow** (permission `process.cwd`, listed under Settings › Permissions with the folder). The sprout still needs `process` to name the program, and the project must be trusted as before. A "no", or nobody to ask, is `-32000` `croft-broker-call-denied`; a relative path or both `cwd` and `cwdPath` is `-32602` `croft-process-spawn-invalid`; a folder that doesn't exist is `-32002` `croft-process-spawn-notFound`.
- **`process.closeStdin { processId }`** closes the program's input, so a program that reads until the end of its input finishes by itself (the old way was `process.kill`, a hard kill on Unix). Safe to repeat; `process.write` afterwards fails with `croft-process-write-closed`. Only the sprout that started the process may call it.

### Changed
- **The plugin API is `0.8.0`**, for `croft-protocol`, `srctool-sprout`, `@srctool/sprout` and `@srctool/fake-host`: two additions under 1.0 are a minor. `api = "^0.7"` and `"^0.6"` sprouts still load, because a host serves the ranges of every minor since 0.6 (see below); new calls need `^0.8`.
- **A host serves the `api` ranges of the minors since 0.6, not only its own** (srctool/croft#235). Under 1.0 a minor bump counts as breaking in plain semver, so a 0.7 host refused `api = "^0.6"` even though 0.7 only added to 0.6. `croft_protocol::handshake::serves` now also matches a range against every 0.x minor from `OLDEST_SERVED_MINOR` (6) up to the host's own, in the installer, the package check and the `initialize` handshake. A range for a minor below that, or above the host's, is still refused. No API version bump: the contract sprouts see is unchanged. A breaking change under 1.0 must raise `OLDEST_SERVED_MINOR` in the same change and say so here.

## [0.7.0], 2026-12-21

### Added
- **`contributes.startActions` entry `{ part, kind = "sidecar" }`** (srctool/croft#217). Croft starts the sprout's sidecar when it starts, while the sprout and the part are on. The sidecar keeps its own `keepAlive`; nothing implies one. `kind` is required and must be `sidecar`.
- **`contributes.statusItems` entry `{ part, kind = "sidecar", id, label, status?, command? }`** (srctool/croft#217). The status bar shows the sidecar's running state, with Start and Stop buttons the host runs on the sidecar (no command needed from the sprout). `status` is a settings key shown as text; `command` must name a declared `contributes.commands` entry (validation says which is unknown).
- Both need a `[sidecar]` table in the manifest (the sidecar is one per sprout); without it validation reports `kind = "sidecar"` needs a `[sidecar]` table. No new permission: the sidecar runs the command the sprout already declares.

### Changed
- **The plugin API is `0.7.0`**, for `croft-protocol`, `srctool-sprout`, `@srctool/sprout` and `@srctool/fake-host`: two additions under 1.0 are a minor. Sprouts declare `api = "^0.7"`; `"^0.6"` no longer matches.

### Documented
- **Event topic names are a convention, not a new rule.** A topic is `<full sprout id>.<name>` (for example `srctool.bloom.thumbs`, never `bloom.thumbs`), made of letters, digits and `.`, `-`, `_`, at most 128 characters. The host already refused anything else: `croft-api-events-topic-invalid` (`-32602`) for a bad topic, and `croft-api-events-publish-namespace` (`-32000`) for publishing outside the sprout's own id. Subscribing to any topic stays allowed. The fake host and the contract suite now enforce the character rule the way the real host does. No version change.

## [0.6.0], 2026-12-21

### Added
- **`process = ["storage"]`** (manifest `permissions.process`, srctool/croft#209). The value `storage` lets the part run a program it keeps in its own storage: `process.spawn`'s `command` may then be a path relative to the storage root, such as `bin/ffmpeg`. Absolute paths, `..` and a link that leaves storage stay refused; bare names resolve through the host as before; there is still no shell and the environment is cleaned. Shown at install as "Run programs it keeps in its own private files"; no run-time prompt.
- **Settings entry `kind = "button"`** (manifest `contributes.settings`, srctool/croft#210), with `id`, `label` and `command` (the id of a declared `contributes.commands` entry; validation says which is missing or unknown) and an optional `status` (a settings key whose value is shown beside the button as text). Pressing it runs the command through `commands.execute`; the text follows `settings.changed`. Other kinds still pass with their own keys.

### Changed
- **The plugin API is `0.6.0`**, for `croft-protocol`, `srctool-sprout`, `@srctool/sprout` and `@srctool/fake-host`: two additions under 1.0 are a minor. Sprouts declare `api = "^0.6"`; `"^0.5"` no longer matches.

## [0.5.0], 2026-12-20

### Added
- **Permission `ui.pictureInPicture`** (manifest `permissions.ui.pictureInPicture = true`, on a part; srctool/croft#203). The part's views may show a video in a picture-in-picture window over other apps: the view frame gets `allow="picture-in-picture"` only for a sprout that declares it, and no other browser feature is ever allowed (full screen still goes through `ui.setFullScreen`). It is shown at install as "Shows a video in a picture-in-picture window over other apps", with no run-time prompt and no host call; the browser still needs a click in the view. Unknown keys under `ui` are an error.

### Changed
- **The plugin API is `0.5.0`**, for `croft-protocol`, `srctool-sprout`, `@srctool/sprout` and `@srctool/fake-host`: a new permission is a contract addition under 1.0, so a minor. Sprouts declare `api = "^0.5"`; `"^0.4"` no longer matches.

## [0.4.1], 2026-12-20

### Changed
- **No contract change; the plugin API is `0.4.1`** for `croft-protocol`, `srctool-sprout`, `@srctool/sprout` and `@srctool/fake-host`, so the release and the API version match. Sprouts keep declaring `api = "^0.4"`.
- **`[workbench] fileTree` is ignored** (srctool/croft#195, ADR-71): Croft draws no file tree of its own. A manifest that still sets the key is accepted; validation and the install log warn `workbench.fileTree: ignored`.
- **A sprout can be uninstalled from the Sprouts page** (srctool/croft#198), after a confirm step. It uses the same `sprouts_uninstall` command as the dock's menu, so nothing a sprout calls changed.

## [0.4.0], 2026-12-20

### Added
- **`fs.imageUrl({ uri, size })` → `{ state, url? }` and the `fs.imageReady` notification `{ uri, size, url }`** (srctool/croft#175): a sprout asks for a project image at `size` `"grid"` (320 px on the long edge) or `"carousel"` (1600 px), and gets `{ state: "ready", url }` (a stream-style URL on the sprout's own origin, for an `<img>`), `{ state: "pending" }` while Croft makes it in the background (then `fs.imageReady` follows with the URL), or `{ state: "failed" }` for a file that isn't a JPEG, PNG or WebP Croft can read. Croft keeps the versions on disk per project and sprout, keyed by path, size and modified time; it starts making the grid versions when a project opens, makes the next and previous images of a carousel ahead, and removes them when the project is closed or the sprout is uninstalled. Needs `fs.read`, as `fs.streamUrl` does; works on Linux too (an `<img>` loads from the custom scheme there). `-32602` for a file that isn't a file or a `size` that isn't one of the two.

### Changed
- **The plugin API is `0.4.0`**, for `croft-protocol`, `srctool-sprout`, `@srctool/sprout` and `@srctool/fake-host`. Sprouts declare `api = "^0.4"`: under 1.0 a minor may break, so `"^0.3"` no longer matches. Nothing a 0.3 sprout used changed its meaning; the only addition is `fs.imageUrl` and `fs.imageReady` above.

## [0.3.2], 2026-12-20

### Changed
- **`fs.streamUrl`'s URL with no `Range` header over 64 MiB** (srctool/croft#187, ADR-70): answers `413` (with `Accept-Ranges: bytes`) instead of the whole file. The host sends a response as one buffer, so the whole-file answer of 0.3.1 held the entire file in memory; ask for a big file with `Range`, as media elements do. A file up to 64 MiB still gets `200` with the whole file, and a request **with** `Range` is unchanged (`206`, at most 8 MiB per response).

## [0.3.1], 2026-12-20

### Changed
- **`fs.streamUrl`'s URL with no `Range` header** (srctool/croft#185, ADR-70): a plain GET (a download, a `fetch`) gets the whole file with `200`, no `Content-Range`, `Accept-Ranges: bytes`. Before, it got a `206` with only the first 8 MiB, which a client that can't send another request took as the whole file. A request **with** a `Range` header is unchanged: `206` with `Content-Range`, at most 8 MiB per response, `416` past the end.

## [0.3.0], 2026-12-19

The L2 additions below, in one minor bump so a sprout changes its `api` range once. **Under 1.0 a minor may break: `api = "^0.2"` no longer matches, declare `"^0.3"`.** The version is `0.3.0` for `croft-protocol`, `srctool-sprout`, `@srctool/sprout` and `@srctool/fake-host`.

### Added
- **`workbench.setSide({ open })` → `{ open }`** (srctool/croft#145): a sprout opens or closes the side area of its own workbench. A closed side area takes no space, and neither does its divider; the views in it keep running. `-32004` when the sprout has no view in `side`. No permission; it changes only the caller's own workbench. The file tree is the sprout's own, drawn in that area (ADR pending).
- **`workbench.side()` → `{ open, width }` and the `workbench.sideChanged` notification `{ open, width }`** (srctool/croft#146): a sprout view learns how wide the side area of its own workbench is, and is told when that changes (a drag, the arrow keys, `workbench.setSide`). `width` is in CSS px and stays what the area has when open while it is closed, so a view can lay itself out for the width it will get back. No permission; `-32004` when the sprout has no view in `side`.

- **`streams.read({ streamId, maxBytes? })` → `{ data, done }`** (ADR-70, srctool/croft#29): a view pulls a stream's bytes, base64, on every OS. The reply waits until there is data (or a short time passes, then `data` is empty and `done` false); `done` is true once the stream is closed and drained. `maxBytes` defaults to 65536 and is capped at 1 MiB.
- **`streams.open` takes `uri` and `offset`**: a stream the host fills from a file (needs `fs.read` covering the URI), read from the offset with `streams.read`. To seek, close it and open another. A sidecar writes only to a stream it opened without a `uri`.

- **`providers.call` is served** (FR-44, srctool/croft#31): the description now says how it works. The caller lists the interface under `[interfaces]` `requires` or `recommends` (else `-32000`), the provider under `provides`; a name without `@version` takes the highest version, the first provider that can be reached answers, and the host sends it the request `providers.call` with the same params on its sidecar. No new method and no new field.

- **Manifest keys `kind` and `extends`** (ADR-35, FR-28, srctool/croft#36): `kind = "extension"` marks an add-on to one sprout and `extends = "<interface>@<version>"` names the interface it extends. An extension without `extends`, or `extends` on a sprout, is an error. No API method changes. The host refuses to install an extension when no installed sprout provides the interface, and an extension of a version no sprout provides installs but doesn't start (the installer names the version it needs).

### Removed
- **`streams.url`** (ADR-65, added in 0.2.0, superseded by ADR-70): no host ever served it. Pull with `streams.read`. `fs.streamUrl` stays, with Range support, where the webview plays it (macOS and Windows); on Linux it answers `-32004` and the SDK's media helper pulls the file instead.

## [0.2.0], 2026-12-10

The Bloom gaps (srctool/croft#96 to #104) and the rulings behind them (ADR-64 to ADR-68), in one minor bump so a sprout changes its `api` range once. **Under 1.0 a minor may break: `api = "^0.1"` no longer matches, declare `"^0.2"`.** Nothing that worked in 0.1.1 changed its meaning, except where noted under Changed. The real host serves all of this in L2; the fake host and the SDKs serve it from now (L1).

### Added
- **`sidecar.call({ method, params? })` → `Json`** (new namespace `sidecar`, ADR-66): a view's request to its own sprout's sidecar, routed by the host from the view's origin, no target and no permission; `-32004` without a sidecar; the sidecar's own errors, `$/cancelRequest` and `$/progress` pass through. Closes the v0 known gap "how a view calls its own sidecar isn't defined".
- **`streams.url(streamId)` → `{ url }`** (ADR-65): a URL on the sprout's own origin (`sprout://<id>/.croft/stream/<token>`) whose body is the stream's bytes as they arrive. The host keeps a bounded buffer per stream and the reply to `streams.write` waits while it is full.
- **`fs.localPath(uri)` → `{ path }`** and the permission **`fs.direct = ["project"]`** (ADR-64): for sidecars only (a view gets `-32000`); the path is on the sidecar's own device, another device's URI gets `-32004`. Shown at install as "its helper reads this project's files directly".
- **`fs.reveal(uri)`** (ADR-67): shows the file in Finder or File Explorer; needs only `fs.read` covering the URI.
- **`ui.setFullScreen({ on })`** and the notification **`ui.fullScreenChanged { on }`**: only the focused, visible view may ask; the host draws the way out; the frame still gets no `allow="fullscreen"` (ADR-18 unchanged).
- **`ui.resourceMenu({ uris, at, items })` → `{ chosen? }`** (ADR-67): the host-drawn menu with the sprout's own items and one standard section (Reveal, Open With, Copy Path) that runs in the host.
- **`clipboard.write({ items })`** and **`clipboard.read({ types })` → `{ items }`** (new namespace `clipboard`): under the existing `clipboard` permission; only `text/plain` at first, other types `-32004`; logged without content; the frame gets no `allow="clipboard-write"`.
- **`openers.open`** takes `target`: `"sprout"` (the default, as before), `"system"` (the OS's default app) or `"ask"` (the Open With picker). **`openers.handle({ uris, openerId, viewId?, layoutId?, reason })` → `{ handled }`** is the host's request to the chosen opener (`reason`: `open`, `systemAction`, `drop`); the hand-off grants the opener access to exactly those URIs for the session (ADR-67).
- **Permission `system.open`** (manifest `permissions.system.open = true`): gates `openers.open` with `target: "system"`; flagged as wide, asks at run time, and executable or script types always ask again.
- **Opener keys** `view` and `access` (`"read"` or `"edit"`), and `id`, in `[[contributes.openers]]` (ADR-67).
- **`workbench.setLayout({ layoutId, params? })`**, **`workbench.current()` → `{ layoutId }`** and the notification **`workbench.layoutChanged { layoutId, params? }`** (new namespace `workbench`), and the manifest table **`[[contributes.workbench.layouts]]`** (`id`, `part`, `title`, `views` as `area:viewId`, optional `compact`) (ADR-68).

### Changed
- **`fs.streamUrl`**'s result `url` is a URL on the sprout's own origin with Range support, not an `http(s)` URL (ADR-65). A sprout that used it with the 0.1 fake host got a `blob:` URL; use the SDK's stream helper.
- **`commands`** are user-facing only: a sprout doesn't declare private sidecar methods as commands, it uses `sidecar.call` (ADR-66). `commands.execute` itself is unchanged.
- The version is `0.2.0` for `croft-protocol`, `srctool-sprout`, `@srctool/sprout` and `@srctool/fake-host`.

### Known gaps in 0.2
- The real host serves none of the additions until L2 (L2-2 sidecar routing, L2-3 broker, L2-4 namespaces, L2-5 openers, L2-12 layouts). The fake host serves them as recorded stand-ins; see its notes.
- Binary data to views is a URL with base64 chunks behind it; a binary frame in the sidecar's stdio transport comes with L2-4 or L7.
- `process`, `terminal`, `http` and `tools` are only modelled by the real host (L2); the fake host answers `-32004`.

## [0.1.1], 2026-12-07

No change to the contract; two places where the SDK and the tools didn't keep it.

### Fixed
- `srctool-sprout`: `Sprout::on_initialized` runs once when the host sends `initialized`, so a sidecar can call the host without being asked (`commands.register`, `events.subscribe`). Before, nothing could register a command from a Rust sidecar.
- `sprout dev` and `@srctool/fake-host`: `[[contributes.commands]]` are registered for the sprout, as the `commands` schema says, and run by the sidecar when there is one, else by the view.

## [0.1.0], 2026-12-06: plugin API v0

The first published contract. Sprout tracks (Farmhand, Graft, Tend, Pollen, Bloom, Bale…) build against it with the SDKs and the fake host until the real host serves it in L2.

### Added
- **Transport**: JSON-RPC 2.0 messages for views and sidecars; `Content-Length` framing for sidecar stdio with a 16 MiB frame limit; views may leave out `"jsonrpc"`, stdio may not (`message`, `framing`, `codec`).
- **Handshake**: the host starts a sidecar and a view the same way, with `initialize`, then `initialized`; `shutdown` and `exit`; `$/cancelRequest` and `$/progress`. An `api` range the host can't serve fails `initialize` with `-32005` (`handshake`).
- **Errors**: `-32700…-32600` JSON-RPC's own; `-32000` permission denied, `-32001` cancelled, `-32002` not found, `-32003` conflict, `-32004` not available, `-32005` API version too old; `-32010…-32099` a sprout's own; `error.data.code` is a stable `module-layer-function-type` string (`error`).
- **Schemas** for every namespace: `commands`, `projects`, `events`, `fs`, `process`, `terminal`, `http`, `secrets`, `ui`, `settings`, `storage`, `lifecycle`, `tools`, `jobs`, `streams`, `openers`, `providers`, `switchers`, `companions`, `integrations`, `mcp`, and the host's event topics, in `schema/api/*.json`, bundled in `schema/api.bundle.json`, with Rust types (`generated`) and TypeScript types (`@srctool/sprout`). API messages ignore fields they don't know, so later additions don't break older peers.
- Methods beyond the Plugin API note's list, so its methods are usable: `events.event`, `fs.unwatch`, `fs.changed`, `fs.rescan`, `switchers.selected`.
- **Manifest v0**: `schema/manifest.json` and `croft_protocol::manifest` (feature `manifest`); parts are a `[[parts]]` array and permissions are declared per part (`manifest`).
- **SDKs**: `srctool-sprout` (Rust) and `@srctool/sprout` (TypeScript: views over `postMessage`, Node and Bun sidecars over stdio from `@srctool/sprout/node`).
- **Tools**: the fake host (`@srctool/fake-host`) and the `sprout` command: `sprout dev --browser`, `sprout validate`.

### Known gaps in v0
- How a view calls its own sidecar isn't defined; use `events` until it is.
- Binary data is text (`utf8` or `base64`); a binary channel for video rates comes with L2-4.
- `process`, `terminal`, `http`, `tools` and `streams` are only modelled by the real host (L2); the fake host answers `-32004`.
