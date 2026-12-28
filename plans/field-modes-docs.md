# Field modes: text for the Plugin API note and the wiki (M5, #294)

For Wiki to add to the vault (`docs/design/` is never edited by hand). The wiki drafts are updated
in the drafts folder and go live with the release that ships field modes. Nothing here is code.

## Plugin API note: `fields`

`fields.current` → `{ id, name, mode }`: the field of the calling view or helper; `mode` is
`"project"` or `"general"` (a value a later Croft adds is to be treated as project). No
permission. `fields.changed { mode }` is sent to each sprout turned on in the field when the user
edits its mode.

## Plugin API note: `projects`, per mode

- **Project field** (the default; every field made before this is one): as before. `projects.open`
  needs `uri`; a missing one is `-32602`.
- **General field**: Croft manages no projects. `projects.open { uri? }` opens the folder as a
  **hidden project owned by the calling sprout**, shown nowhere. With no `uri` Croft shows the
  system folder picker and the user's choice is the consent (cancel: `-32001`); with a `uri` Croft
  asks once per folder (Allow once / for this session / Always allow, revocable in Settings ›
  Permissions). `projects.list`, `active` and `roots` answer for the sprout's own folders only;
  `projects.close { projectId }` ends one (`-32004` in a project field). `fs`, openers,
  `process.cwdPath`, events and `croft://` addresses work on a hidden project unchanged. Hidden
  projects end when the sprout is turned off or removed.

## Manifest key

`[field] modes = ["project", "general"]` (default `["project"]`). Croft offers a sprout only in a
field of a kind it lists: the dock hides it. Settings greying ("not offered in this kind of
field") and `sprout dev --field-mode` are not built yet (ruling in `plans/progress.md`).

## Also in this release (API)

- `fs.copyTo { uri, to }`: a file of the calling project into another project the field has open;
  needs `fs.read`; the user confirms the destination every time (`fs.copy`, once only).
- `providers.extensions { interface }`: the provider of an interface lists the enabled extensions
  of it (`id`, `version`, `manifest`, and `dir` for its sidecar only). A manifest has no tables of
  an extension's own, so extension data lives in files in `dir`.

## Shell behaviour (for the Using Croft page)

New Field and Edit field ask **Project field** or **General field**, with a line saying what each
means. A general field has no project tabs, no project menu and no folder drop on the title bar;
its empty state reads "Open a folder in a sprout.". Projects already open stay as they are when the
kind changes.

## Open points (picks taken, per `plans/field-modes.md`)

1–5 as picked there: sprouts declare modes, the mode can change later, no-`uri` picker in a general
field, the name `fields.current`, no third mode now.
