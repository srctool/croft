---
tags: [croft, foundations, security]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 05 - Security and Permissions

Anyone can publish a sprout, so a sprout is **untrusted code** by default. The host is the only thing with OS access, and it grants a sprout only what the sprout declared and the user approved.

## Permissions

| Permission | Scope | Example |
|---|---|---|
| `fs.read`, `fs.write` | `project`, the sprout's own storage, or named paths | Tend writes files in the project |
| `fs.direct` | `project` | a sidecar resolves project URIs to paths on its own device and reads them directly (`fs.localPath`, ADR-64); shown as "its helper reads this project's files directly" |
| `process` | named executables only, never a shell | `git`, `ssh`, `gh`, `cargo` |
| `network` | named hosts | `api.github.com` |
| `secrets` | named keys in the OS keychain, private to the sprout and to the field | `github-token` |
| `clipboard` | read, write | Bloom's Copy Path; calls run in the shell and are logged without their content |
| `terminal` | open an interactive terminal | a terminal sprout |
| `system.open` | open a resource in the OS's default app (`openers.open` with `target: "system"`, ADR-67) | Bloom's Open in default app for a video it can't play; flagged as wide, asks at run time, and executable or script types always ask again |

- **Host-drawn UI is consent.** Reveal, Open With and the default app chosen from the host's resource menu or picker need no permission, because the user picked them in UI the sprout can't draw or fake (ADR-67).
- **A hand-off grants access.** A resource handed to its opener (`openers.handle`: the file tree, Open With, a drop, Finder) gives that sprout access to exactly those URIs for the session: read, plus write when the opener declares `access = "edit"` (ADR-67).

- **How long a grant lasts.** Prompts at run time (a new host, an agent's `act` tool, a process outside the declared list) offer **Allow once**, **Allow for this session** and **Always allow**. Install-time permissions are "always" until the sprout is updated or uninstalled (ADR-31).
- **Install shows the list.** The user sees every permission before installing, in plain words ("Run git, ssh and gh in this project").
- **An update that adds permissions asks again.** It doesn't activate until approved.
- **Wide permissions are flagged.** `fs` outside the project, `process` on a shell or interpreter, `network` to `*`.
- **Project trust.** A project opened for the first time is untrusted: sprouts can read it but not run processes in it until the user trusts the folder.

## Enforcement

```mermaid
flowchart LR
    BIT["sprout view or sidecar"] -- "API call" --> BROKER["permission broker (Rust)"]
    BROKER -- "allowed" --> OS[("OS")]
    BROKER -- "denied" --> ERR["error to the sprout + log entry"]
```

- **Views** run in sandboxed frames with a strict Content Security Policy: no network, no `eval`, no access to the shell's DOM. They reach the outside only through `postMessage` to the host.
- **Sidecars** are separate processes. The host passes them no inherited secrets and a cleaned environment. OS-level sandboxing of sidecars (macOS sandbox profiles, Windows AppContainer, Linux namespaces) comes **after 1.0, macOS first** (ADR-31); for 1.0 a sidecar is trusted with what the OS lets the user do, and that is said plainly on install. When sandboxing comes, an `fs.direct` grant becomes the rule that lets the project root into the sidecar's sandbox (or, for a WebAssembly sidecar, the folder the host opens for it), and writing through a direct path also needs `fs.write` (ADR-64).
- Tauri 2's capability system limits what the shell webview itself can call.
- **The OS file manager** (Finder, File Explorer) only ever sees one small host-owned helper. Sprouts declare system actions; they never install shell extensions or load code into the file manager, and the whole feature is off until the user turns it on ([System Integration](16%20-%20System%20Integration.md), ADR-57).

> [!WARNING]
> **Sidecars aren't sandboxed in 1.0**
> A process can open files and sockets without asking the host. Option B in [Plugin Model](03%20-%20Plugin%20Model.md) (WASM) would close this gap. Until then, install review and signing carry the weight.

## Threats

| Threat | Mitigation |
|---|---|
| A sprout reads secrets from another sprout | secrets are keyed per field and per sprout; no API to list others |
| A shared `.croft-field` leaks secrets | field files never contain secrets, history or recent projects ([Fields](10%20-%20Fields.md)) |
| A sprout exfiltrates code | `network` hosts declared and shown; views have no network |
| A sprout runs a shell to escape `process` limits | shells and interpreters need a flagged permission |
| An agent misuses a sprout's tools | agents allowed per field; `act` tools ask per session; every call logged; the broker limits tools to the sprout's permissions ([Agents and MCP](12%20-%20Agents%20and%20MCP.md)) |
| Text in a screenshot or log steers an agent | tool results are marked untrusted content |
| A malicious update | signed sprouts; updates that add permissions ask again; version pinning |
| A malicious repository (hooks, configs) | project trust before processes run; Graft keeps Graft's guards |
| A copycat sprout with a known id | ids namespaced by author (`srctool.graft`); the signing key is pinned at first install, and a different key is flagged ([Distribution](09%20-%20Distribution.md)) |

## Open questions

- [x] Signing: each author signs with their own minisign key; Croft pins the key per sprout ([Distribution](09%20-%20Distribution.md), ADR-19).
- [x] OS sandboxing for sidecars: after 1.0, macOS first (2026-11-26, ADR-31).
- [x] Session permissions: Allow once, Allow for this session, Always allow (2026-11-26, ADR-31).
