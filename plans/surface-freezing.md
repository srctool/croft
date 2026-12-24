# Surface freezing: workbench and companions frozen separately

Milestone branch `milestone/surface-freezing`, cut from `develop` (v0.8.1, 56bbb27). Tracked as srctool/croft#267. Wiki's request (2026-12-24, answer "a"): freezing should follow the visible surface, so a sprout's hidden workbench or hidden companion can be frozen while the other stays live, to cut memory; one shared sidecar per sprout; the sidecar idle rule included. Planning only until Wiki says go; the work follows the usual autopilot rules.

Goal: with Graft's companion beside Tend, Graft's workbench can freeze while the companion runs, and when Graft's workbench is shown its companion can freeze, within the same memory budget. A sprout's sidecar is never split per view (that would copy repo state); it stays alive while any view of the sprout is live, and Graft's lost repo after five idle minutes goes away.

## What exists (read from the code, nothing run)
- `lifecycle.rs`: an `Instance` is (window, sprout, project); there is no surface. `Entry` holds state (`Active`, `Hidden`, `Frozen`), `mb`, `keep_alive`, `kept`. `live_mb` sums every non-frozen entry; `next_freeze` picks the least recently used hidden entry that isn't `keep_alive` or `kept`, while the sum is over the budget.
- Freezing a workbench saves one state and unloads all of its workbench views together (`Controller.#freeze` in `controller.ts`).
- Companions (`croft-companion.ts`, `companions.rs`) are mounted outside the lifecycle: frames for the companions that were opened are kept, and hiding or collapsing one only sends `lifecycle.hidden`. A companion is never frozen, so the budget never reclaims it.
- A companion's `Mounted` is keyed `sprout/id` (`Companion.key()`); its state has no slot in `StateStore`.
- Sidecars (`sidecars.rs`): one per (field, sprout); stopped after `timing.idle` (5 minutes) with no pending call and no host call, unless the sprout declares `keepAlive`; the restart starts a fresh process.

## Tasks
**S1 Lifecycle policy per surface (#263).** `Instance` gains `surface: Surface` (`Workbench` or `Companion(id)`); the lifecycle API's calls (`focus`, `kept`, `frozen`, `close`, `next_freeze`, `running`) and the host's `InstanceDto` carry it; `live_mb` counts every surface; `keep` and `keepAlive` apply per surface; a surface's `used` clock is its own. Tests in `lifecycle.rs`: a hidden companion freezes while its sprout's workbench is Active, and the reverse; LRU order across surfaces; `kept` on one surface doesn't block the other.

**S2 Companions under the lifecycle (#264).** `croft-companion.ts` reports its shown companion as Active and the others (collapsed, replaced, beside a sprout that has no integration) as Hidden; the controller freezes a hidden companion (`saveState`, frame unloaded, the box kept) and restores it with its saved state when shown. State slot per surface: `StateStore` keeps the sprout's map entry under `<sprout>` for the workbench and `<sprout>#companion/<id>` for a companion (Ruling below). A companion without `saveState` is never frozen (as for a workbench). Tests: controller tests with a fake stage and companion; a Playwright case with two companions.

**S3 Shell controller and Memory page (#265).** `Controller` tracks surfaces; the Memory page lists a row per surface with its own Freeze and Stop; `keyOf` includes the surface; the fake core's lifecycle follows. Playwright: a companion freezes while the workbench is live, and the reverse.

**S4 Sidecar idle rule (#266).** The host tells the sidecar manager which sprouts have a live view (Active or Hidden, any surface) in a field; the manager does not idle-stop a sidecar while one does, and starts the idle clock when the last surface freezes. A sprout's `keepAlive` still wins. Tests in `sidecars.rs`: no idle stop while a view is live, an idle stop after the last view froze, a restart gives the sprout a fresh process. **Needs Wiki (contract):** telling the sprout that its sidecar restarted (so it can reopen its repo from its own saved state) is a plugin API addition (ADR-44); this task doesn't build it until it is decided.

## Order and checks
S1 first (it changes the lifecycle's types), then S2 and S3 together or in that order (S3 needs S2's shell side), S4 independent of S2/S3 and can run beside S1. Each task: its own worktree cut from `milestone/surface-freezing`, one PR into it, squash-merged on green CI. Checks: `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`, and `pnpm lint && pnpm -r build && pnpm test`.

## Rulings (to settle gaps)
- **A companion's saved state lives in the same per-project or per-field state store as its sprout, under the key `<sprout>#companion/<id>`.** Why: the store is already a map from sprout id to JSON, and `#` can't appear in a sprout id. Cost if wrong: a later rename of the key moves a saved companion state once.
- **A sprout's sidecar is not tied to a surface and never split.** Why: one process per sprout per field holds one copy of repo state (Wiki's reason). Cost if wrong: a sprout whose two surfaces need separate processes declares it itself.
- **While the idle rule is unbuilt, a sprout whose sidecar holds state in memory declares `keepAlive = true`** (Graft). The rule makes it the exception.
- **A window-scoped sprout (ADR-62) works the same:** its surfaces are keyed by window like its instance.

## Not part of this milestone
The restart notice (contract), and any change to how companions open beside sprouts (ADR-52 to ADR-54).
