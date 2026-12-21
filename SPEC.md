<!-- Template for a task spec. Copy it, fill every section, delete these comments. One spec per issue. -->

# <Title>

| | |
|---|---|
| Issue | srctool/croft#<number> |
| Milestone | <milestone/name> |
| Plugin API | <none, or 0.x.0 → 0.y.0> |

## Goal
<What is true afterwards that is not true now, in one or two sentences. Name the requirement (FR-xx) it serves.>

## Scope
**In:**
- <…>

**Out:**
- <What this task does not do, and where it goes instead.>

## Contract impact
<Does the plugin API, a schema, an ADR or the manifest change? Croft bumps first: the change lands in `croft-protocol` (schemas, CHANGELOG, version) before the host uses it, and the sprouts that use it follow in their own repositories. If nothing changes, write "none".>

## Acceptance
- [ ] <A checkable statement, in the user's terms>
- [ ] <Tests named after the requirement they cover (`FR-41 …`)>

## Checks
- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] `cargo run --locked -p croft-codegen -- --check` and `pnpm --filter @srctool/sprout generate:check`
- [ ] `pnpm exec biome ci .`, `pnpm -r build`, `pnpm test`
- [ ] Not runnable here, left to CI or to Wiki: <Playwright, hardware, macOS or Windows by hand>

## Hand-back
`Ready for PM: #<number>, .worktree/<task-id>-<slug>`
