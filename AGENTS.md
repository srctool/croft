# Croft: instructions for coding agents

Croft is an open, modular desktop workspace: a Rust host on Tauri 2 with Camouflage Web UI, where every tool is a **sprout** (sandboxed web views plus an optional sidecar speaking JSON-RPC). This repository holds the host, the plugin API contract, the SDKs, the CLIs and the sample sprouts. Each first-party sprout lives in its own repository.

These instructions apply to every agent (Claude Code, Cursor, Copilot, …) and to people.

## 1. Design docs are the source of truth

The design is written **before** code, in the author's notes, and mirrored into [`docs/design/`](docs/design/00%20-%20Overview.md) by `scripts/sync-design-docs.py`. **Read them there; never edit `docs/design/` by hand.** If it's missing or out of date, say so and stop.

Before any task, read:
1. `00 - Overview.md`: the doc map and settled decisions.
2. `03 - Project/02 - Decisions.md`: the ADRs. **Accepted ADRs are binding.**
3. `03 - Project/01 - Roadmap.md`: what belongs to the current milestone.
4. `05 - Host Development/`: Requirements (FR and NFR IDs), Architecture, Plugin API, UI Specification, Development, **Work Breakdown** (the numbered work items).
5. `04 - Sprout Development/`: lifecycle, conventions, testing, CI and release rules shared with the sprouts.
6. `01 - Foundations/05 - Security and Permissions.md` before touching the broker, processes, files, network or secrets.

Rules:
- **Docs win over code.** If code disagrees with a note, the note is right unless you've found a real problem in it.
- **Gaps:** small ones become a *Ruling* in the ledger (§3); anything that changes a contract, an ADR or the plugin API, stop and ask.
- **Don't build ahead.** Only the current milestone's plan.

## 2. Architecture rules

| Rule | Source |
|---|---|
| Only the host touches the OS; every sprout call goes through the permission broker | ADR-6, Security and Permissions |
| `croft-core` has no Tauri dependency; the shell talks to the core only through typed commands and events | ADR-58, Host Architecture |
| Resource addresses can name a device; views never read OS paths themselves | ADR-58 |
| The plugin API is the contract: changes land in `croft-protocol` (schemas, changelog) before any use | ADR-44 |
| Sprout views: one sandboxed iframe per view on `sprout://<id>/`, strict CSP, no network | ADR-18 |
| Sidecars: JSON-RPC 2.0 over stdio with `Content-Length` framing | ADR-5, Tech Stack |
| Errors carry codes `module-layer-function-type` and the shared JSON-RPC ranges | Sprout Development › Conventions |
| Secrets only in the OS keychain; never in files, logs or test output | Security and Permissions |
| Settings and manifests are TOML; SQLite only for caches | ADR-10 |

## 3. How work is executed

1. **One plan per milestone** in `plans/<milestone>.md` (L0 first), built from the Work Breakdown: numbered tasks, source notes, files, tests, *Done when*. A plan is reviewed before coding.
2. **One task at a time:** read its notes, write tests first where it makes sense, implement, run the checks (§5), update `plans/progress.md`, open the PR (6), clean up after the merge (7), then **stop and report** (what changed, real test output, rulings, the PR link, what's next).
3. **Ledger** `plans/progress.md`: one line per state change, plus `Ruling:` lines (`what — why — cost if wrong`).
4. **Worktrees:** every task runs in its **own git worktree** on its own branch, cut from the **milestone branch** (`milestone/l<n>`, see 8), **inside the repository** under `.worktree/` (ignored by git): `git worktree add -b <type>/<task-id>-<slug> .worktree/<task-id>-<slug> milestone/l<n>`. Never outside the repository. Nothing is edited or committed in the main checkout, and nothing is committed directly to `milestone/*`, `develop` or `main`.
5. **Commits** on the task's branch: Conventional Commits, `git commit -s`, one per task unless asked otherwise.
6. **Pull requests:** when the task is done and the checks pass, push the branch and open a **pull request to the milestone branch**: what changed, real test output, rulings, `Closes #<issue>`. The user reviews and merges.
7. **Clean up after every merge:** as soon as a PR is merged, remove its worktree (`git worktree remove <path>`), delete its local and remote branch, and bring the local copy of the branch it merged into up to date (`git fetch`, then fast-forward; the main checkout stays on `develop`). No merged worktree is left behind.
8. **Branches:** the milestone branch is where the work happens, `develop` is where it's tested, and `main` changes only when a release is published. One line of history per level, nothing stacked.
   - **`milestone/l<n>`**, *where the work happens*: cut from `develop` when the milestone starts. Task branches are cut from it, and their PRs go into it and are **squash-merged**, so it has one commit per task. Don't build a task branch on another unmerged task branch; wait for the merge and cut from the milestone branch. Fixes outside the Work Breakdown (CI, rules) go here like a task.
   - **`develop`**, *where the work is tested*: the default branch, with the full history. When every task of the milestone is done, one PR merges the milestone branch into `develop` with a **merge commit**, so `develop`'s first-parent history is one merge per milestone; then the milestone branch is deleted. CI, dev builds and release dry runs run on `develop`.
   - **`main`**, *changes only when a release is published*: to publish, one PR merges `develop` into `main` with a **merge commit**, and the release tag (e.g. `v0.2.0`) goes on that merge commit. Then `develop` is fast-forwarded to `main`, so `develop` always contains `main` and the two never drift apart. `main`'s first-parent history is one merge per published release (`v0.1.0` is a squash, from before this rule). Finishing a milestone doesn't by itself touch `main`.
   - Only the git-management session merges milestone branches into `develop` and updates `main`, and only on the user's go-ahead.
9. **GitHub project cards are moved by hand** (the board's automations are off). Tasks are issues in the milestone (L0…L9) and on the srctool **Croft** project (#10):
   - task started → its card to **In Progress**;
   - PR opened → the card stays In Progress, the PR says `Closes #<issue>`;
   - PR merged → the card to **Done**, the issue closed, and its box ticked in the milestone's parent issue;
   - every task of a milestone done → the parent issue closed and its card to **Done**; the next milestone's tasks move from **Backlog** to **Todo**.

## 4. Testing rules

- Tests named after the requirement they cover (`FR-41 …`).
- No network in unit tests; no real tokens or keychain entries; temp directories for anything on disk.
- The fake host (`packages/fake-host`) and the real host must pass the same API contract suite (from L2).
- Broker tests are table-driven: one row per permission rule.

## 5. Commands

| Task | Command |
|---|---|
| Rust checks | `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` |
| TypeScript | `pnpm install`, `pnpm lint`, `pnpm -r build` |
| Sync the design docs | `scripts/sync-design-docs.py --src <vault>/projects/croft` (or set `$CROFT_DESIGN_DOCS`) |
| Check they're current | `scripts/sync-design-docs.py --check` |

Before reporting a task done, all checks pass; report real output, failures included.

## 6. Code conventions

- Every source file starts with `SPDX-License-Identifier: Apache-2.0` and `Copyright (C) <year> Croft contributors`.
- Rust: edition 2024, rustfmt defaults, clippy clean, `thiserror` for errors, no `unwrap` outside tests, `tokio` for async.
- TypeScript: strict, Biome; Lit components named `croft-<thing>`; views follow Event → Action → State + Effect.
- Dependencies: Apache-2.0, MIT, BSD, ISC, MPL-2.0 only; say why in the PR.
- Comments explain *why*. No secrets in logs.

## 7. Current state

| | |
|---|---|
| Milestone | **L1 Container** is complete on `milestone/l1`, waiting for the merge into `develop` (plan in `plans/L1.md`) |
| Next | the L2 plan (`plans/L2.md`, not started, needs review before any code) |
