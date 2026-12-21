# Farmhand M2-8: background helper (plugin API 0.7.0)

Milestone branch `milestone/farmhand-helper`, cut from `develop` at 9d8238f (v0.6.0). Not a Work Breakdown milestone: it serves Farmhand M2-8 (srctool/farmhand #28, FR-32, FH-12) and is tracked as srctool/croft#217.

Contract first (ADR-44): schema, CHANGELOG, `API_VERSION` = `0.7.0` in croft-protocol and `@srctool/sprout`. Additive only; no new permission.

## Task 0: contract (one PR, first)
- `contributes.startActions` entries: `{ part, kind: "sidecar" }`. Croft starts the part's sidecar at Croft's start when its sprout is on. Keeps the sidecar's own `keepAlive` (no implied keepAlive).
- `contributes.statusItems` entries with `kind = "sidecar"`: `{ part, id, label, status? }`. The status bar shows the sidecar's running state, with Start and Stop buttons the host runs. `status` is a settings key shown as text. A `command` key is allowed on any status item and must name a declared command (as for settings buttons).
- Validation: `kind` must be `sidecar` for these two; `part` must exist; `kind = "sidecar"` on a part without a `[sidecar]` table is an error.
- Tests: table-driven accept and reject rows (one per rule), a fixture per kind.
- Done when: `cargo test -p croft-protocol`, `croft-codegen --check` and `pnpm -r build` pass.

## Task 1: host (after Task 0 merges)
- `croft-core/src/sidecars.rs`: a public `start(key)` for a stopped sidecar (the existing `restart` and `turn_off` stay); `Sprouts` lists start actions for the field's on sprouts.
- Croft start: after the field opens, start each sidecar named by a start action (sprout on, part on). Never runs for a sprout that is off.
- `croft-host`: typed commands `sidecar_start(field, sprout, part)` and `sidecar_stop(...)`, and the status item list (`running`, `text`) for the shell.
- Security: no new process rights; the sidecar runs the command the sprout already declares, with its cleaned environment.
- Tests: start on launch only for on sprouts and on parts; start and stop round-trip; a stopped sidecar stays stopped across a field switch unless a start action applies.

## Task 2: shell (after Task 1 merges)
- Status bar: a row per sidecar status item, with the state and Start/Stop; the text from `status` re-reads on `settings.changed`.
- Fake core: one fake sidecar row so `pnpm shell:dev` shows it.
- Tests: `packages/shell` status bar tests (row shown, Start calls, Stop calls, text updates).

## Order
Task 0, then Task 1 and Task 2 (Task 2 needs Task 1's command names; they can be written together against Task 0's names), then Task 3 (login item, touches the same Settings page as Task 2). Checks: `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`, and `pnpm lint && pnpm -r build && pnpm test`.

## Task 3: start Croft at login (after Tasks 1 and 2 merge)
Decided by Wiki: a Croft setting, off by default, that registers Croft as a login item.
- Setting: Croft's own setting `startAtLogin` (boolean, default `false`), in Croft's settings file (TOML, ADR-10), shown on the Croft Settings page as "Start Croft at login". Not a sprout setting.
- macOS: when on, register the app as a login item (`SMAppService.mainApp`, macOS 13+); when off, unregister. Windows: when on, a `Run` entry under `HKCU` for Croft; when off, remove it. Only the user's own action changes it; nothing is registered at install, on update or on first start.
- Implementation: a maintained plugin already in the Tauri ecosystem (`tauri-plugin-autostart`) if its licence is on the allowed list (Apache-2.0, MIT, BSD, ISC, MPL-2.0); otherwise a small module in `croft-host`. Say which in the PR.
- Croft's own start: the setting says only whether Croft opens at login; the helper starts through Task 1 when Croft starts.
- Tests: table-driven rows (setting on/off × platform); the OS registration sits behind a trait, so tests use a fake and never touch the real login items or the registry; no network.
- Done when: turning the setting on registers, off unregisters, a fresh install registers nothing, and the PR states the platform checks done by hand (macOS and Windows).

## Not in this plan
- A Croft setting for the helper's own keep-awake (FR-32 keep-awake is optional) is Farmhand's, not this plan.

## Rulings
- Ruling: `startActions` and `statusItems` use `kind = "sidecar"` so later kinds can be added without a new key — cost if wrong: a rename before 1.0.
- Ruling: Start and Stop need no command from the sprout; the host runs them on the sidecar — cost if wrong: a sprout cannot run custom work when stopped; add a `command` key then.
