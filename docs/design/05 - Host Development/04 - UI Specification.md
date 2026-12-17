---
tags: [croft, host-development, ui]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 04 - UI Specification

The shell's screens as built. The screen list with what each shows is [Host Screens](../01%20-%20Foundations/13%20-%20Host%20Screens.md) (H1–H35); the mockup draws them ([Host page](https://claude.ai/artifact/K9JfSHbLPCuiBt3TVjUdpJ#page-host)). This note adds the build details: components, sizes, states, keys and focus order.

## Look and sizes (ADR-37)

| Element | Size | Camouflage component |
|---|---|---|
| Title bar | 36 px | custom; a darker frame with a 4 px strip of the content's color at its foot |
| Project tabs | 28 px (32 px comfortable) | plain buttons; rounded top, curving into the strip |
| Dock | 52 px wide collapsed, 180 px expanded | custom |
| Dock items | 30 px tall, 40 px wide collapsed; full width expanded | plain buttons (pill) |
| Companion rail items | 30 × 34 px | `camo-icon-button` |
| Rows (file tree, lists) | 24 px | `camo-list-item` (compact) |
| Tabs | 32 px | `camo-tabs` |
| Buttons, fields | 32 px | `camo-button`, `camo-text-field` (label above) |
| Dialogs | 16 px corners | `camo-dialog` |
| Status bar | 22 px | custom |

Theme: One Dark or One Light roles in `--camo-*` tokens; system font for UI, JetBrains Mono for code; Material Symbols icons.

## Screen states

| Screens | Loading | Empty | Error |
|---|---|---|---|
| H1–H5 onboarding | — | — | a dropped file that isn't a sprout: "This isn't a Croft sprout or field." |
| H7 field ready | — | "No project open." + Open folder, recent, start actions | — |
| H8 workbench | sprout loading: its icon pulses in the dock, skeleton in the area (under 300 ms shows nothing) | — | crashed part: recovery panel (H24) |
| H14 Sprouts page | skeleton rows | "No sprouts in this field." + Add | update check failed: "Couldn't check for updates (offline)." |
| H15 installer | verifying… | — | bad signature: refused, with why; unknown key: warning and Install anyway (unsigned) |
| H22 Agents | — | "No agents connected yet." + connect lines | — |
| H25 Keymap | — | — | conflict line under the key cell |

Offline: the sprouts website and update checks say they're offline; everything local works (Host Screens › States).

## Keyboard and focus

| Key | Action |
|---|---|
| `mod+1…9`, `mod+alt+]`/`[`, `mod+alt+;` | sprouts (ADR-50) |
| `mod+P`, `ctrl+tab` | projects |
| `mod+alt+S` | fields |
| `mod+shift+P` | command palette |
| `mod+,` | settings |
| `mod+shift+D` | show floating dock |
| `mod+alt+K` | last companion |
| `F6` / `shift+F6` | move focus between regions: title bar → dock → side → main → companion → status bar |

Every region is a landmark; the dock is a `toolbar` with arrow-key navigation; dialogs trap focus and return it on close.

## A sprout in full screen

A view enters full screen only through `ui.setFullScreen` (the frame never gets `allow="fullscreen"`), and only while it's focused and visible. On desktop the window goes native full screen and the view fills it; on a phone (R3) the bottom bar hides. The host draws the way out: a short "Esc to exit" hint at the top for 2 seconds, and `Esc` (handled by the shell before the view) always leaves. The view gets `ui.fullScreenChanged`.

## App menu

Built from the menu model in `croft-core::menus` (ADR-51; contents in [App Menu](../01%20-%20Foundations/15%20-%20App%20Menu.md)): native on macOS through Tauri's menu API, a ≡ dropdown and `Alt` row on Windows and Linux drawn by the shell.

## Mobile and tablet (R3)

See [Devices and Remote › Croft on phones and tablets](../01%20-%20Foundations/17%20-%20Devices%20and%20Remote.md) (ADR-60): connect to a device, pick a field, sprouts as tabs.
