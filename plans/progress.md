# Progress ledger

One line per state change; `Ruling:` lines record decisions taken while building (`what — why — cost if wrong`).

- 2026-12-04 — L0-1: repository scaffolded (Cargo and pnpm workspaces, crate and package stubs, sample sprout manifests, CI, design docs synced). `plans/L0.md` drafted, waiting for review.
- Ruling: `crates/croft-host` (Tauri) is not in the workspace until L1-1 — L0 is the contract only — cost if wrong: none, it's added later.
- Ruling: the design-doc sync script is Graft's, adapted for `projects/croft`, and keeps `[[…]]` inside inline code as written — TOML examples like `[[contributes.menus]]` stay correct — cost if wrong: none.
- 2026-12-06 — L1: `plans/L1.md` approved by the user with the proposals for R-1 (ad-hoc macOS signing, others unsigned), R-3 (no sidecars or crash panel in L1; Clock is views-only), R-4 (`.croft-field` parsed in L1, review screen with drop slots, HTTPS fetch and export in L8-2). R-2 (`sprout://` origin on Windows) is decided after the L1-2 spike. L1-1 started.
- Ruling: R-5…R-15 in `plans/L1.md` › Review notes stand as written — the user approved the plan as a whole — cost if wrong: see each item.
- 2026-12-06 — L1-1: `crates/croft-host` (Tauri 2.13, `tauri-specta` 2.0.0-rc.29) and the Vite + Lit shell added; typed commands `app_info` and `shell_ready`; generated `packages/shell/src/bindings.ts` with a staleness test; `app-smoke` job on three OSes and `dev-build` workflow added. Verified on macOS only: debug build starts, a Camouflage `camo-button` renders in WKWebView and the shell reaches the core (`croft --smoke` exits 0 in ~1.1 s). Windows and Linux are untested until CI runs on a push. Not committed.
- Ruling: croft-host pins its Tauri-related crates in its own `Cargo.toml` instead of root `[workspace.dependencies]` — avoids conflicts with L0's dependency block; move them at merge — cost if wrong: none.
- Ruling: `croft --smoke` (or `CROFT_SMOKE=1`) exits 0 once the shell reports a rendered Camouflage component, 1 after 60 s — the three-OS startup check needs a deterministic exit — cost if wrong: none.
- Ruling: `tauri.conf.json` keeps the default decorated window on Windows and Linux for now (macOS uses the overlay title bar); the custom title bar is L1-8 — cost if wrong: none.
- Open from L1-1: R-13 (Camouflage Compact component-size overrides) not yet checked; it is checked when the Compact theme file is written in L1-8.
- 2026-12-06 — L1-1: the `dco` job failed on PR #63 because it checked the PR's synthetic merge commit (no sign-off); it now checks `origin/<base>..<PR head sha>`. All `check` and `app-smoke` jobs passed on macOS, Windows and Linux.
