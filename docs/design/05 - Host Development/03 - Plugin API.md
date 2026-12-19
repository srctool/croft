---
tags: [croft, host-development, api]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 03 - Plugin API

The reference for **plugin API v0**: what views and sidecars can call, the events they get, and the rules. It's published first (in `croft-protocol` and both SDKs) so the host and every sprout build against the same contract (ADR-44). Concepts: [Plugin Model](../01%20-%20Foundations/03%20-%20Plugin%20Model.md), [Projects and Events](../01%20-%20Foundations/04%20-%20Projects%20and%20Events.md).

## Transport

| From | Transport | Notes |
|---|---|---|
| A view | `postMessage` to the shell bridge, through `@srctool/sprout` | request `{ id, method, params }`, response `{ id, result \| error }`, notifications without `id` |
| A sidecar | JSON-RPC 2.0 over stdio, `Content-Length` framing (like LSP), through `srctool-sprout` | the host is the client for sidecar methods and the server for API methods |

Same method names and schemas on both. Every request can be cancelled with `$/cancelRequest { id }`; long ones report `$/progress { token, value }`.

## Handshake

| Step | |
|---|---|
| `initialize` (host → sidecar, or the view's first call) | `{ apiVersion, sprout: { id, version }, field: { id }, device: { id }, locale, theme }` → `{ capabilities }` |
| `initialized` | notification; the sprout may now call the API |
| `shutdown` / `exit` | host → sidecar before stopping it |

The host refuses a sprout whose `api` range it can't serve.

## Namespaces (v0)

| Namespace | Methods | Notes |
|---|---|---|
| `commands` | `register(id, title)`, `execute(id, args)` | commands declared in the manifest are registered for you; commands are user-facing, not a private channel to the sidecar (ADR-66) |
| `sidecar` | `call({ method, params? })` → result | a view's request to its own sprout's sidecar, routed by the host from the view's origin; no target, no extra permission; `-32004` without a sidecar; push back with `events` (ADR-66) |
| `projects` | `list()`, `active()`, `roots(projectId)`, `selection()`, `setSelection()`, `addKind()` | read-mostly; host owns projects |
| `events` | `subscribe(topic)`, `unsubscribe()`, `publish(topic, payload)` | topics namespaced by sprout id, schemas in manifest |
| `fs` | `read`, `write`, `list`, `stat`, `delete` (to trash), `rename`, `watch`, `streamUrl(uri)`, `localPath(uri)`, `reveal(uri)` | URIs, scoped by permissions; `reveal` shows the file in Finder or File Explorer, needs only `fs.read` (ADR-67); `streamUrl` returns a URL on the sprout's own origin with ranges, which media elements can't load on Linux, where the SDK pulls the file instead (ADR-70); `localPath` is for sidecars only, needs `fs.direct` and returns a path on the sidecar's own device (ADR-64) |
| `process` | `spawn({ command, args, cwd, env })`, `write`, `kill`, events `output`, `exit` | named executables only; cleaned environment |
| `terminal` | `open({ cwd, shell?, name? })`, `write`, `resize`, `close`, events `data`, `exit` | PTY; needs `terminal` |
| `http` | `request({ method, url, headers, body, timeoutMs, … })`, `cancel` | per-host approval (`user-approved`) or named hosts |
| `secrets` | `get(name)`, `set(name, value)`, `delete(name)` | per sprout and field |
| `ui` | `notify`, `quickPick`, `input`, `confirm`, `progress`, `badge`, `statusItem`, `setFullScreen({ on })`, event `fullScreenChanged`, `resourceMenu({ uris, at, items })` → `{ chosen? }` | rendered by the shell in Croft's look; full screen only for the focused, visible view, and the host keeps the way out; the resource menu adds the host's standard section (Reveal, Open With ▸, Copy Path), which runs in the host (ADR-67) |
| `clipboard` | `write({ items: [{ type, data }] })`, `read({ types })` → `{ items }` | needs `clipboard` write or read; `text/plain` first, other types `-32004`; runs in the shell, on the device the user is at; logged without content |
| `settings` | `get(key)`, `onChange` | the sprout's own schema |
| `storage` | `path()`, `cachePath()`, `usage()` | private folders |
| `lifecycle` | events `hidden`, `shown`, `saveState` (request), `restoreState` | freeze and restore |
| `tools` | `ensure(toolId, version)` → `{ path }` | on-demand tools in the tool cache |
| `jobs` | `start(title)` → token, `update`, `finish`, event `cancel` | shown in the status bar |
| `streams` | `open(kind)` → `streamId`, `write`, `close`, `read { streamId, maxBytes }` → `{ data, done }` | binary data from sidecar to view; the view pulls it, `data` in base64; the reply waits until there is data; the host's buffer per stream is bounded and `write` waits when it's full (ADR-70) |
| `openers` | `open(uri, { target?, preferSprout? })` → `{ opened, sproutId? }`; host to sprout: `handle({ uris, openerId, viewId?, layoutId?, reason })` → `{ handled }` | `target` is `sprout` (default), `system` (the default app, needs `system.open`) or `ask` (the host's Open With picker); `handle` is held until the opener's `initialized` and grants it the handed URIs for the session (ADR-67) |
| `workbench` | `setLayout({ layoutId, params? })`, `current()` → `{ layoutId }`, `setSide({ open })` → `{ open }`, event `layoutChanged` | the sprout's own layouts only; the host makes them a switcher (ADR-68); `setSide` opens or closes the side area of the sprout's own workbench, `-32004` without a view in it, no permission (ADR-71) |
| `providers` | `call(interface, method, params)`, `available(interface)` | calls another sprout through an interface |
| `menus`, `switchers` | `setItems(switcherId, items)`, `setCurrent(switcherId, itemId)` | items for switchers (ADR-50) |
| `companions` | `show(viewId)`, `hide(viewId)` | companion area (ADR-52) |
| `integrations` | `available(interface)`, event `changed` | ADR-53 |
| `mcp` | tool calls arrive as `mcp.call(tool, input)` requests to the sprout | tools declared in the manifest |

Full schemas: `croft-protocol/schema/api/*.json`, generated into Rust and TypeScript types.

## Host events

| Topic | Payload |
|---|---|
| `project.opened`, `project.closed`, `project.activated` | project |
| `sprout.focused`, `sprout.hidden` | sprout id |
| `field.switched` | field id |
| `selection.changed` | selection |
| `fs.changed` | `{ root, paths, kind }`; `fs.rescan` after overflow or wake |
| `theme.changed` | tokens |
| `keymap.changed` | bindings for the sprout's commands |

## Manifest keys (summary)

`id`, `name`, `version`, `api`, `license`, `icon`, `[updates]`, `[[parts]]` (id, required, default, os, memory), `[interfaces]` (provides, requires, recommends), `[scope] state`, `[sidecar]` (command per target, keepAlive), `[permissions]`, `[[contributes.*]]`: workbench (with `layouts`, ADR-68), views, viewTypes, commands, menus, keybindings, switchers, companions, openers (with `view` and `access`, ADR-67), statusItems, fileTree, startActions, settings, contextActions, providers, mcpTools, systemActions, integrations. Validated by `sprout validate`.

## Errors

| Code | Meaning |
|---|---|
| `-32700…-32600` | JSON-RPC's own |
| `-32000` | permission denied |
| `-32001` | cancelled |
| `-32002` | not found |
| `-32003` | conflict |
| `-32004` | not available (interface without a provider, part off) |
| `-32005` | API version too old for this method |
| `-32010…-32099` | the sprout's own |

## Versioning

SemVer. v0 may break between minor versions until 1.0 (L9), always with a changelog entry in `croft-protocol` before any track uses it. From 1.0, additive within a major; deprecations announced one major ahead.
