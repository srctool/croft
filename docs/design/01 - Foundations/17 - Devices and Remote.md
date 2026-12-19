---
tags: [croft, foundations, remote, mobile]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 17 - Devices and Remote

Croft can run on several **devices** you own (a laptop, a VPS, later a phone), linked so that a project or a sprout's work lives on one device while you use it from another. The protocol is made for this **now**, before 1.0; the link itself ships **after 1.0**, in steps ([ADR-58](../03%20-%20Project/02%20-%20Decisions.md)). Drawn in the [Devices and remote row of the mockup](https://claude.ai/artifact/K9JfSHbLPCuiBt3TVjUdpJ#page-host): opening a remote project, working on one with forwarded ports, pairing devices, and Bloom on a phone.

## Why it works with Croft's design

Sprout views never talk to their sidecars directly: everything goes through the host as JSON-RPC ([Plugin Model](03%20-%20Plugin%20Model.md)). So a sidecar can run on another device while its view runs on yours, and neither has to know.

```
 laptop (Croft, windows)  ←── encrypted link ──→  VPS (Croft, headless: `croft serve`)
   views: Tend, Graft, Farmhand                     sidecars: language servers, git, claude, builds
   Greenhouse: local emulator and phone              the project's files
        ↑
        └── link ──→ phone (Croft mobile, later): Bloom browsing the laptop's media
```

## Cases it covers

| Case | How |
|---|---|
| **Develop on a VPS, test on local devices** | the VPS runs Croft without windows (`croft serve`) with the sprouts' sidecars. On the laptop you open a **remote project**: views are local, so typing is instant; files, git, builds and Farmhand's `claude` stay on the VPS. Greenhouse stays on the laptop, where the devices are; the host **forwards ports** across the link so a build on the VPS installs to and debugs the local emulator. |
| **Media from the laptop on the phone** | Croft on the phone pairs with the laptop; Bloom on the phone browses the laptop's folders and streams video device to device, seekable, with no cloud copy |
| **Laptop and desktop** | open a project that lives on the other machine without syncing it |

## Build it in now (before 1.0)

Cheap now, and breaking for every sprout if added later:

| Rule | Detail |
|---|---|
| **Core and shell** | the host is split internally into a **core** (permission broker, projects, sidecars, PTYs, file access, MCP) and a **shell** (windows, views, menus). In 1.0 both run in one process; later the shell can talk to a core on another device. |
| **Addresses name a device** | a resource is `croft://<device>/<project>/<path>`; the local device is implied, so 1.0 sprouts never see the difference |
| **No local assumptions in the plugin API** | a view never gets an OS path it reads by itself; it asks the host. A sidecar's paths are paths on its own device: `fs.localPath` refuses a URI on another device with `-32004` (ADR-64). Byte streams (files, media, terminals) go through the host, not shared memory: file URLs stay on the sprout's own origin, sidecar streams are pulled with `streams.read`, and the host proxies the bytes from the other device (ADR-70). |
| **Latency-tolerant calls** | every host call is async and cancellable; views show loading states (they already must, [Host Screens](13%20-%20Host%20Screens.md)) |
| **Device in the permission broker** | grants are recorded per device, so "run `git` in this project" on the VPS is separate from the laptop |

## The link (after 1.0)

| Piece | Plan |
|---|---|
| **First: SSH** | a VPS is reached the way you already reach it. Croft starts `croft serve` over SSH and tunnels the RPC through it: no new accounts, keys or open ports. |
| **Then: peer to peer** | QUIC between devices, through firewalls, with an encrypted relay as fallback (the approach of Rust's **iroh**); a relay only ever sees encrypted bytes |
| **Pairing** | each device has its own key pair. Pair with a QR code or a short code, confirmed on both screens. **No Croft account and no Croft server**, like the rest of Croft. |
| **What crosses** | RPC between hosts, file reads for views, terminal and media streams, forwarded ports |
| **Permissions** | every call is checked by the broker **on the device where it runs**; a device's projects and sprouts are opened to another device only after pairing, per project |
| **Port forwarding** | per project, listed in the status bar, closed when the project closes |

## Croft on phones and tablets (R3)

On a phone or tablet, Croft is a **client of another device**: it connects to a Croft on your laptop, desktop or VPS and uses that device's fields and sprouts. It feels like Safari: your **fields** are like Safari's profiles, and the **sprouts** in a field are like its tabs ([ADR-60](../03%20-%20Project/02%20-%20Decisions.md)).

```mermaid
flowchart LR
    A["1 Connect: pick a device"] --> B["2 Pick a field (like Safari profiles)"]
    B --> C["3 Sprouts as tabs: overview grid"]
    C --> D["4 A sprout full screen; bottom bar: sprout · project"]
    D -- "tabs button" --> C
    C -- "field button" --> B
    B -- "devices" --> A
```

| Step | Phone | Tablet |
|---|---|---|
| **1 Connect** | a list of paired devices with their state (online, via relay, offline); **Pair a device** with a QR code. The last device opens on its own next time. | the same, as a sheet |
| **2 Field** | the device's fields as cards with icon, color and name, like Safari's profile picker; the one open on the desktop is marked | a sidebar: device on top, fields below |
| **3 Sprouts** | a grid of the field's sprouts as cards with a live preview of each, like Safari's tab overview; sprouts with no mobile parts are greyed ("Open on desktop"); the field's name and icon at the top switch fields | sprouts as tabs along the top, like Safari's tab bar on iPad |
| **4 In a sprout** | full screen; a bottom bar like Safari's address bar showing **sprout · project**: tap the project to switch projects, swipe the bar left or right to the next sprout, the tabs button to go back to the grid | the sprout fills the area beside the sidebar; a companion (Greenhouse, Tend's terminal) can open in a split |

**Rules**
- Croft on a phone holds **no fields of its own**: fields, sprouts, settings and secrets stay on the device you connect to. The phone keeps only the pairing and recent choices.
- Sprouts run their **sidecars on the connected device**; only their views run on the phone (iOS allows no sidecar processes; Android limits them). WebAssembly sidecars may run on the phone later (ADR-5).
- Each sprout declares which **parts** work on a phone or tablet (`os = ["ios", "android"]`, plus a compact layout). Likely first: Bloom's viewer, Farmhand's chat, Graft's review, Greenhouse's mirror of a remote emulator; Tend's editor probably not.
- Switching device or field never loses work on the desktop: the phone only attaches to it.

## Steps

| Step | Gives | Covers |
|---|---|---|
| **Before 1.0** | core and shell split, device in addresses, no local assumptions in the API | nothing visible; keeps the door open |
| **R1** headless host and remote projects over SSH | `croft serve`, Open Remote Project…, port forwarding | develop on a VPS, test locally |
| **R2** pairing and peer-to-peer links | your devices list, QR pairing, relay fallback | laptop ↔ desktop, the VPS without SSH |
| **R3** Croft on phones and tablets | connect to a device, pick a field, sprouts as tabs (ADR-60); sprouts' views on mobile, sidecars on the connected device | the phone media player |
| **R4** mobile parts and WebAssembly sidecars | sprouts that run fully on a phone | more sprouts on mobile |

## Words

Plain words: **devices**, **remote project**, **pair**, **link**. Gardening names are only for the host and the sprouts; **fields** keep their name (ADR-58).

## Open questions

- [x] Design the protocol for remote use before 1.0; ship the link after (2026-11-29, ADR-58).
- [x] SSH first for the VPS case; peer to peer after (2026-11-29, ADR-58).
- [ ] Sharing a project with **someone else's** device (pair programming): later, with its own permission model.
- [ ] Do agents' MCP connections cross devices (an agent on the VPS using Greenhouse on the laptop)? ADR-31 keeps MCP local for 1.0.
