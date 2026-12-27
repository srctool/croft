# Icon appearance Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Croft shows each sprout's color logo, the user picks the icon shape and style, and Croft's own app icon follows.

**Architecture:** A new optional manifest field `icon_art` (API 0.9) is read by the core beside `icon`. Two Croft-wide settings drive one Lit tile renderer in the shell, and a host module that swaps the app icon among nine built-in PNGs.

**Tech Stack:** Rust (croft-protocol, croft-core, croft-host, Tauri 2.13), Lit, Vitest, Playwright.

**Spec:** `design-icon-appearance.md`, approved 2026-12-25, at `~/Library/Application Support/Claude/side-session-notes/local_34072411-852d-443c-ab13-3a0402b88e7e/`. Not yet in the notes vault, so not in `docs/design/`.

**Milestone:** its own, `milestone/icon-appearance`, cut from `develop`. Each task I1 to I5 has its own worktree and one PR into it (AGENTS.md §3).

## Decided at review (plan approved 2026-12-25)

1. **Floating button** shows the focused sprout's tile, and `spa` when none is focused. There is no separate dock in the code; the picker is the dock.
2. **macOS Dock icon:** `unsafe` is allowed in one module of a new crate `croft-dock-icon`, as for `croft-snapshot` (H4b).
3. **Croft's own icon:** Tinted is a `#61afef` tile with a white glyph; One-color is a `#282c34` tile with a `#d7dae0` glyph.
4. **Contrast:** the glyph stays white on the accent, about 2.4:1 on `#61afef`.

**Before any code:** add the design, and `icon_art` in the Plugin API note's manifest field list, to the notes vault, then sync. `scripts/sync-design-docs.py --check` also reported `02 - Sprouts/02 - Tend.md` and `03 - Project/02 - Decisions.md` out of date.

## Global Constraints

- `icon_art`: a square, full-bleed SVG, important content inside the middle circle, no rounded corners; inside the package; at most 64 KiB (`ICON_LIMIT`).
- `icon` stays required for one-color and tinted.
- API 0.8 → 0.9 with a changelog entry; contract first (ADR-44).
- Settings keys `look.iconShape` (`squircle` default, `circle`, `rounded`) and `look.iconStyle` (`color` default, `tinted`, `mono`), Croft scope. UI labels: Squircle, Circle, Rounded square; Color, Tinted, One-color.
- SVG is drawn only as `<img>` or CSS mask with a data URL; it is never put in the DOM.
- New source files carry the SPDX header; no new dependency outside what `Cargo.lock` already has.
- Every task ends with: `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`, and `pnpm lint && pnpm -r build && pnpm test`; I3 also `pnpm --filter @srctool/croft-shell exec playwright test`.
- Rulings go to `plans/progress.md`. Commit, push and PR only on the user's yes; never merge.

## Review Focus

| Input or condition | Expected | Test |
|---|---|---|
| Art without width/height, or not square | tile stays square, art covers it | I3 |
| `icon_art` ends in `.svg` but doesn't render | the fallback tile, no broken image | I3 |
| `settings.toml` edited to `iconStyle = "neon"` or `= 3` | defaults, no error at start | I2 |
| A second window is open when the setting changes | it updates too | I3 |
| `icon_art` present, `icon` missing, style Tinted or One-color | the initial letter, on the tile or bare | I3 |

---

### I1: Contract, `icon_art` and API 0.9

**Files:**
- Modify: `crates/croft-protocol/schema/manifest.json`, `src/manifest.rs`, `src/lib.rs` (`API_VERSION`), `CHANGELOG.md`; generated types via `tools/codegen`
- Modify: `crates/sprout-cli/src/validate.rs`
- Modify (version 0.9.0): root `Cargo.toml`, `Cargo.lock`, `packages/{sprout,fake-host,ui-driver}/package.json`, `packages/sprout/src/index.ts`, `packages/fake-host/src/host.test.ts`, `packages/ui-driver/src/mcp.ts`, `packages/shell/src/companion/croft-companion.ts`, `packages/shell/src/lifecycle/croft-stage.ts`
- Test: `crates/croft-protocol/tests/manifest.rs` and its fixtures, `crates/sprout-cli/tests/validate.rs`

**Produces:** manifest key `icon_art: string` (min length 1); `API_VERSION = "0.9.0"`. `OLDEST_SERVED_MINOR` stays 6.

- [ ] Write the failing tests:
  - a valid fixture with `icon_art = "icon-art.svg"` and `api = "^0.9"` has no diagnostics;
  - fixture `icon_art` with `api = "^0.8"` gets warning at path `api`, containing `icon_art needs api = "^0.9"` (also for `^0.6`, `^0.7`);
  - `sprout validate` reports ``error: icon_art: `icon-art.svg` doesn't exist``.
- [ ] Run `cargo test -p croft-protocol -p sprout-cli`: fail on the unknown key.
- [ ] Add the schema property (description: the first Global Constraint); the warning in `semantic_checks` (warn when the range matches `0.6`, `0.7` or `0.8`); `require("icon_art", …)` in `check_files`.
- [ ] Bump the versions; turn `[Unreleased]` into `[0.9.0]` with an `icon_art` entry under Added.
- [ ] Regenerate types; run all checks; commit `feat(protocol): icon_art and API 0.9 (I1)`.

### I2: Core and host commands

**Files:**
- Modify: `crates/croft-core/src/dock.rs`, `manage.rs`, `lib.rs`
- Create: `crates/croft-core/src/look.rs`, `crates/croft-host/src/look_cmd.rs`
- Modify: `crates/croft-host/src/dock_cmd.rs`, `manage_cmd.rs`, `lib.rs`, `packages/shell/src/bindings.ts` (`CROFT_UPDATE_BINDINGS=1 cargo test -p croft-host`)
- Test: `crates/croft-core/tests/dock.rs`, `manage.rs`, new `look.rs`

**Produces:**
- `DockItem`, `manage::Row`, `DockItemDto`, `SproutRowDto`: `icon_art: Option<String>` (SVG source)
- `pub enum IconShape { Squircle, Circle, Rounded }`, `pub enum IconStyle { Color, Tinted, Mono }`, serialized lowercase
- `pub struct IconLook { pub shape: IconShape, pub style: IconStyle }`, `Default` = squircle, color
- `pub fn read(&Settings) -> Result<IconLook, SettingsError>`, `pub fn write(&Settings, IconLook) -> Result<(), SettingsError>`
- Commands `icon_look() -> IconLook`, `icon_look_set(look: IconLook)`; event `IconLookChanged(IconLook)` emitted to every window

- [ ] Write failing tests:
  - `fr3_the_art_is_read_with_the_same_checks_as_the_icon`: present; over 64 KiB, `.png`, and `../outside.svg` each give `None`, in both `Dock::items` and `manage::page`;
  - `look.rs`: nothing stored → default; write then read round-trips all 9; stored `"neon"` or integer `3` → that field's default, `Ok`.
- [ ] Run `cargo test -p croft-core`: fail to compile.
- [ ] Generalize `dock::icon` to `svg_of(sprout, manifest, key)`; add `look.rs` and the commands, following `layout_cmd.rs`.
- [ ] Regenerate bindings; run all checks; commit `feat(core): icon_art and the icon look settings (I2)`.

### I3: Shell tiles and Settings › Appearance

**Files:**
- Create: `packages/shell/src/icons/shape.ts`, `icons/tile.ts`, `icons/tile.test.ts`, `packages/shell/src/look.ts`, `packages/shell/src/fake-core/look.ts`
- Modify: `dock.ts`, `sprouts.ts` (`iconArt: string | null`), `dock/croft-sprout-button.ts`, `installer/croft-sprouts-page.ts`, `settings/model.ts`, `settings/croft-settings.ts`, `main.ts`, `fake-core/dock.ts`, `fake-core/sprouts.ts`
- Create: `sprouts/sample-notes/icon-art.svg`, `sprouts/sample-clock/icon-art.svg`; set `icon_art` and `api = "^0.9"` in both `sprout.toml`
- Test: `tile.test.ts`, `e2e/settings.spec.ts`, `e2e/sprout-button.spec.ts`

**Consumes:** `iconArt` on dock items and rows; `commands.iconLook`, `iconLookSet`, `events.iconLookChanged`.

**Produces:**
- `interface IconLook { shape: "squircle" | "circle" | "rounded"; style: "color" | "tinted" | "mono" }`
- `interface Looks { get(): Promise<IconLook>; set(look: IconLook): Promise<void>; watch(h: (look: IconLook) => void): Promise<void> }` (`appLooks`, `createFakeLooks()`)
- `sproutTile(item: { name: string; icon: string | null; iconArt: string | null }, look: IconLook)` returning a Lit template, root `.tile[data-style][data-shape]`; size from `--croft-tile-size` (32px picker, 44px button). It replaces `installer/sprout-glyph.ts` in the picker and Sprouts page; the install review keeps `sproutGlyph`.

Tile rules:

| Style | `iconArt` | No `iconArt` |
|---|---|---|
| color | `<img alt="">` of the art, `object-fit: cover`, masked to the shape; on `error` use the next column | shape filled `var(--camo-color-primary)`, `icon` mask in `#fff` |
| tinted | same as the next column | same |
| mono | `icon` mask in `currentColor`, no tile | same |

With no `icon`, the initial letter replaces the mask.

Shapes are CSS masks from SVG in a `0 0 100 100` box, kept in `shape.ts`:
- squircle `M50 0C10 0 0 10 0 50S10 100 50 100 100 90 100 50 90 0 50 0Z`
- circle `<circle cx="50" cy="50" r="50"/>`
- rounded `<rect width="100" height="100" rx="22.6"/>`

Settings: new page `["appearance", "Appearance"]` in the **Croft** group, heading **Icons**, two radio fieldsets **Shape** and **Style**. It works with no field.

- [ ] Write failing `tile.test.ts`: each cell of the table; the `error` fallback; the letter cases for all three styles; art renders through `src="data:image/svg+xml,…"` and never as child nodes.
- [ ] Write failing e2e: choosing Tinted then Circle changes the picker's `.tile` attributes without reload; with art and Color the picker has an `img`; an art-less fake sprout has the accent tile; in one-light and with a field accent the tinted tile takes that accent; a second page listening on the same fake core's `watch` receives the change (controller-level test if two pages can't share the fake).
- [ ] Run `pnpm test` and the two e2e specs: fail.
- [ ] Implement. The fake core gives one demo sprout art and one none. The badge and pulse markup around the tile stays as it is. The floating button follows decision 1.
- [ ] Draw the sample art: `viewBox="0 0 512 512"`, a full `rect` (`#d19a66` Notes, `#56b6c2` Clock) and a white page or clock face within radius 170 of the center.
- [ ] Run all checks; look at the three styles × three shapes × both themes in the browser shell; commit `feat(shell): icon tiles and Settings › Appearance (I3)`.

### I4: Croft's app icon follows

Start after `feat/new-app-icon` (85cdc0b) is in `develop`.

**Files:**
- Create: `scripts/app-icons.py`, `crates/croft-host/icons/art/{croft-background,croft-foreground,croft-glyph}.svg` (from `croft-logos-all.zip`), `crates/croft-host/icons/appearance/<shape>-<style>.png` (nine, 512px), `crates/croft-host/src/app_icon.rs`, `crates/croft-dock-icon/{Cargo.toml,src/lib.rs,src/macos.rs}`
- Modify: root `Cargo.toml`, `crates/croft-host/Cargo.toml` (`tauri` feature `image-png`), `lib.rs`, `fields_cmd.rs` (`build_window`), `look_cmd.rs`

**Consumes:** `IconLook`, `look::read`, `icon_look_set`.

**Produces:**
- `app_icon::png(look: IconLook) -> &'static [u8]`
- `app_icon::apply(app: &AppHandle, look: IconLook)`
- `croft_dock_icon::set(png: &[u8]) -> Result<(), Error>`: macOS only, main thread only (`MainThreadMarker::new()`, else `Err`)

`app-icons.py` composes each SVG (color: background + foreground in `viewBox="0 0 512 512"`; tinted: `#61afef` + white glyph; mono: `#282c34` + `#d7dae0` glyph; glyph at 60% centered; each clipped by the `shape.ts` paths) and renders it with `pnpm tauri icon <svg> -p 512 -o <tmp>`.

`apply`: macOS calls `croft_dock_icon::set` through `run_on_main_thread`; elsewhere `set_icon` on every webview window. Called on `RunEvent::Ready` (dev builds set their own icon at Ready, so `setup` is too early), from `icon_look_set`, and for each window `build_window` makes. A failure is logged and never stops Croft.

- [ ] Write failing test `the_nine_app_icons_are_distinct_512px_pngs` in `app_icon.rs`: PNG magic, IHDR 512×512, all nine differ.
- [ ] Run `cargo test -p croft-host`: fails.
- [ ] Write the script, generate and check the nine by eye, add the module and crate (its lint table copies `croft-snapshot`'s).
- [ ] Run all checks, then by hand on macOS with `pnpm tauri build --debug --no-bundle`: each setting change updates the Dock icon without restart, and it is kept after restart. Record that Windows and Linux were not tried by hand.
- [ ] Commit `feat(host): the app icon follows the icon look (I4)`.

### I5: Sprout repos

Starts only after a Croft release serving API 0.9 (releases need the user's yes). One task and PR per repo in `maintained/sprout/`: `tend`, `graft-sprout`, `farmhand`, `bloom`, `bale`, each by its own `AGENTS.md`. Their one-color `icon` work in `.worktree/new-icon` is separate; do not touch it.

**Files (each):** create `icon-art.svg`; modify `sprout.toml` (`icon_art = "icon-art.svg"`, `api = "^0.9"`) and whatever lists the packaged files.

- [ ] Compose `<name>-background.svg` then `<name>-foreground.svg` into one SVG with `viewBox="0 0 512 512"` (keep `defs`; ids are already prefixed per layer), at most 64 KiB.
- [ ] `sprout validate` passes with no warning; the packaged file list includes `icon-art.svg`.
- [ ] Load it in Croft as a dev folder and check all three styles; commit `feat: color icon art`.

## Done when

- The sample sprouts show color, tinted and one-color in all three shapes, in both themes (I3).
- A sprout without `icon_art` shows the fallback tile (I3).
- An oversized, non-SVG or outside-package `icon_art` is ignored (I2).
- Changing a setting updates the picker and the macOS Dock icon without a restart (I3, I4).

## Not doing

Changing the installed app bundle's icon file; user-uploaded icons or per-sprout color overrides; macOS's own system tinting; a release.
