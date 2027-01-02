# What to check by hand on the release build

Nothing below was run in a real window or on a real Windows or Linux install: CI proves the code
and the tests, not the app on a screen. Check these on the release build and tell me what fails.

## New in 0.12.0 (added as each task lands; none was run in a real window)
- **One kind of field (V2):** open a field you made before (a general one, such as Burrow's):
  it opens as before, every installed sprout is in its dock, and a sprout that needs no project
  (Burrow, once it declares `needsProject = false`) still keeps its own folders. A field made
  with the old project/general choice keeps working; the choice is gone from New field and Edit
  field. The title bar shows project tabs unless the sprout in front needs none.
- **A field always shows a sprout (V3 and V5):** open a field and it shows the sprout that was
  on last time; a new field shows the first sprout in its dock; the "No project open" page with
  buttons is gone. With no project open, a sprout that needs one is skipped for the first sprout
  that needs none (Burrow), and when every sprout needs one a "Open a folder to use X" page asks
  for a folder (Open Folder… and recent folders) and the sprout opens once you pick one.
- **Bottom bar follows the sprout (V4):** with Graft in front the bar shows Graft's branch item;
  switch to another sprout and the branch item goes (nothing stays from a sprout you left). A
  sprout's helper that kept failing still shows its warning on every sprout. Jobs always show.
- **The top bar follows the sprout (V6):** needs a sprout that sends tabs (Burrow, after it moves
  to the new SDK; not yet any shipped sprout). With it in front, the top bar shows its tabs
  instead of the project tabs, with the unsaved mark, a close button and a + button; choosing,
  closing and + reach the sprout, and the strip changes only when the sprout sends new tabs;
  Left and Right move between tabs. Switch to Graft and the project tabs come back.
- **First-setup wizard window (V7), real window only:** with an empty Croft folder (set
  `CROFT_HOME` to a new folder), start the app: only a "Welcome to Croft" window opens, no main
  window behind it; it can be resized (and its text made large) without cutting off a button;
  closing it quits Croft. Finish the setup (a field and a sprout): the wizard closes, the main
  window appears on the new field, and with a sprout that needs a project it asks for a folder.
  Starting again opens the main window straight away, with no wizard.
- **Settings is its own window (V8), real window only:** `mod+,` (or Settings in a menu) opens a
  separate Settings window, centred the first time; pressing it again brings the same window
  forward, never a second; it shows the field of the window that opened it; Esc closes it. Resize
  and move it, close it, open it again: it comes back the same size and place (never smaller than
  720×520). Change the look or density: the main window follows when you return to it. On the
  Memory page, freeze and stop work on the main window's sprouts.
- **Settings search (V8 part 2):** in the Settings window type "keyboard": only Keymap stays in
  the list; Enter opens it; a word with no page shows "No page matches."; clearing the box brings
  every page back.
- **Sprout switcher bar and glass (V9), real window only:** Settings › General › Sprout switcher
  › Bar: the round button goes and a bar of the sprout icons floats at the bottom of the sprout,
  centred on the sprout's area (not under the companion panel), the active sprout marked.
  Idle, it slides away (fades with Reduce Motion) and the sprout's bottom edge is fully usable;
  the pointer at the bottom edge brings it back even over a sprout's view; Cmd+Shift+D (Ctrl on
  Windows and Linux) brings it up with the keyboard on the active sprout, arrow keys move, Enter
  focuses; it never covers the bottom bar and is gone while a sprout is full screen. **Look at
  the glass:** the bar blurs the sprout behind it (if it is plain, say so in the release notes);
  the round button (back on Button) is glass too; menus, top bar, bottom bar and Settings are not.
  With Reduce Transparency on in the system, both are opaque. Changing the option in the Settings
  window changes the main window when you click back to it.
- **Companion rail glyphs (V11), real window with a companion:** each companion on the rail at
  the right edge is a plain one-colour glyph in the theme's colour: its own (a companion with an
  `icon`), else its sprout's icon, else a generic panel glyph; never a letter and never the
  sprout's coloured tile; the open one is marked. Settings › General › "Show companion names"
  adds each name beside its glyph as vertical text and widens the rail; off, the rail is glyphs
  alone again. Graft shows its sprout icon (or the panel glyph) until it declares a glyph.

## Any system
1. **Start the app** from the installed build (not a dev run): it opens, the dock and the
   Settings page appear, and quitting and starting again keeps your fields.
2. **Settings › Options** (a sprout that declares settings, such as Tend after its next release):
   a number, a text, a path, a choice and a switch each show under the sprout's name; a change
   is kept after restarting Croft; a number outside its limits is refused with a message; the
   sprout's view hears the change at once (`settings.changed`).
3. **A sprout that moves between its workbench and its companion** (Farmhand after its next
   release): the move button focuses the sprout you were on and shows the companion beside it;
   "open my workbench" closes the companion and focuses the sprout.
4. **Agents** (Settings › Agents): an agent connected over MCP is listed under its own name and a
   tool call reaches the sprout with that agent's name (the chat name appears only when the
   agent says it).
5. **`projects.open` and worktrees** (Tend, Graft after their next releases): the worktree list of
   a repository is right (branch, current), and opening another worktree opens it as a project.
6. **A terminal that runs a command** (Tend): a tab started with a program and an environment runs
   it by itself, shows its output and reports its exit code.

## macOS
7. **Install from the `.dmg`**: drag to Applications, first start passes Gatekeeper the way the
   notes say, the Dock icon is the new one.
8. **The `croft` command-line archive**: unpack it, run `croft --version`, and start the MCP server
   from it; the version is the release's.

## Windows (new in this release; never run on a real PC)
9. **Install** with the `.exe` (NSIS) or the `.msi`: it installs, starts from the Start menu and
   uninstalls cleanly.
10. **Agent socket**: with Croft running, an MCP agent started with the `croft` archive's command
    connects (a named pipe, not a file); the call shows in Settings › Agents.
11. **Paths**: open a project on a drive other than `C:`; files open, and the project's address
    looks right.

## Linux (new in this release; never run on a real PC)
12. **Install** the `.deb`, or run the `AppImage` (`chmod +x` first): it starts, the window and
    Settings render, and the keychain prompt (Secret Service) works when a sprout stores a secret.
13. **The `croft` archive** runs the same as on macOS (item 8).


## New in 0.11.0 (a pre-release: nothing below was run in a real window)

- [ ] **Whole-computer permission** (a sprout whose manifest asks `fs.read = ["computer"]`, such as Burrow after its next release): the install screen says "Read every file on this computer" (and "Read and change…" with `write`); installing it is the one yes; the sprout then opens any folder or disk with no question per folder. Settings › Permissions lists "Open any folder or disk, with no question" with Revoke; after Revoke the sprout asks per folder again. An update that adds the scope to a sprout you already have asks once more, on its own, and refuses to install without that yes.
- [ ] **A general field with several folders open** (Burrow): a file call for any folder the sprout has open is answered, not only the last one opened; an address in a folder it never opened is refused.
- [ ] **Companion rail** (Graft with Tend): a companion that sets `besideSelf = false` is not offered beside its own sprout; the rail lists only the companions that may show beside the sprout in front, and is hidden when there are none. Graft's Source control still opens beside Tend.

## New in 0.10.2 (a pre-release: nothing below was run in a real window)

- [ ] Nothing changes for normal use. For test runs: an app started with `CROFT_HOME=<a throwaway folder>` and `croft mcp` / `croft serve` started with the same `CROFT_HOME` use that folder, and never touch your own fields, projects or files.

## New in 0.10.1 (a pre-release: nothing below was run in a real window)

- [ ] Started from the Dock (not from a terminal), a sprout that runs a program installed with Homebrew (Burrow's video and audio with FFmpeg) finds it and plays; before, it said "FFmpeg is needed".
- [ ] In a general field, the empty page lists each sprout that can open there as a button, and pressing one opens it.
- [ ] Edit field (and New field): the Project and General choices are readable, one under the other, nothing cut off or overlapping.
- [ ] The new app icon shows in the Dock and the window.

## New in 0.10.0 (a pre-release: nothing below was run in a real window)

**Field modes**
- [ ] New Field and Edit field show "Project field" and "General field", each with a line saying what it means. A new field is a project field.
- [ ] In a general field: no project tabs, no project menu and no folder drop on the title bar; the empty state reads "Open a folder in a sprout."; the dock lists only sprouts that declare `[field] modes` with `general` (none of the current first-party sprouts do yet, so expect an empty dock until Burrow ships it).
- [ ] Switch a field from project to general and back: projects already open stay as they were, and the tabs come back.
- [ ] A sprout that declares `general` (Burrow, once released): "Open folder" shows the system folder picker, the folder works as its own, and another sprout in the same field cannot see it.

**Companion rail and navigation**
- [ ] The rail shows each sprout's icon (not a letter). "Keep open" is not on the companion's title any more. The floating sprout button never sits on the rail (drag it near the right edge).
- [ ] With one sprout on in a field the floating button is gone; with two or more it is there.
- [ ] Settings, New Field and the first-run flow: one header with "Back to <place>" at the same spot, Esc leaves a page unless something inside it uses Esc, and Cancel is at the top right.

**New API (needs sprouts that use it; try when they ship)**
- [ ] Farmhand's handoff (`fs.copyTo`): copying a file into another open project asks every time and names the destination; "Don't allow" writes nothing; a file already there is not replaced.
- [ ] Tend's language features (`providers.extensions`): an installed language extension (Dart, Kotlin, Swift) is found by Tend; one turned off in the field is not.

## Icon appearance (`plans/icon-appearance.md`, API 0.9)

- [ ] Sprouts you already have installed, built for API 0.7 or 0.8, still load and run on 0.9.0. (I1)
- [ ] After choosing a shape or style, `settings.toml` keeps your comments and other keys. (I2)
- [ ] In the real app, not the browser shell: all three styles in all three shapes, in One Dark and One Light, in the picker, the floating button and Settings › Sprouts. Color art shows (the webview's CSP allows it). (I3)
- [ ] Open two windows, change the shape in one: the other follows. (I3)
- [ ] The white glyph on the blue accent tile is readable enough for you (about 2.4:1 in One Dark). (I3)
- [ ] macOS, a bundled build: at start and on every change in Settings › Appearance, the Dock icon changes without a restart, and it is right again after quitting and opening. Nobody has watched this yet. (I4)
- [ ] macOS: the Dock icon is full-bleed, like the new app icon. Check it doesn't look too big next to other apps. (I4)
- [ ] Windows and Linux: what follows the choice. Not tried by hand. On Windows expect the taskbar to keep the bundled icon: the Tauri call only sets the small window icon, which a window without a title bar doesn't show. (I4)
- [ ] In the real app, drag a sprout in the picker by its color art: it moves, and the next click still opens it. (review fix)
- [ ] The new Croft app icon (srctool/croft#299, in `milestone/tend-needs`) is in the release, or Finder shows the old icon while the Dock shows the new art. (I4)

## Release notes to check

- [x] Done in the release prep: every entry sits under `[0.10.0]`.
- **Tool windows (V12):** with a sprout that declares `[[contributes.windows]]` (for example Burrow's Find Duplicates…): `ui.openWindow` opens a separate native window with a system title bar that shows only the sprout's view, none of Croft's dock, tabs, companion rail or bars. Opening it again brings the same window forward and sends the new params (`ui.windowParams`); it is not duplicated. Closing it sends `ui.windowClosed`. Turning the sprout off in the field or removing it closes its window. The window follows the field's theme and has only the sprout's own permissions. (Not run here: needs a real window and a sprout that declares one.)
- **Double Shift (Burrow):** with a sprout that handles `ui.doubleShift` in front, focus in Croft's own chrome (the title bar, the dock; not in the sprout's view): press Shift twice quickly, the sprout reacts. Shift + a letter, a held Shift, or two presses over half a second apart do nothing. Inside the sprout's view the sprout's own keys handle it. Nothing happens in Settings or a tool window. (Not run here: needs a sprout that handles it.)
- **Parts read (Burrow):** in a sprout that calls `parts.list`: turn a part on or off in Settings › Sprouts › Configure Parts; after the sprout starts again the list shows it on or off, and a required part is always on. (Not run here: needs a sprout that reads it.)
- **Menu check marks (Burrow):** with a sprout that declares a `toggle = true` menu entry and calls `commands.setChecked`: the entry shows a check in the menu bar (macOS) and the ≡ menu when the sprout says so, and loses it when the sprout says not; turning the sprout off removes it. (Not run here: needs a sprout that sends it.)
