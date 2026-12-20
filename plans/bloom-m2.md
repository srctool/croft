# Bloom M2 Croft changes (plugin API 0.6.0)

Milestone branch `milestone/bloom-m2`, cut from `develop` at 63bfc52. Not a Work Breakdown milestone: two plugin API additions asked for by Bloom M2 (srctool/croft#209 and #210). Task PRs squash-merge into this branch. Merging this branch into `develop` and any release wait for the user's go-ahead.

Contract changes land in `croft-protocol` first (ADR-44): schema, CHANGELOG, `API_VERSION` = `0.6.0` in `croft-protocol` and `@srctool/sprout`.

## Task 0: contract (one PR, first)
- Files: `crates/croft-protocol/schema/manifest.json`, `api.bundle.json` if `process` params change, `examples.json`, `CHANGELOG.md` (`## [0.6.0]`), `API_VERSION` in both places, generated SDK types.
- Manifest `permissions.process` gains the value `"storage"` (shown at install, no run-time prompt).
- Settings entry `kind = "button"` with `id`, `label`, `command` (must name a declared `[[contributes.commands]]`), optional `status` (a settings key whose value is shown as text).
- Tests: schema accepts and rejects each rule (table-driven).
- Done when: `cargo test -p croft-protocol` and `pnpm -r build` pass; generated types match.

## Task 1: spawn an executable in storage (#209)
- `process.spawn` `command` may be a relative path under the sprout's storage root (`bin/ffmpeg`), only when the sprout has `process = ["storage"]`.
- Refused: absolute paths, `..`, symlinks whose target is outside storage. Bare names still go through PATH as today. Still no shell; cleaned environment.
- Errors use the codes `module-layer-function-type` and the shared JSON-RPC ranges; one table row per rule in the broker tests.
- Files: `crates/croft-core` broker and process code, `packages/fake-host` (`permissions.ts`, `host.ts`), `packages/sprout` tests.
- No network, no real processes beyond a temp-dir script in tests.

## Task 2: buttons in the Settings page (#210)
- Settings page renders `button` entries; clicking runs `commands.execute` for the named command; `status` text updates through `settings.onChange`.
- No new permission.
- Files: `packages/shell/src/settings/croft-settings.ts`, `packages/shell/src/fake-core/commands.ts`, `packages/fake-host` (settings), `sprout dev` settings view. Tests in `packages/shell/src/settings/settings.test.ts`.

## Order
Task 0 merges first. Tasks 1 and 2 then run in parallel (they touch different files after Task 0). Checks: `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`, and `pnpm lint && pnpm -r build`.

## Rulings
- Ruling: the executable permission is the value `"storage"` on the existing `process` array, not a new key — keeps the install prompt one list — cost if wrong: a rename before 1.0.
- Ruling: a storage-relative path is checked after canonicalisation, so a symlink out of storage is refused — cost if wrong: a sprout that links a tool from outside storage must copy it in.
- Ruling: buttons reuse declared commands, so no new RPC — cost if wrong: a button cannot pass arguments; add `args` later.
