---
tags: [croft, sprout-development, conventions]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 03 - Conventions

Shared rules for code, errors, logging, strings and licensing in srctool's sprouts.

## Code

| Area | Rule |
|---|---|
| **Rust** | `rustfmt` defaults; `clippy -D warnings`; `thiserror` for error types; no `unwrap` outside tests; `tokio` for async; one module per domain concept |
| **TypeScript** | strict mode; Biome defaults; no `any` without a comment; Lit components named `<sprout>-<thing>` (`farmhand-chat`); one component per file |
| **State in views** | Event → Action → State + Effect (Sinew's pattern): components send events, a store reduces them to state, effects call the host or the sidecar |
| **Protocol types** | JSON Schemas in `protocol/schema/` are the source; Rust and TypeScript types are generated from them and checked in CI |
| **Dependencies** | each new dependency names its license and why it's needed in the PR; MPL-, Apache-, MIT- and BSD-licensed only, GPL only in Graft |

## Errors

Every error that reaches the user or a log has a **code** in Sinew's `module-layer-function-type` form, for example `bale-core-extract-pathTraversal`.

| Rule | |
|---|---|
| **Codes are stable** | once released, a code isn't reused for something else |
| **User message** | what happened, why if known, and what to do: "Couldn't extract `x.zip`: an entry tried to write outside the folder. Nothing was written." |
| **RPC errors** | JSON-RPC `error.code` from the shared ranges, `error.data.code` with the sprout's code, `error.data.detail` for logs only |
| **Never** | stack traces, paths outside the project or secrets in messages shown to the user |

Shared JSON-RPC error ranges:

| Range | Meaning |
|---|---|
| `-32700…-32600` | JSON-RPC's own (parse, invalid request, method not found) |
| `-32000` | permission denied by the broker |
| `-32001` | cancelled |
| `-32002` | not found (file, project, entry) |
| `-32003` | conflict (already exists, changed meanwhile) |
| `-32010…-32099` | the sprout's own, documented in its `03 - Protocol` |

## Logging and secrets

- `tracing` in Rust, a small `log` wrapper in views; both go to the host's log for that sprout (Settings › Storage › logs).
- Levels: `error` for failures the user sees, `warn` for recovered problems, `info` for lifecycle, `debug` for protocol traffic (off by default).
- **Never log** passwords, tokens, keys, archive passwords, file contents, prompt text, or full environment variables. Paths inside the project are fine; paths outside it are shortened to `~/…`.
- Secrets live only in the OS keychain through the host's `secrets` API.

## User-facing text

- Follow UX Writing: plain verbs on buttons ("Extract", not "OK"), sentence case, no blame, say what happens next.
- All strings in `views/shared/strings/en.ts`, keyed; no strings built from fragments, so they can be translated (English first, Indonesian next, like Graft).
- Numbers, sizes, dates through `Intl`; sizes in KB/MB/GB with one decimal.

## Accessibility

- Every control is a real `<button>`, `<input>`, `<a>`; icon-only buttons have `aria-label`.
- Everything reachable by keyboard; focus visible; `Esc` closes dialogs and popovers.
- Text contrast at least 4.5:1 in both One Dark and One Light.
- Lists and grids (Bloom's grid, Bale's list, Graft's graph) expose rows to screen readers with their key facts.

## Licensing and branding

| Item | Rule |
|---|---|
| License | MPL-2.0 for srctool sprouts, GPL-3.0-or-later for Graft (ADR-21); header in every source file: `SPDX-License-Identifier: MPL-2.0` |
| DCO | every commit signed off (`git commit -s`) |
| Branding | names, icons and `srctool.` ids are srctool's; forks rename ([Open Source](../03%20-%20Project/03%20-%20Open%20Source.md), ADR-20) |
| Third-party notices | generated at build time into the `.sprout` (`NOTICES.txt`) |
