# Release checks by hand

What the tests can't see. Tick a line when you've checked it on a build of the release.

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

- [ ] `milestone/tend-needs` adds API methods under 0.8.1's `[Unreleased]`, and this milestone raises the API to 0.9.0: after both reach `develop`, the changelog lists each entry under the version that ships it.
