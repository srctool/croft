---
tags: [croft, sprouts, devices, mobile]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 04 - Greenhouse

> [!TIP]
> **Development docs**
> This note is the summary. The development-ready docs (requirements, architecture, protocol, UI specification, development, roadmap, decisions) are in Greenhouse.

> [!NOTE]
> **One sentence**
> **Greenhouse**, the devices sprout, shows and controls **iOS simulators, Android emulators and real Android phones** inside Croft, the way Android Studio's Running Greenhouse window and Claude Desktop's simulator panel do, so a mobile app can be run, watched and reviewed without leaving the window ([ADR-27](../03%20-%20Project/02%20-%20Decisions.md)).

> [!WARNING]
> **Ideation**
> The feasibility notes below come from how existing tools work (Android Studio, scrcpy, `simctl`), not from a spike. Each part needs one before it's planned.

## Parts

| Part | Default | OS | Gives | How |
|---|---|---|---|---|
| `android-emulator` | on | all | list, start and stop AVDs; the emulator's screen in a view, with touch, keys, rotate, back and home | the emulator's **gRPC** interface (what Android Studio uses to embed it): screen frames and input |
| `android-mirror` | on | all | a real Android phone's screen over USB or Wi-Fi, with control | the **scrcpy** approach: a small server pushed over `adb` streams H.264 and injects input (scrcpy is Apache-2.0) |
| `ios-simulator` | on | **macOS only** | list, boot and shut down simulators; the screen in a view; taps and typing | layered: `simctl` to manage, SimulatorKit frames or window capture to show, a separate helper for input (see below) |
| `ios-mirror` | off | macOS only | a real iPhone's screen, **view only** | macOS exposes a USB-connected iPhone as a capture device; there's no public way to control it. Later. |
| `logs` | on | all | `logcat` and the simulator's log, filtered by app | `adb logcat`, `simctl spawn … log stream` |
| `capture` | on | all | screenshots and screen recordings, saved into the project | `adb screencap` / `screenrecord`, `simctl io` |

Parts that can't run on this OS are hidden at install ([Plugin Model](../01%20-%20Foundations/03%20-%20Plugin%20Model.md), `os` on parts).

## iOS simulator: layers

Apple's public `xcrun simctl` boots, installs, launches, opens URLs, and takes screenshots and recordings, but has **no input** (taps, swipes, typing). So the part is built in layers, and the risky layer is kept apart ([ADR-29](../03%20-%20Project/02%20-%20Decisions.md)).

| Layer | How | Always works? |
|---|---|---|
| **1. Manage** | `simctl`: list, boot, shut down, install, launch, logs, screenshots, recordings | yes, public |
| **2. Show** | SimulatorKit's screen frames when available (fast, sharp); otherwise capture the Simulator window with ScreenCaptureKit (needs the Screen Recording permission) | yes, with the fallback |
| **3. Control** | `greenhouse-sim-helper`, a separate process using Xcode's private CoreSimulator and SimulatorKit frameworks for touch and keyboard events (the approach of Meta's `idb`); **WebDriverAgent** (Apple's public XCUITest, as Appium uses) as the fallback | on known Xcode versions |

**Containing the risk**

- **The risk is breakage, not distribution.** Croft isn't on the App Store and doesn't ship Apple's frameworks; the helper loads them from the user's own Xcode. A new Xcode may change them.
- **Separate helper.** A crash or mismatch in `greenhouse-sim-helper` never takes down Greenhouse or Croft.
- **Version check.** The helper knows which Xcode versions it supports. On an unknown one it tries WebDriverAgent, and if that isn't set up, switches the device to **view-only** and says so in the toolbar, instead of failing strangely.
- **Updated with Xcode.** Checking and updating the helper for each major Xcode release is part of Greenhouse's release routine.

| Input route | Speed | Setup | Stability |
|---|---|---|---|
| Private frameworks (primary) | fast | none | may break on Xcode updates |
| WebDriverAgent (fallback) | slower, about 100 ms or more per action | built once with Xcode, runs a test app in the simulator | stable across releases |
| View-only (last resort) | | | always |

Clicking into Simulator.app's window through accessibility events was considered and not chosen: the window must stay visible, it needs the Accessibility permission, and it isn't really embedding.

## The device companion

Devices are mostly used **while working in another sprout**: editing in Tend, chatting in Farmhand, reviewing in Graft. So Greenhouse's main view is a **companion** ([ADR-52](../03%20-%20Project/02%20-%20Decisions.md)): pinned at the right edge of the window, it stays there whichever sprout is focused ([Container](../01%20-%20Foundations/07%20-%20Container.md)).

```
┌ companion: Greenhouse ───────────────┐
│ [Pixel 8 · API 35 ×] [iPhone 16 ×] + │   tabs: one per running device
│ rotate back home overview shot rec ⋯ │   toolbar
│      ┌──────────────┐                │
│      │   screen     │                │   at real aspect ratio, scaled to fit
│      └──────────────┘                │
│ ● running · com.example.app          │   status: device state, the app in front
└──────────────────────────────────────┘
```

| Piece | Behavior |
|---|---|
| **Device tabs** | one tab per running device, like Android Studio's Running Devices window. Click to switch; × stops showing it (the device keeps running unless you choose Stop Device). Drag to reorder. |
| **+** | a menu of devices that aren't showing: emulators and simulators to start, connected phones to mirror; Device Manager… at the bottom |
| **Toolbar** | rotate, back, home, overview (Android), screenshot, record, and ⋯ (Stop Device, Wipe Data, Show Logs, Pop Out) |
| **Screen** | taps, swipes and typing go to the device; an agent's tap flashes where it landed |
| **Keys** | device tabs are a **switcher** (ADR-50): Switch Device… `⌥⌘J`, Next and Previous Device, and a key per device if you set one |
| **Shows with** | the sprouts Greenhouse has an integration with (below), each of which can turn it off |
| **Popped out** | the same tabs and toolbar in a small always-on-top window, for a second screen |

Only the **selected tab** streams video. Other tabs show their last frame, and a collapsed companion or a hidden window streams nothing.

## Integrations

Settings › Greenhouse › **Integrations** has one row per sprout Greenhouse works with, and **a row appears only when that sprout is installed and turned on in this field** ([ADR-53](../03%20-%20Project/02%20-%20Decisions.md)). With none of them installed, the page says which sprouts would add something.

| With | Available when | Settings |
|---|---|---|
| **Tend** | Tend is on, with a language extension that runs apps (Flutter first) | devices as run targets in Tend's run configurations; start the chosen device on Run; show the companion beside Tend |
| **Farmhand** | Farmhand is on | give its chats the `devices_*` MCP tools; `act` tools (tap, type, install) ask first, or are allowed for this project; show the companion beside Farmhand |
| **Graft** | Graft is on | "Attach screenshot" on review comments; show the companion beside Graft |

Turning a row off doesn't uninstall anything: Greenhouse treats that sprout as absent. Removing the sprout hides the row and keeps its values for when it comes back.

## When Greenhouse is focused

Greenhouse has an icon in **both docks** ([ADR-54](../03%20-%20Project/02%20-%20Decisions.md)): the one on the **companion rail** (right) opens and closes the device mirror; the one in the **sprout dock** (left) focuses Greenhouse and opens the **device manager**:

| Area | Holds |
|---|---|
| Side (replaces the file tree) | every device: emulators, simulators, connected phones; create, start, stop, wipe |
| Main | the selected device's details: system image, size, state, installed apps |
| Bottom | logs for the selected device and app |

The companion stays beside the manager, so a device started here shows up as a new tab.

## Working with other sprouts

The sprout implements a **`devices` provider** ([Projects and Events](../01%20-%20Foundations/04%20-%20Projects%20and%20Events.md)):

| Call | Used by |
|---|---|
| list devices, start one | Tend's Flutter extension (device picker), any sprout |
| install and launch an app | Tend's `run-debug`, the Flutter extension |
| screenshot, start or stop recording | review flows: attach a screenshot to a Graft review comment |

Events: `devices.started`, `devices.stopped`, `devices.appLaunched`.

## How the screen reaches the view

```mermaid
flowchart LR
    DEV["emulator (gRPC) / phone (adb + scrcpy server) / simulator (capture)"] --> SIDE["Greenhouse sidecar (Rust)"]
    SIDE -- "H.264 stream" --> VIEW["device view (iframe)"]
    VIEW -- "WebCodecs decode → canvas" --> SCREEN["screen"]
    VIEW -- "taps, keys" --> SIDE --> DEV
```

- **Video, not images.** Frames arrive as an H.264 stream and are decoded in the view with **WebCodecs**. Support differs by webview (WebView2, WebKit on macOS, WebKitGTK on Linux), so the fallback is compressed still frames at a lower rate. To check in the spike.
- **Input** goes back through the sidecar: emulator gRPC, scrcpy's control channel, or the simulator helper.
- The device itself is an external process. Croft starts and stops it but doesn't own its memory.

## Agents (MCP)

Agents such as Claude Code can see and use running devices through the host's MCP server ([Agents and MCP](../01%20-%20Foundations/12%20-%20Agents%20and%20MCP.md)):

| Tool | Kind | Does |
|---|---|---|
| `devices_list`, `devices_start` | read / act | list devices, start an emulator or simulator |
| `devices_screenshot` | read | PNG of a device screen, optionally scaled |
| `devices_tap`, `devices_swipe`, `devices_type`, `devices_press_button` | act | input, in device points |
| `devices_launch_app`, `devices_install_app` | act | run the app being built |
| `devices_logs` | read | recent log lines for an app |

Each tap or swipe from an agent flashes on the device view, so the user sees what the agent did.

## Performance

| Cost | Rule |
|---|---|
| The emulator or simulator | runs outside Croft; often 1–2 GB, the same as from Android Studio or Xcode. Shown on the Memory page as external. |
| Decoding video | one stream, for the selected device tab of a visible companion; **other tabs, a collapsed companion and a hidden window stop the stream** but leave the device running |
| Sidecar | Rust, one per window; `keepAlive` only while recording. A pinned companion keeps Greenhouse live (it isn't frozen). |
| Expected memory | declared per part, for example `views = "120MB"` for a device view |

## Permissions

| Permission | For |
|---|---|
| `process` | `adb`, `emulator`, `xcrun`, `greenhouse-sim-helper` |
| OS permissions (macOS) | Screen Recording, only if the window-capture fallback is used |
| `network` | `localhost` only (emulator gRPC, scrcpy's forwarded ports); Wi-Fi debugging asks for the phone's address |
| `fs` | the project (screenshots, recordings), the Android SDK and Xcode folders to find tools |

Android SDK, emulator images and Xcode are **not** downloaded by Croft: they're large and licensed by Google and Apple. The sprout finds them where Android Studio and Xcode put them, or asks for their path.

## Done when (first version)

- [ ] An Android emulator starts from Croft and is usable in a tab: taps, typing, rotate.
- [ ] A USB Android phone mirrors with control.
- [ ] On macOS, an iOS simulator boots and shows in a tab; taps work on the current Xcode.
- [ ] On an Xcode version the helper doesn't know, the simulator still shows, in view-only or through WebDriverAgent.
- [ ] A Flutter app runs on a picked device from Tend, and stays visible in the companion when focus moves to Farmhand.
- [ ] Two devices show as tabs in the companion and switch with a key.
- [ ] Claude Code takes a screenshot and taps through the app with `devices_*` tools.
- [ ] A hidden device tab uses no decode time.

## Open questions

- [x] iOS simulator input: layered, with private frameworks in a separate helper, WebDriverAgent as fallback, view-only as the last resort (2026-11-26, ADR-29).
- [x] An icon in each dock: left for the device manager, right (companion rail) for the mirror (2026-11-28, ADR-54).
- [x] Integrations with Tend, Farmhand and Graft, each shown only when that sprout is on; the companion shows with them (2026-11-28, ADR-53).
- [x] The device mirror is a companion with device tabs, beside every sprout; the dock icon opens the device manager (2026-11-28, ADR-52).
- [x] Greenhouse exposes MCP tools to agents, through the host's MCP server (2026-11-26, ADR-28).
- [x] Priority: right after Pollen, as L6 (2026-11-26); L7 since Farmhand joined first (2026-11-28, ADR-49).
