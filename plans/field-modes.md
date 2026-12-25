# Field modes: a project field and a general field

Milestone branch `milestone/field-modes`, cut from `develop` (3e354a9). Plan only: Wiki asked for the plan to come back before any code (2026-12-25), so this PR changes no source.

Wiki's idea, in his words: a field could be configured for how it behaves. *Software Engineer* is a **project** field. *File Explorer* is a **general** field, general purpose for cases like a cleaner or Bale. For Bloom it adapts to the field: in a general field, not project based, Bloom opens the folder itself and Croft doesn't manage the project; in Software Engineer, Croft manages the project.

## What it means

| | **Project field** (today) | **General field** (new) |
|---|---|---|
| Projects | Croft manages them: title bar tabs, file tree, "open project", `projects.*` | none; Croft shows no project UI |
| A sprout gets a folder | from the active project | by opening a folder itself, asking Croft once per folder |
| Sprouts that need a project (Tend, Graft) | work | not offered in the field (they say so in their manifest) |
| Sprouts that don't need one (Bloom, Bale, a cleaner) | work, on the active project | work, on the folders they open |

A sprout can ask which kind of field it is in, so Bloom can follow the field. A general field still asks once per folder, the way `projects.open` does (srctool/croft#260).

## The idea that keeps it small

A folder a sprout opens in a general field is a **hidden project owned by that sprout**. Everything that already works on a project (`fs`, `openers`, `process.cwdPath`, events, state, the `croft://<device>/<project>/<path>` address) works on it unchanged, so no second addressing scheme and no second set of permission scopes is built. What differs is who sees it: only the sprout that opened it, never the title bar or the file tree, and it is gone when the sprout closes it or the field goes.

## Tasks

Every task is a plugin API or host change (ADR-44): schema, generated code, SDK types, the fake host and the changelog's `[Unreleased]` entry land with the code, and the contract suite runs the new cases on the fake host, the app's core and the headless host (AGENTS §4). Order: M1, then M2, then M3, then M4, then M5. They touch the same generated files, so one at a time.

**M1 A field has a mode.** `mode = "project" | "general"` in the field's own settings (`field.toml`), default `"project"`, so every existing field is unchanged. Created in New Field, changed in the field's settings (with a warning if the field has open projects), carried by `.croft-field` export and import. A field made before this has no key and reads as project. Tests: reading an old field, writing and reading each mode, `.croft-field` round trip, an unknown value refused. No plugin API change yet.

**M2 A sprout asks which kind of field it is in, and says which kinds it supports.**
- New method `fields.current` → `{ id, name, mode }` for the field of the calling view or helper, and a notification `fields.changed { mode }` for a field whose mode was edited. Needs no permission (it says nothing about the machine).
- New manifest key `[field] modes = ["project", "general"]`, default `["project"]`, so every sprout that exists today stays project-only until its author opts in. Croft doesn't offer a sprout in a field of a mode it doesn't list (the Settings page greys it with the reason; the dock hides it).
- Manifest schema, `examples.json`, codegen, SDK, fake host (`sprout dev --field-mode general`), contract case, `sprout validate` knows the key.

**M3 A general field opens folders through hidden projects.** In a general field `projects.open { uri? }` opens the folder as a project **owned by the calling sprout and hidden from the UI**: `projects.list`, `projects.active` and `projects.roots` answer for that sprout's own folders only. Without `uri` Croft shows the system folder picker (the user choosing the folder is the consent); with a `uri` Croft asks once per folder, with the same three answers as #260 (*Allow once*, *Allow for this session*, *Always allow*), listed in Settings › Permissions where it can be revoked. A project field behaves as today. A new method `projects.close { project }` ends a hidden project. In a general field `process.cwdPath`, `fs.*` and the opener calls work on such a project exactly as on a visible one. Tests: core tests per mode, the grant remembered per sprout and field, a second sprout can't see the first's folder, closing drops it, fake host and headless host pass the same cases.

**M4 The shell for a general field.** No project tabs, no `▾` project menu, no file tree, no "open project" in onboarding or the welcome tab, no start actions that need a project; the dock shows only sprouts that list `general`. The empty state says "Open a folder in a sprout". New Field and the field's settings get the mode choice with a one-line explanation of each. Vitest and Playwright cases for both modes. Not seen in a real window until Wiki checks a release build.

**M5 Docs and the wiki.** The Plugin API note's text for `fields.current`, `projects.open` per mode and the manifest key, written for Wiki to add to the vault (`docs/design/` is not edited by hand), and the wiki drafts (*What Croft provides*, *Making a sprout work with Croft*) updated. No code.

## Open points for Wiki (each has a pick)
1. **Should a sprout declare the modes it supports?** Pick: yes, `[field] modes`, default project only. Without it Croft can't hide Tend in a general field, and a general field would offer sprouts that break there.
2. **Can a field's mode change after it is made?** Pick: yes, from the field's settings, with a warning. Open projects stay as they are; hidden projects of a sprout that doesn't list the new mode are closed.
3. **`projects.open` with no `uri` shows the system folder picker in a general field.** Pick: yes; it keeps a sprout from needing to know a path first. In a project field a missing `uri` stays an error (`-32602`).
4. **Is `fields.current` the right name?** Pick: yes. A `field.*` or `host.*` namespace is the alternative.
5. **A third mode later (a *remote* field, ADR-17)?** Pick: not now; `mode` is a string enum so another value can be added without breaking a sprout that treats unknown as project.

## Rulings (to settle on approval)
- **A hidden project, not a new kind of folder handle**, so the address, permission and state code is reused. Cost if wrong: a general field's folders share project state tables with projects (kept apart by an owner key); if it grows awkward a separate handle can replace it behind the same API.
- **`general` is opt-in per sprout, `project` is the default.** Cost if wrong: sprouts that would work in a general field stay hidden there until their authors add the line.
- **The consent is Croft's own prompt, once per folder and per sprout, not once per field.** Cost if wrong: a second sprout opening the same folder asks again.

## Not in this milestone
- Changing Bloom, Bale or a cleaner: each follows in its own repository after the API is released (Croft first, sprouts follow).
- Using the same folder in two sprouts at once in a general field (sharing a hidden project between sprouts).
- A project suggesting its field.

## Checks
Per task: `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`, `cargo run --locked -p croft-codegen -- --check`, `pnpm --filter @srctool/sprout generate:check`, `pnpm exec biome ci .`, `pnpm -r build`, `pnpm test`. Each task: its own worktree cut from `milestone/field-modes`, one PR into it, squash-merged on green CI. When M1 to M5 are done, one PR merges the milestone branch into `develop` with a merge commit, on Wiki's yes.
