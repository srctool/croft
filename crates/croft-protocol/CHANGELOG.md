# Changelog: the plugin API

Every change to the plugin API lands here, with a version bump, **before** the host or any sprout uses it (ADR-44). Until 1.0 a minor version may break; from 1.0 changes within a major are additive, and deprecations are announced one major ahead. The version is `croft_protocol::API_VERSION` and `@srctool/sprout`'s `API_VERSION`; sprouts declare the range they need as `api = "^0.1"` in `sprout.toml`.

A test (`fr40_every_api_version_has_a_changelog_entry`) fails when `API_VERSION` has no entry below.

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
