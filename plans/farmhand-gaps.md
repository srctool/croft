# Farmhand gaps: window-scoped sprouts and openers with a query

Milestone branch `milestone/farmhand-gaps`, cut from `develop` (v0.8.1, 56bbb27). Tracked as srctool/croft#257. Source: Farmhand's note `croft-gaps-from-farmhand-2026-12-24.md`; Wiki ordered it ("sprout needs come first"). Standby rule: sprout needs go through plan, dev, merge.

Goal: Farmhand's two blockers are gone. **#22 Review in Graft** needs `openers.open` to take an address with a query; **#25 (FR-25, AC-8)** needs `scope.state = "window"` (ADR-62) to be real.

## What exists (read from the code, nothing run)
- `lifecycle.rs:159-163` maps `"field" | "window"` to `StateScope::Field`; `StateScope` is `{ Project, Field }` (`projects.rs:568`), stored under `state/<field>/`.
- A field switch (`window_switch_field`) stops nothing in the core. But a sidecar call after the switch fails: `spec_for_target` (`sidecars.rs:340`) needs the sprout enabled in the field the window now shows (`croft-sidecars-spec-off`). The shell drops every instance of the old field (`Controller.#show`, `controller.ts:75`) and builds its dock from the new field only.
- Window ids are `main` or `window-N`, in memory; only `main`'s field is remembered across restarts.
- `Address::from_str` (`address.rs`) has no query: `?review=a/b` stays in the last path segment and `/` or `..` inside it is split or refused. `openers.open` canonicalizes the root plus that path (`api/openers.rs:115`); `hand_off` keys its grant on the full address string; the opener gets the URIs as strings.

## Tasks
**G1 `openers.open` with a query (#253).** `Address` gets `query: Option<String>` (split at the first `?` before the path checks, NUL refused, shown again by `Display`) and `without_query()`. `openers.open` finds the file by the path; the handed grant is keyed on the path without the query, and `openers.handle` gets the address with the query unchanged. `fs`, `process.spawn cwd` and project selections refuse an address with a query (the denied error each already uses). Contract first (ADR-44): the `Uri` description and the changelog entry under `[Unreleased]`, then the fake host's `parseUri` learns the same rule. Tests: `address.rs` round trips (`?review=a/../b` isn't a climb), a handle test with a query and the grant, one row per refusing caller.

**G2a Window state store (#254).** `StateScope::Window`; `data/state/_windows/<window>.json` (sprout to json), written through `Paths`; `lifecycle.rs` maps `window` to it; `lifecycle_cmd` takes the window label for it; `forget_sprout` clears it; a non-main window's file goes when the window closes (`window_closed`). Tests in `projects.rs` and `lifecycle.rs`.

**G2b Window sidecars (#255).** Sidecars of a window-scoped sprout are keyed by the window, not by the field; `spec_for_target` takes parts and permissions from the field the sidecar was started in and does not need the sprout on in the field the window shows now. Stopped when the window closes and when the sprout is turned off or uninstalled. Test (Rust): start, switch the window to a field where the sprout is off, the call still answers, the task still runs, closing the window stops it.

**G2c Window views in the shell (#256).** `OpeningDto` and the shell's `Opening`/`Instance` carry the scope; `Controller.#show` keeps window-scoped instances, `main.ts` merges the window's sprouts into the dock shapes on a switch; the fake core's lifecycle learns the scope. Tests: `controller.test.ts`, the fake-core test, and a Playwright shell e2e case.

## Order and checks
G2a, then G2b and G2c (they touch different files); G1 is independent and goes first because it is small. Each task: its own worktree cut from `milestone/farmhand-gaps`, one PR into it, squash-merged on green CI. Checks: `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`, and `pnpm lint && pnpm -r build && pnpm test`.

## Rulings (to settle gaps the notes leave open)
- **Window state lives under `data/state/_windows/<window>.json`, keyed by the window id; only `main` is stable across restarts, a non-main window's file goes with its window.** Why: window ids other than `main` are reused arbitrarily (`window-N`), so keeping them would hand one window another's chats. Cost if wrong: Wiki wants non-main windows to persist, which needs stable window ids first.
- **No new plugin API method; the `window` manifest value is already in the schema.** The changelog gets a note under `[Unreleased]` that the value is now honoured; the version bump rides the next release.
- **`openers.open` with a query is a clarification of the contract, not a new method:** the `Uri` description says a query is allowed, handed to the opener unchanged and ignored by access checks and matching. The review paths inside the query are only data: reading them still needs the receiving sprout's own `fs` permission (the handed grant covers the one path in the address). Cost if wrong: Graft needs a grant per path.
- The ADR-62 amendment (where window state lives, what a window close does) belongs in the design notes, which Wiki owns (`docs/design/` is generated); it is listed as an open question in the PR, not edited here.
