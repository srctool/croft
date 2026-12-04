# Progress ledger

One line per state change; `Ruling:` lines record decisions taken while building (`what — why — cost if wrong`).

- 2026-12-04 — L0-1: repository scaffolded (Cargo and pnpm workspaces, crate and package stubs, sample sprout manifests, CI, design docs synced). `plans/L0.md` drafted, waiting for review.
- Ruling: `crates/croft-host` (Tauri) is not in the workspace until L1-1 — L0 is the contract only — cost if wrong: none, it's added later.
- Ruling: the design-doc sync script is Graft's, adapted for `projects/croft`, and keeps `[[…]]` inside inline code as written — TOML examples like `[[contributes.menus]]` stay correct — cost if wrong: none.
