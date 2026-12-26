# Release checks by hand

What the tests can't see. Tick a line when you've checked it on a build of the release.

## Icon appearance (`plans/icon-appearance.md`, API 0.9)

- [ ] Sprouts you already have installed, built for API 0.7 or 0.8, still load and run on 0.9.0. (I1)
- [ ] After choosing a shape or style, `settings.toml` keeps your comments and other keys. (I2)
- [ ] In the real app, not the browser shell: all three styles in all three shapes, in One Dark and One Light, in the picker, the floating button and Settings › Sprouts. Color art shows (the webview's CSP allows it). (I3)
- [ ] Open two windows, change the shape in one: the other follows. (I3)
- [ ] The white glyph on the blue accent tile is readable enough for you (about 2.4:1 in One Dark). (I3)
