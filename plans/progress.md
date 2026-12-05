# Progress ledger

One line per state change; `Ruling:` lines record decisions taken while building (`what — why — cost if wrong`).

- 2026-12-04 — L0-1: repository scaffolded (Cargo and pnpm workspaces, crate and package stubs, sample sprout manifests, CI, design docs synced). `plans/L0.md` drafted, waiting for review.
- Ruling: `crates/croft-host` (Tauri) is not in the workspace until L1-1 — L0 is the contract only — cost if wrong: none, it's added later.
- Ruling: the design-doc sync script is Graft's, adapted for `projects/croft`, and keeps `[[…]]` inside inline code as written — TOML examples like `[[contributes.menus]]` stay correct — cost if wrong: none.
- 2026-12-06 — Design docs checked against the vault: `02 - Sprouts/06 - Bloom.md` was stale and was synced (Bloom only; nothing in L0 changes).
- 2026-12-06 — L0-1: `plans/L0.md` reviewed (8 notes added) and **approved by the user**. Camouflage is `@srctool/camouflage-core` and `@srctool/camouflage-skin-material` 0.2.0; it enters in L1.
- Ruling (user-approved): frames are limited to 16 MiB by default, configurable per codec — bulk data belongs in `streams` — cost if wrong: a sprout with big messages needs a bigger limit, a non-breaking change.
- Ruling (user-approved): one message type for both transports; views may omit `"jsonrpc"`, stdio requires `"2.0"` — the Plugin API note shows views without it — cost if wrong: the view decoder gets stricter, breaking unlabelled view messages.
- Ruling (user-approved): an `api` range the host can't serve fails `initialize` with `-32005`, `error.data.served` naming the host's version — the note says "refuses" without a code — cost if wrong: a code change in the changelog.
- Ruling: the Plugin API note's error table (with `-32004`, `-32005`) wins over Conventions, which lacks them; the vault's Conventions note needs both rows — cost if wrong: none.
- 2026-12-06 — L0-2 (#2) implemented: `croft-protocol` has `message` (JSON-RPC 2.0 for both transports), `framing` (sans-IO `Content-Length` decoder and encoder), `handshake` (`initialize`/`initialized`/`shutdown`/`exit`, `$/cancelRequest`, `$/progress`, `api` range check), `error` (shared codes and ranges) and `codec` (`tokio` feature). 38 tests (`fr26_…`, `fr40_…`) pass; fmt, clippy, pnpm lint and build are clean. Not committed yet.
- 2026-12-06 — L1 started in parallel in its own worktree at the user's request (session `croft-l1`, branch `l1-container`); it plans first, then builds the tasks that don't wait for L0.
- Ruling: batches (JSON arrays) aren't part of the plugin API; they're answered with `-32600` — LSP doesn't use them and neither SDK sends them — cost if wrong: adding batches later is additive.
- Ruling: a request with `"id": null` is invalid (`-32600`); `null` is only allowed on an error response whose request id couldn't be read — JSON-RPC discourages null ids — cost if wrong: none for our SDKs.
- Ruling: every framing error is fatal for the connection (the host stops the sidecar); a valid frame whose body isn't a message is answered (`-32700`/`-32600`) and the session goes on — the stream can't be resynchronised after bad framing — cost if wrong: none.
- Ruling: header names must be HTTP tokens and the header block is capped at 8 KiB — a body sent without a header is refused at once rather than read as a header — cost if wrong: none.
- Ruling: `initialize`'s `theme` and the result's `capabilities` stay free-form JSON in L0-2 and are typed by L0-3's schemas — cost if wrong: none, L0-3 narrows them.
- Ruling: `biome.json` force-ignores `**/.claude` (`!!`) — the parallel L1 worktree under `.claude/worktrees/` has its own `biome.json`, which Biome refused as a second root — cost if wrong: none, nothing to lint lives there.
