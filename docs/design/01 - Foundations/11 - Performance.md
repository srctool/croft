---
tags: [croft, foundations, performance]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 11 - Performance

Croft should stay light however many sprouts and fields a user has. Storage is kept small by **what gets installed**; memory by **what's allowed to run** ([ADR-25](../03%20-%20Project/02%20-%20Decisions.md)). All numbers here are estimates until the L1 spike measures them on each OS.

## Budgets

Checked in L1 on macOS, Windows and Linux, then in CI on every release.

| Budget | Target | Measured how |
|---|---|---|
| Installer | under 20 MB | release artifact size |
| Cold start to the welcome tab | under 1 s | launch to first paint; on macOS the gate is real hardware, CI runners only inform (ADR-69) |
| Switch focus to a live sprout | under 100 ms | tap to first frame |
| Restore a frozen sprout | under 500 ms | tap to restored view |
| Switch project | under 300 ms | chip click to restored views |
| Memory, no sprouts | under 150 MB on macOS and Windows, under 350 MB on Linux (ADR-69) | private memory (Private_Clean + Private_Dirty, or the OS's equivalent) summed over all Croft processes, including the webview's |
| Each extra live sprout view | under 50 MB | difference with the view open and closed |
| A Rust sidecar, idle | under 20 MB | resident memory |
| A field that isn't active | 0 MB | nothing runs for it |

A budget that fails in L1 is a design problem, not a tuning task: it reopens the decision behind it (for example ADR-18 if iframes cost too much).

> [!NOTE]
> **Per-OS budgets (ADR-69)**
> WebKitGTK's web process alone holds about 201 MB of private memory on a CI runner without a GPU, so Linux's no-sprouts budget is 350 MB until it's measured on real hardware with a GPU. Shared macOS CI runners swing between under 1 s and over 2 s for the same build, so the macOS cold-start gate is a real-hardware measurement before each release.

## Where the cost is

| Part | Storage | Memory | Note |
|---|---|---|---|
| Host (Rust) | small | tens of MB | no garbage collector; predictable, but not the big part |
| Webview | the OS's, not shipped | the largest baseline | WebView2 runs several processes; WebKit runs a web content process |
| Sprout views | KB to a few MB each | per live view | JavaScript heaps, DOM, editor documents |
| Cross-origin iframes | | possibly a process per sprout | Chromium-based WebView2 may isolate each origin (ADR-18) in its own renderer; WebKit differs. **The first thing L1 measures.** |
| Sidecars | 5–15 MB per OS target | small for Rust | started lazily, stopped when idle |
| Language servers, debug adapters | tens to hundreds of MB | can reach GBs | the same cost in any editor; Croft only controls when they start |
| Fields | a few KB each | none when inactive | settings files; sprouts are shared (ADR-23) |

**Rust's ownership model** gives memory safety and no GC pauses, so the host's memory is steady. It doesn't make the webview or sprouts small; the rules below do.

## Storage

### Only your platform is installed

A `.sprout` may contain sidecar binaries for several targets. That's convenient for sharing, but it multiplies the download.

| Rule | Detail |
|---|---|
| **Install one target** | the installer unpacks only the binary for this machine and discards the others |
| **Per-target files** | authors may publish one `.sprout` per target; `sprout pack --target aarch64-apple-darwin` builds it, and the sprouts website lists each download ([Distribution](09%20-%20Distribution.md)) |
| **Universal files** | still allowed, for authors who want one link |

### Big tools on demand

Language servers, debug adapters, compilers and similar tools are **not bundled** in sprouts.

- A sprout declares the tools it can use and where to get them; the host downloads one only when it's needed and the user agrees ("Rust project detected. Download rust-analyzer (35 MB)?").
- Tools go into Croft's own **tool cache**, used by every sprout and every field, one copy per version.
- **The cache is separate from other apps' tools** (`~/.rustup`, `~/.nvm`, Homebrew…). Croft never reads or writes their folders, so updating or removing Croft can't break them, and theirs can't break Croft.
- A user can still point a sprout at a tool they installed themselves, in that sprout's settings. It's never picked up automatically.

### Housekeeping

| Rule | Detail |
|---|---|
| Versions kept | the current version of each sprout plus the previous one, for rollback; older ones are pruned |
| Caches | each sprout's cache has a size cap (default 200 MB), oldest entries evicted first |
| Uninstall | removes the sprout, its caches, settings and secrets in every field; asks about tools in Croft's tool cache |
| Project data | what a sprout saves into a project stays in the project; Croft never counts or deletes it |
| **Storage page** | in settings: usage per sprout, per field and for the tool cache, with Clear and Remove buttons |

## Memory

### What's allowed to run

| Rule | Detail |
|---|---|
| **Only the active field runs** | a field that isn't open in any window has nothing loaded; many fields cost nothing |
| **Lazy activation** | a sprout starts on first focus or an activation event, never at launch ([Plugin Model](03%20-%20Plugin%20Model.md)) |
| **Live by memory, the rest frozen** | the focused sprout always stays live. Other recently used sprouts stay live while all live sprout views together fit the **live memory budget** (default: the smaller of 600 MB or 15% of the machine's RAM; a setting). Over budget, the least recently used sprout is frozen first: state saved, iframe unloaded. Tapping a frozen sprout restores it. |
| **Only the active project is live** | other open projects keep saved state, not running views; switching projects restores from that state |
| **Idle sidecars stop** | after 5 minutes without calls, unless the sprout declares it must stay on (a stream recorder, a file watcher) |
| **Keep-alive is explicit** | a sprout that must keep running while hidden (recording, a long test run) declares `keepAlive` and the host shows it in the dock |

### Expected memory

A sprout declares how much memory its views and sidecar usually need, per part:

```toml
[parts.editor.memory]
views = "80MB"
sidecar = "0MB"

[parts.lsp.memory]
views = "10MB"
sidecar = "40MB"      # Croft's own sidecar; the language server itself is counted when it runs
```

- **Before opening** a sprout, the host adds its expected memory (for the enabled parts) to what's live, and freezes least recently used sprouts first if that would pass the budget. Opening feels instant instead of stalling while memory is reclaimed.
- **The installer shows it** next to the permissions ("Uses about 90 MB while open").
- **Measured beats declared.** The host tracks what each sprout really uses. If a sprout keeps going well past its declaration, the Memory page flags it, and the host uses the measured figure from then on.
- A sprout without a declaration is treated as 50 MB per view until measured.

### Freeze and restore

To be frozen, a sprout view implements two hooks in `@srctool/sprout`:

| Hook | Called | Returns |
|---|---|---|
| `saveState()` | before the view is unloaded (frozen, project switched, window closed) | a JSON value: open tabs, scroll positions, unsaved edits |
| `restoreState(state)` | when the view is rebuilt | |

- The host stores the state per sprout, per field and per project (for `state = "project"` sprouts).
- **Unsaved edits are never lost:** the host refuses to freeze a view whose `saveState` fails, and keeps it live instead.
- A sprout without the hooks is never frozen, only hidden, and the Storage and Memory page shows it as "always live".

### Memory page

Next to the storage page: memory per live sprout view, per sidecar and for the webview, with **Freeze** and **Stop** buttons. It helps users find the sprout that's heavy.

## What L1 measures first

1. The cost of one cross-origin sprout iframe on WebView2, WebKit and WebKitGTK, including the process it may add. That cost is counted in the live memory budget; if it's a full renderer process each, the default budget or ADR-18's one-origin-per-sprout is revisited.
2. How accurately each webview reports per-frame memory, since the budget depends on it.
3. Freeze and restore time for a sample sprout with a large state.
4. Cold start with 10 installed sprouts and 5 fields, to prove that installed-but-inactive sprouts cost nothing.

## Open questions

- [x] Live sprouts are kept by **memory**, not by count: a live memory budget, least recently used frozen first (2026-11-26).
- [x] The tool cache is **separate** from other apps' tool folders (2026-11-26).
- [x] Sprouts declare their expected memory, so the host frees room before opening them (2026-11-26).
