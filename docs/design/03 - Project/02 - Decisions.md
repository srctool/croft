---
tags: [croft, project, adr]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 02 - Decisions

> [!NOTE]
> **Names in older entries**
> ADR-1 to ADR-46 were written when the host was **Lathe**, plugins were **bits** and fields were **spaces**. They're kept as written. [ADR-47](#ADR-47) maps every old name to the new one: Lathe → Croft, bit → sprout (`.bit` → `.sprout`), space → field, Burin → Tend, Caliper → Pollen, Jig → Greenhouse, tool post → plugin API.

ADRs are never edited after acceptance; a later ADR supersedes. **Proposed** ADRs are open for change until L0 ends.

### ADR-1 Name: Lathe, under srctool (Accepted 2026-11-24; superseded by ADR-47)
- **Context:** the platform needs its own name; Graft means a Git client. Atelier, Graphite, Shelve and Rack were ruled out ([Naming](04%20-%20Naming.md)).
- **Decision:** Lathe, released as `srctool/lathe` next to Graft, Camouflage and Sinew. Graft stays the name of the Git client and of its bit.
- **Consequences:** packages use `@srctool/lathe-*` and `srctool-lathe-*`. Trademark search still pending.

### ADR-2 Rust host on Tauri 2 (Accepted 2026-11-24, author's direction)
- **Context:** the author planned to rebuild Graft in Rust with Tauri once Camouflage ships for the web. A plugin host also needs a small, fast core that owns OS access.
- **Options:**

  | Option | For | Against |
  |---|---|---|
  | **Tauri 2 (Rust)** | small binaries, low memory, OS webview; capability system; Rust for the broker | webview differences per OS; Rust is new to the author's stack |
  | Electron | one Chromium everywhere; huge ecosystem | memory and size; what users complain about |
  | Compose Desktop (like Graft) | author's stack | JVM per window; web bits would need an embedded browser |
- **Decision:** Tauri 2 with a Rust host.
- **Consequences:** the Camouflage W0 check (Tauri on Windows and Linux) becomes Lathe's first risk.

### ADR-3 All UI is Camouflage web components (Accepted 2026-11-24, author's direction)
- **Decision:** the shell and first-party bit views use Camouflage web components. Third-party bits are strongly encouraged to, and get the theme for free; they're not forced.
- **Consequences:** Lathe depends on Camouflage Web reaching v0.2.0 parity, desktop foundations included (menus, split pane, scrollbar).

### ADR-4 Graft stays a Kotlin app; the Graft bit is a rewrite of its design (Accepted 2026-11-26; superseded by ADR-41)
- **Context:** the Kotlin code can't run as a bit. Turning Graft itself into the platform would restart its roadmap.
- **Decision:** Graft continues to 1.0 under its own ADRs. The Graft bit reimplements Graft's design (parsers, fixtures, models, behavior) in Rust and web views ([Graft](../02%20-%20Sprouts/01%20-%20Graft.md)).
- **Consequences:** two implementations for a while; shared fixtures and storage formats keep them honest.

### ADR-5 Plugin boundary: sandboxed web views plus optional sidecar processes (Accepted 2026-11-26)
- **Options:** web views + sidecars; WebAssembly; in-process JavaScript; native libraries ([Plugin Model](../01%20-%20Foundations/03%20-%20Plugin%20Model.md)).
- **Decision:** web views + sidecars over JSON-RPC, with the protocol written so a WASM runtime can host the same logic later.
- **Consequences:** a process per active bit with logic; sidecars aren't OS-sandboxed in 1.0.

### ADR-6 The host alone touches the OS, through a permission broker (Proposed)
- **Decision:** every file, process, network and secret call goes through the Rust broker and is checked against declared, approved permissions ([Security and Permissions](../01%20-%20Foundations/05%20-%20Security%20and%20Permissions.md)).

### ADR-7 Bits share state only through projects, events and providers (Proposed)
- **Decision:** no bit imports or calls another bit directly ([Projects and Events](../01%20-%20Foundations/04%20-%20Projects%20and%20Events.md)).
- **Consequences:** any bit is replaceable; the host owns more interfaces.

### ADR-8 Licenses: Apache-2.0, with the Graft bit on GPL (Accepted 2026-11-26; first-party bit licenses superseded by ADR-21)
- **Context:** third parties must be free to write bits under any license. The Graft bit reuses Graft's GPL code and fixtures. Options compared in [Open Source](03%20-%20Open%20Source.md).
- **Decision:** Apache-2.0 for the host, the shell, the protocol, both SDKs, the `lathe-bit` CLI, and the first-party Code and API tester bits. GPL-3.0-or-later for the Graft bit. Docs under CC BY 4.0. DCO sign-off, no CLA.
- **Consequences:** closed-source bits are possible. The Graft bit runs as its own process, so its GPL doesn't reach the host or other bits.

### ADR-9 Sinew as conventions, not a dependency (Proposed)
- **Context:** Sinew is Kotlin and Dart; the host is Rust and the views are TypeScript.
- **Decision:** reuse Sinew's error-code format and its Event → Action → State + Effect view model as conventions only.

### ADR-10 User data as plain files (Proposed)
- **Decision:** settings, keymaps and bit data the user would share (API collections, environments) are plain text files. SQLite only for caches. Secrets only in the OS keychain.
- **Amended 2026-11-26:** data that belongs to a project (the API tester's requests, Code's run configurations) is saved inside the open project, so it's committed with the code.

### ADR-11 The first milestone is the container (Accepted 2026-11-26)
- **Context:** bits are useless without somewhere to live. The author wants the container working before any real bit.
- **Decision:** L1 builds the container: welcome tab, drag-and-drop install, the bit dock, several open projects, the shared file tree, and switching focus between bits ([Container](../01%20-%20Foundations/07%20-%20Container.md)). It's proven with sample bits.
- **Consequences:** the Graft, Code and API tester bits all start after L1.

### ADR-12 Bits are mini apps made of parts (Accepted 2026-11-26)
- **Context:** one bit, such as Code, holds many tools (editor, terminal, debugger, tests). Not everyone wants all of them.
- **Decision:** a bit declares parts. The user picks parts at install and turns them on or off later in the bit's configuration, without reinstalling. Each part owns its contributions and permissions ([Plugin Model](../01%20-%20Foundations/03%20-%20Plugin%20Model.md)).
- **Consequences:** permissions are asked per part; the manifest gets a `parts` table; every contribution names its part.

### ADR-13 Install by dropping a `.bit` file (Accepted 2026-11-26)
- **Decision:** a bit ships as one signed `.bit` archive. Dropping it anywhere on the window opens the installer (parts, permissions). "Browse…" does the same. Distribution without a server is ADR-19.

### ADR-14 Tapping a bit focuses the whole container on it (Accepted 2026-11-26; the shared file tree is superseded by ADR-71)
- **Context:** each bit is a mini app with its own layout (Code, Graft, an API tester), not a panel inside one shared layout.
- **Decision:** the dock shows one icon per bit. Tapping one switches the container to that bit's workbench; the other bits keep their state in the background. The file tree belongs to the host and is shared. The dock can be pinned or floating and auto-hidden ([Container](../01%20-%20Foundations/07%20-%20Container.md)).
- **Consequences:** a bit contributes a workbench, not only views; moving between bits goes through openers.

### ADR-15 Start without a project; several projects per window (Accepted 2026-11-26, switcher in ADR-16)
- **Decision:** first start shows only the welcome tab, which onboards the user to install a bit. The file tree, project switching and installer UI appear once a bit is installed. A window can have several projects open, one active, and every installed bit works on every project ([Projects and Events](../01%20-%20Foundations/04%20-%20Projects%20and%20Events.md)).

### ADR-16 Switch projects from the title bar (Accepted 2026-11-26)
- **Context:** VS Code and most Mac apps open each project in its own window, sometimes grouped as window tabs. The author wants several projects in one window instead. Projects can't be roots in the file tree, because a bit may hide or replace the tree.
- **Options:**

  | Option | For | Against |
  |---|---|---|
  | **Title bar switcher** | projects on top, bits on the left: two clear directions; compact chips; overflow menu scales | less room for status than a rail |
  | Project rail beside the dock | room for status badges per project | two icon strips side by side, easy to confuse |
  | Projects as roots in the file tree | familiar from multi-root VS Code | disappears when a bit hides or replaces the tree |
  | A window per project | native on every OS | what the author wants to avoid; bits and state not shared |
- **Decision:** chips for open projects in the title bar, with a status dot each, a `▾` menu for overflow and recent projects, `+` to open, and `mod+P` to quick-switch. Each project remembers its focused bit, tabs, layout and selection ([Container](../01%20-%20Foundations/07%20-%20Container.md)).
- **Consequences:** a custom title bar on every OS (Tauri's overlay title bar on macOS); a status-dot API for bits; per-project state saved by the host.

### ADR-17 Look: Camouflage's Fluent skin in Atom One colors, with JetBrains behaviors (Accepted 2026-11-26; superseded by ADR-37)
- **Context:** the author likes JetBrains IDEs' UI and the Atom One theme. Camouflage Web will ship five skins; Carbon (Graft's choice, Graft ADR-22) and Fluent were compared.
- **Options:**

  | Option | For | Against |
  |---|---|---|
  | **Fluent** | closest to JetBrains' New UI: 4 px corners, compact 24 / 32 px controls out of the box; calm neutral surfaces | Lathe and Graft look different; the Graft bit won't look like the Kotlin app |
  | Carbon | matches Graft; built for dense data tools | square corners, further from JetBrains' look; needs the compact density option (camouflage#70) |
- **Decision:**
  - **Structure:** Camouflage's Fluent skin (`skin-fluent`): 4 px corners on controls, 8 px on cards, subtle hover and pressed steps, the double-stroke focus, bottom-accent text fields, Fluent's compact sizes (24 px in toolbars, panels and rows; 32 px in dialogs and forms).
  - **Colors:** Atom **One Dark** and **One Light** through the theme's color roles, with One's blue as the brand color. Where a color carries text and fails WCAG 2.2 AA, a lighter (dark theme) or darker (light theme) step of the same hue is used, pinned by Camouflage's theme validator. The same palette gives Code's syntax highlighting.
  - **Fonts:** the platform font (Segoe UI Variable, SF Pro, Inter on Linux), as the Fluent skin expects. Code and diff font: JetBrains Mono.
  - **Behavior:** JetBrains-style, independent of the skin: tool windows, Search Everywhere (Camouflage's command palette), speed search in trees and lists, keyboard-first popups.
  - **Materials:** Fluent's Solid surface by default. Mica and Acrylic only where the OS and Tauri's window effects allow, with Solid as the fallback.
  - **Bits:** every bit gets this look through Camouflage's `--camo-*` properties. A user may change the skin or theme later, since Camouflage keeps them separate.
- **Consequences:**
  - Lathe needs Camouflage Web's Fluent skin package, which isn't built yet.
  - The Graft bit uses Lathe's look, so it differs from the Kotlin Graft app (Carbon). Graft's own ADR-22 is unchanged.

### ADR-18 Bit views are iframes, one origin per bit (Accepted 2026-11-26)
- **Context:** ADR-5 puts bit UI in sandboxed web views. Options were iframes in the shell's webview, or a separate Tauri webview per bit.
- **Decision:** each bit view is an iframe with `sandbox="allow-scripts"`, served from a custom protocol `lathe-bit://<bit-id>/` with a strict CSP set by the host. Views talk to the host only through `postMessage` and `@srctool/lathe-bit` ([Tech Stack](../01%20-%20Foundations/08%20-%20Tech%20Stack.md)).
- **Consequences:** one webview for the whole window, so less memory; the same-origin rule keeps bits apart; the host passes Camouflage's theme values into each frame.

### ADR-19 Share bits without a server: local install, author-hosted files, a listing website (Accepted 2026-11-26)
- **Context:** the author wants anyone to make and share bits without deploying to a server. A store or registry would need accounts, uploads, storage and moderation.
- **Decision:**
  - A bit is one signed `.bit` file. Users install it by **dropping it on the window** (or Browse…). Authors drop a folder to use **dev mode**.
  - **Authors host the file anywhere:** GitHub Releases, a package registry, their own site.
  - **srctool runs only a static website** that lists bits with their download links, source and public key. Listings are TOML files in a public repository, added by pull request. The site never hosts `.bit` files.
  - **Trust:** each author signs with their own minisign key; Lathe pins the key per bit id at first install. Unsigned bits install with a warning.
  - **Updates:** a bit may declare its release source (for example a GitHub repository); Lathe checks it and asks before updating. Otherwise users drop a newer file.
- **Consequences:** no backend to run; Lathe can't remove a bad bit from users' machines, so permissions and the broker carry the weight; a small `lathe-bit` CLI packs and signs ([Distribution](../01%20-%20Foundations/09%20-%20Distribution.md)).

### ADR-20 Forks are welcome, branding is not: a trademark policy enforced by ids, keys and listings (Accepted 2026-11-26)
- **Context:** the author wants people to fork and change srctool's bits, as long as a fork doesn't look like srctool's. Code licenses don't cover names or logos (Apache-2.0 section 6 says so outright).
- **Decision:**
  - `TRADEMARKS.md` in every repo: Lathe, Graft, srctool and each first-party bit's name and icon are srctool's marks. A modified version must use its own name and icon, and may say "based on" or "a fork of".
  - First-party bits use the `srctool.` id namespace and srctool's signing key. A fork needs its own id and key, so key pinning stops it from passing as an update of the original.
  - The bits website refuses listings that use srctool's names, icons or namespace; forks are listed under their own name with a "forked from" link.
  - The manifest gets an optional `forked_from` field, shown in the installer and on the site.
- **Consequences:** forking stays easy; the brand is protected without a closed license. Enforcement on the website is a review step for listings that look like srctool's ([Open Source](03%20-%20Open%20Source.md)).

### ADR-21 First-party bits under MPL-2.0 (Accepted 2026-11-26; supersedes ADR-8 for the Code and API tester bits)
- **Context:** under Apache-2.0 (ADR-8), a fork of a srctool bit could improve srctool's code and keep the improvement closed. The author wants forks to be easy, and fixes to srctool's own files to stay public.
- **Options:** Apache-2.0 (closed forks allowed), **MPL-2.0** (file-level copyleft: changed srctool files stay open, new files may be closed), GPL-3.0 (the whole fork stays open) ([Open Source](03%20-%20Open%20Source.md)).
- **Decision:**
  - **MPL-2.0** for srctool's first-party bits: Code, the API tester, and later ones.
  - **Unchanged:** the Graft bit stays GPL-3.0-or-later; the host, shell, protocol, SDKs and `lathe-bit` CLI stay Apache-2.0, so writing a new bit has no license strings.
  - **Sample bits** (`sample-notes`, `sample-clock`, the bit template) stay **Apache-2.0**, so authors can copy them as a starting point under any license.
- **Consequences:** a distributed fork must publish the source of the srctool files it changed, and may keep its own new files closed. The branding rule (ADR-20) applies on top. Relicensing back to Apache later would need every contributor's consent.

### ADR-22 Bit views are web; sidecars are any language, Rust for srctool's (Accepted 2026-11-26)
- **Context:** a bit's UI runs in an iframe, so it's always web. Sidecars speak JSON-RPC over stdio, so any language works. srctool's bits need a language for theirs.
- **Decision:**
  - **Views:** HTML, CSS and TypeScript for every bit, with Camouflage's components encouraged.
  - **srctool's sidecars:** Rust, and only where a bit needs one: Graft (git), Code (debug adapters, language servers, tests). The API tester has none.
  - **Third-party sidecars:** any language. Compiled binaries per OS inside the `.bit`, or a script with a declared runtime that the installer checks.
  - **Terminals** are a host service (PTY behind the `terminal` permission), not a sidecar job.
  - Lathe 1.0 bundles no JavaScript or Python runtime; WebAssembly (ADR-5 option B) is the later answer to "one file for every OS".
- **Consequences:** bit authors only need web skills for a UI-only bit; Rust stays an implementation detail of srctool's heavier bits ([Plugin Model](../01%20-%20Foundations/03%20-%20Plugin%20Model.md), [Tech Stack](../01%20-%20Foundations/08%20-%20Tech%20Stack.md)).

### ADR-23 Spaces: per-kind-of-work setups of the host (Accepted 2026-11-26)
- **Context:** Lathe isn't only for software. Someone may build streaming or editing bits. One user may want different bits, settings and look for different kinds of work.
- **Decision:**
  - A **space** holds: enabled bits and their parts, bit settings, look, keymap, dock, recent projects and secrets. Named "space", so Graft's own "Profiles" (git identities) keep their name inside the Graft bit.
  - **Bits are installed once and enabled per space.** One file and one update; per-space switches, parts and settings.
  - **One space per window.** The space menu sits in the title bar, left of the project chips. A second kind of work at once means "New Window with Space…".
  - **First start** asks for a starting point: a starter kit, a `.lathe-space` file, or Blank.
  - A space **exports as a `.lathe-space` file** listing bits with download links and keys, parts, look and settings, never secrets or history. The bits website lists them as starter kits (ADR-19). A kit always installs each bit's **latest** release; versions aren't pinned.
  - Space icons come from a **fixed set** with a color (Material Symbols since ADR-37).
  - Later (nice to have): a project may suggest the space it opens best in.
- **Consequences:** settings, secrets and caches are keyed by space; a second window becomes normal; the welcome tab gains a step ([Fields](../01%20-%20Foundations/10%20-%20Fields.md)).

### ADR-24 Projects are universal; a bit chooses whether its state follows the project (Accepted 2026-11-26)
- **Context:** a project isn't only a code repository. A stream setup, a recording session or a video edit is also a folder where the work and its saved files live.
- **Options:** let each space turn projects off, or have project UI appear only when a bit uses projects, or treat projects as part of every space.
- **Decision:** every space works on projects: any folder where a piece of work lives. The project switcher and file tree behave the same in every space. A bit declares `[scope] state = "project"` (default: its tabs and selection switch with the project) or `"space"` (its state stays the same across projects, as for a chat overlay). Either kind can read the active project and save into it.
- **Consequences:** one model for all kinds of work; no special case for project-less spaces; the same folder may be open in two spaces, each with its own state ([Fields](../01%20-%20Foundations/10%20-%20Fields.md), [Projects and Events](../01%20-%20Foundations/04%20-%20Projects%20and%20Events.md)).

### ADR-25 Stay light: install one target, fetch big tools on demand, keep a few bits live (Accepted 2026-11-26)
- **Context:** bits can be large (sidecar binaries for several OSes, language servers) and a user may have many bits and spaces. The host's Rust core is small; the webview, bit views and external tools are the real costs.
- **Decision:**
  - **Storage:** the installer keeps only this machine's sidecar binary; authors may publish per-target `.bit` files. Language servers, debug adapters and similar tools are downloaded on demand into Lathe's own tool cache, separate from other apps' tool folders, never bundled. One previous version of each bit is kept for rollback; caches are capped; a Storage page shows usage.
  - **Memory:** only the active space runs; bits start lazily; the focused bit always stays live, and other recently used bits stay live within a **live memory budget** (default the smaller of 600 MB or 15% of RAM); over it, the least recently used are **frozen** (state saved, iframe unloaded) through `saveState` / `restoreState`; only the active project's views are live; idle sidecars stop after 5 minutes unless they declare `keepAlive`. A view whose state can't be saved is never frozen. Bits **declare expected memory per part**; the host frees room before opening a bit and trusts measured use over the declaration.
  - **Budgets** (installer, cold start, memory per view and sidecar) are checked in L1 and on every release; a failed budget reopens the decision behind it.
- **Consequences:** two new hooks and a `keepAlive` flag in the API; spaces and installed-but-unused bits cost no memory; the cost of cross-origin iframes (ADR-18) is the first thing L1 measures ([Performance](../01%20-%20Foundations/11%20-%20Performance.md)).

### ADR-26 No VS Code extensions; Code starts light and grows through language packs (Accepted 2026-11-26)
- **Context:** the author asked whether Code could run VS Code extensions, for Flutter and Kotlin tooling. The author codes mostly through agents and uses Lathe mainly to review with Graft.
- **Options:** a VS Code extension host (Node.js plus the whole `vscode` API, Open VSX as the source), or **language packs** that start language servers (LSP) and debug adapters (DAP) directly.
- **Decision:**
  - VS Code extension compatibility stays a **non-goal**: it's a second platform to build, needs a bundled Node.js (against ADR-22), meets Marketplace and licensing limits, and costs VS Code-sized memory. A third party may build an extension host as its own bit.
  - **Language packs** give languages to Code: how to start the language server and debugger, plus a few language-specific features. Flutter / Dart first.
  - **Code starts light:** L4 ships `editor`, `terminal` and `git-gutter`. `lsp`, `run-debug`, `tests` and language packs come later.
- **Consequences:** Code stays small while Graft carries the main use; Kotlin support stays limited ([Tend](../02%20-%20Sprouts/02%20-%20Tend.md)).

### ADR-27 A Devices bit for simulators, emulators and phone mirroring (Proposed)
- **Context:** Android Studio and Claude Desktop show running devices inside the app. For mobile work, the author wants the same in Lathe.
- **Decision:** a first-party Devices bit (MPL-2.0) with parts: `android-emulator` (the emulator's gRPC interface), `android-mirror` (the scrcpy approach over `adb`), `ios-simulator` (macOS only; `simctl` plus screen capture and an input helper), `ios-mirror` (view only, later), `logs`, `capture`. The screen reaches the view as H.264 decoded with WebCodecs. It provides a `devices` interface to other bits (Code's Flutter pack picks devices through it).
- **Consequences:** parts can be limited to an OS (`os` in the manifest); emulators and simulators run outside Lathe and are shown as external memory; iOS simulator input depends on private Apple frameworks and is the riskiest part ([Greenhouse](../02%20-%20Sprouts/04%20-%20Greenhouse.md)).

### ADR-28 One local MCP server in the host; bits contribute tools (Accepted 2026-11-26)
- **Context:** the author wants agents to use Devices (screenshots, taps), and Graft already plans an MCP server. One server per bit would mean one config line, one process and one permission story per bit.
- **Decision:** the host runs a single local MCP server, reached by agents through `lathe mcp` (stdio) over a local socket with a per-user token. Bits contribute tools in their manifest (`contributes.mcpTools`), each tied to a part and marked `read` or `act`. `read` tools are allowed once an agent is connected; `act` tools ask the first time per session. Agents and tools are allowed per space; every call is logged and goes through the permission broker.
- **Consequences:** one config line for all bits; Graft's MCP tools move into the Graft bit as contributions; tool results are marked as untrusted content ([Agents and MCP](../01%20-%20Foundations/12%20-%20Agents%20and%20MCP.md)).

### ADR-29 iOS simulator in layers: public tools to manage, a separate private-framework helper to control (Accepted 2026-11-26)
- **Context:** Apple's public `simctl` can manage and screenshot simulators but can't send input. Taps need Xcode's private frameworks, WebDriverAgent, or clicking the Simulator window.
- **Decision:**
  - **Manage** with `simctl`; **show** with SimulatorKit frames, falling back to ScreenCaptureKit window capture.
  - **Control** through `lathe-sim-helper`, a separate process using the private CoreSimulator and SimulatorKit frameworks from the user's Xcode; WebDriverAgent is the fallback; **view-only** is the last resort.
  - The helper checks the Xcode version and degrades instead of failing; it's updated with each major Xcode release.
  - Clicking the Simulator window through accessibility events is not used.
- **Consequences:** simulators always open and display; input can lag behind a new Xcode until the helper is updated; Lathe never ships Apple's frameworks ([Greenhouse](../02%20-%20Sprouts/04%20-%20Greenhouse.md)).

### ADR-30 Plugin model details: TOML manifests, author-owned parts, interfaces instead of bit dependencies (Accepted 2026-11-26)
- **Decision:**
  - The manifest is **TOML**.
  - **Parts belong to the bit's author.** Others extend a bit by implementing an interface it publishes (a Flutter language pack implements `srctool.code/language@1`).
  - A bit never depends on another bit by name. It declares `requires` and `recommends` **interfaces**; the installer suggests bits that provide them.
  - The host defines the core interfaces (`scm`, `hosting`, `devices`, `testFramework`). Bits may **publish** their own, namespaced by bit id and versioned, with a JSON schema.
- **Consequences:** bits stay replaceable; language packs are small separate bits ([Plugin Model](../01%20-%20Foundations/03%20-%20Plugin%20Model.md), [Projects and Events](../01%20-%20Foundations/04%20-%20Projects%20and%20Events.md)).

### ADR-31 Trust and distribution details (Accepted 2026-11-26)
- **Decision:**
  - **One-click install:** `lathe://install?url=…` links, HTTPS only, always through the normal installer.
  - **Update checks** on by default for bits that declare a release source; notify only, never install without asking.
  - **Listings** open to anyone by pull request; automated checks for schema, branding, link and signature; srctool merges.
  - **Run-time grants** offer Allow once, Allow for this session, Always allow.
  - **OS sandboxing of sidecars** after 1.0, macOS first.
  - **Agents:** local only in 1.0; Lathe as an MCP client after 1.0.
- **Consequences:** see [Distribution](../01%20-%20Foundations/09%20-%20Distribution.md), [Security and Permissions](../01%20-%20Foundations/05%20-%20Security%20and%20Permissions.md), [Agents and MCP](../01%20-%20Foundations/12%20-%20Agents%20and%20MCP.md).

### ADR-32 Tooling and first-party bit details (Accepted 2026-11-26)
- **Decision:**
  - **Biome** for linting and formatting.
  - One **TypeScript sidecar SDK** for Node and Bun; `bun build --compile` recommended for single binaries.
  - The **fake host** ships to authors as `lathe-bit dev --browser`.
  - Code embeds **CodeMirror 6**; `tests` stays a part of Code.
  - The API tester saves requests as **`.http`** files and environments as TOML; network access is approved **once per host per project**, `localhost` always allowed.
- **Consequences:** see [Tech Stack](../01%20-%20Foundations/08%20-%20Tech%20Stack.md), [Tend](../02%20-%20Sprouts/02%20-%20Tend.md), [Pollen](../02%20-%20Sprouts/03%20-%20Pollen.md).

### ADR-33 UI details: "Bits" in the UI, Move to New Window (Accepted 2026-11-26; its UI word changed by ADR-47)
- **Decision:**
  - The UI says **"Bits"** everywhere, matching `.bit`, `lathe-bit` and the lathe metaphor. The welcome tab explains once: "Bits are plugins: small apps you install into Lathe."
  - A project's `▾` menu offers **Move to New Window**: a second window in the same space with that project.
- **Consequences:** see [Glossary](../01%20-%20Foundations/06%20-%20Glossary.md), [Container](../01%20-%20Foundations/07%20-%20Container.md).

### ADR-34 One repository per first-party bit (Accepted 2026-11-26; the Graft bit's repository changed by ADR-41)
- **Context:** first-party bits differ in license (MPL-2.0, the Graft bit GPL-3.0), release on their own GitHub Releases (the source for update checks and website downloads, ADR-19), and are meant to be forked (ADR-20).
- **Decision:** each first-party bit and language pack lives in its own repository: `srctool/lathe-graft`, `srctool/lathe-code`, `srctool/lathe-api`, `srctool/lathe-devices`, `srctool/lathe-code-flutter`… The host, protocol, SDKs, `lathe-bit` CLI and sample bits stay in `srctool/lathe`.
- **Consequences:** a bit depends on a published SDK version, not on `srctool/lathe`'s main branch; each repo has its own CI, `TRADEMARKS.md`, license and release; a fork is one repo ([Open Source](03%20-%20Open%20Source.md)).

### ADR-35 Three levels: bits, parts and extensions (Accepted 2026-11-26)
- **Context:** "bit" covered both mini apps (Code, Graft) and add-ons to one of them (the Flutter support for Code). The add-on felt like a classic plugin and the apps didn't, so one word hid the difference.
- **Options:** keep "Bits" for mini apps and call add-ons **Extensions**; rename to "Tools" and "Bits" (the real lathe's tool holders and cutting bits); plain "Apps" and "Extensions".
- **Decision:**
  - **Bits** are mini apps with a dock icon and a workbench (ADR-33 stands).
  - **Parts** are a bit's built-in pieces, from its author (ADR-12, ADR-30).
  - **Extensions** add to one bit, from anyone. They're `.bit` files with `kind = "extension"` and `extends = "<interface>"`, shown inside their bit ("Code → Extensions"), never in the dock. A bit accepts extensions by publishing an interface.
  - **Language packs** (ADR-26, ADR-30, ADR-34) are renamed **language extensions**.
- **Consequences:** one file format and installer for both; the manifest gains `kind`; the UI gains an Extensions list in each bit's settings ([Plugin Model](../01%20-%20Foundations/03%20-%20Plugin%20Model.md)).

### ADR-36 First start is onboarding in an empty container (Accepted 2026-11-26)
- **Context:** the container has nothing to show before a space and bits exist. A plain welcome tab left the user to work out the order themselves.
- **Decision:** first start is a five-step guided setup inside the window: welcome, set up a space (**Blank**, or **Create your own space** with name, icon and color), add bits (dropped files, Browse…, or the bits website; skippable), review and install (parts and permissions per bit), open a project (optional). Dropping a `.lathe-space` file on the welcome step jumps to review. **New Space…** reuses the flow from step 2. The dock, file tree and project switcher appear only when onboarding ends.
- **Nothing is built in:** Lathe ships no starter kits and no bits, srctool's included. Kits and bits come from the website or the user's own files.
- **Consequences:** the installer stays small and neutral about kinds of work; onboarding works offline with dropped files ([Container](../01%20-%20Foundations/07%20-%20Container.md)).

### ADR-37 Look: Camouflage's Material skin in Atom One colors, at Lathe's own compact sizes (Accepted 2026-11-26; supersedes ADR-17)
- **Context:** after seeing mockups, the author prefers Material over Fluent. Material's defaults are built for touch (40 px buttons, 56 px fields and rows), so a desktop workspace needs smaller sizes. Camouflage allows that: skins draw every size from the resolved **component theme**, which merges the app's overrides over the skin's defaults (on the web, `--camo-<component>-<field>` variables).
- **Decision:**
  - **Skin:** Camouflage's **Material** skin (`skin-material`): Material 3 structure, the Paper surface, Ripple feedback, the 3 px focus ring, Material's shape scale.
  - **Colors:** Atom **One Dark** and **One Light** as explicit color roles, not generated from a seed:

    | Role | One Dark |
    |---|---|
    | `surface` | `#282c34` |
    | `surfaceContainerLowest` / `Low` | `#1e2127` / `#21252b` |
    | `surfaceContainerHigh` | `#2c313a` |
    | `outline` / `outlineVariant` | `#3e4451` / `#181a1f` |
    | `onSurface` / `onSurfaceVariant` | `#d7dae0` / `#abb2bf` |
    | `primary` / `onPrimary` | `#61afef` / `#1e2127` |
    | `tertiary` | `#c678dd` |
    | `error` | `#e06c75` |

    One Light follows the same mapping. Values failing WCAG 2.2 AA for text get a step of the same hue, pinned by the theme validator.
  - **Lathe's component themes** (the **Compact** density, default):

    | Component | Material default | Lathe Compact |
    |---|---|---|
    | Button | 40, full shape | **32**, full shape; 28 in toolbars |
    | Icon button | 40 container | **28** container, 18 icon (a flagged `SmallTarget`, touch area kept) |
    | Text field | 56, outlined, floating label | **32**, outlined, `extraSmall` corners, label above |
    | List and tree rows | 56 | **24** (file tree, Changes), 32 in menus and pickers |
    | Tabs | 48 | **32**, primary underline |
    | Title bar | 64 (top app bar) | **36**, holds the space menu and project chips |
    | Chips | 32 | **24** (project chips, tags) |
    | Menus | 48 items, `extraSmall` | **32** items |
    | Dialogs | `extraLarge` (28) corners | **16** corners, 24 padding |
    | Dock icons | | **30** container, 18 icon, `small` corners |
    | Status bar | | **22** |
  - **Comfortable** density restores Material's own sizes. Density is chosen **per space**, so a space used on a touch screen or for streaming can be roomier.
  - **Fonts:** the platform font (SF Pro, Segoe UI Variable, Inter on Linux), Material's type scale one step smaller in Compact. Code and diffs: JetBrains Mono.
  - **Icons:** Material Symbols (Apache-2.0), outlined; space icons are a fixed set from them.
  - **Behavior:** JetBrains-style, unchanged: tool windows, Search Everywhere, speed search, keyboard-first popups.
  - **Bits** get all of this through the `--camo-*` values the host passes into each frame, component themes included.
- **Consequences:** Lathe needs Camouflage Web's Material skin package; the compact sizes live in one component-theme file in the shell; the Graft bit still looks different from the Kotlin Graft app (Carbon).

### ADR-38 Theme reach: srctool's bits follow Lathe's look by rule, other bits by choice (Accepted 2026-11-26)
- **Context:** a bit's views run in its own iframe, so the host can't restyle them. srctool's bits match Lathe because ADR-3 says they're built on Camouflage; a third party may use any stack and its own style.
- **Decision:**
  - **srctool's bits** are built on Camouflage Web and follow the space's theme and density.
  - **Every bit** receives the space's `--camo-*` values in its frame (colors, type, component sizes) and updates on change. Camouflage-based bits follow them automatically.
  - **Bits on other stacks** may opt in by reading the variables or loading `@srctool/lathe-bit/base.css`, which maps plain HTML elements to them. Their own style is allowed.
  - **Host chrome is always Lathe's:** title bar, space menu, project chips, dock, file tree, installer, permission prompts, and notifications and dialogs requested through the `ui` API.
- **Consequences:** the window reads as one product while bits stay free; the bit authoring docs show both paths ([Plugin Model](../01%20-%20Foundations/03%20-%20Plugin%20Model.md)).

### ADR-39 The API tester works like Postman and Bruno, in Lathe's look (Accepted 2026-11-26)
- **Context:** the author wants the API tester to feel familiar to Postman and Bruno users.
- **Decision:** follow their shared layout and functions: environment picker and collection tree on the side (replacing the file tree), request tabs, a method and URL bar with Send, Params, Headers, Body, Auth, Vars and Settings tabs, key-value tables, and a response pane with a status badge, time, size, Body, Headers, Cookies and Timeline. Requests are plain files in the project, as in Bruno. Drawn with Camouflage in One Dark (ADR-38), with One Dark method colors; neither product's own design or branding is copied.
- **Consequences:** parts `requests` (required), `environments`, `import`; tests, scripts, a runner and more protocols later ([Pollen](../02%20-%20Sprouts/03%20-%20Pollen.md)).

### ADR-40 The Graft bit is full Graft (Accepted 2026-11-26; its Lathe 1.0 target changed by ADR-43)
- **Context:** the author wants the whole of Graft inside Lathe, not only the review slice. Graft itself is still being designed and built.
- **Decision:** the Graft bit aims at feature parity with Graft, built in Graft's milestone order: the L3 review slice first, then G1–G8 by Lathe 1.0, then G9–G10. Graft's design notes are its spec and it follows their changes. Inside Lathe, Graft's toolbar is the first row of its workbench, project chips replace repo tabs, the left panel replaces the file tree, and status items go into Lathe's status bar.
- **Consequences:** the Graft bit is the largest srctool bit; Lathe 1.0 waits for its G1–G8 parity (supersedes the G6 target written in the Roadmap) ([Graft](../02%20-%20Sprouts/01%20-%20Graft.md)).

### ADR-41 Stop Kotlin Graft at G2; `srctool/graft` becomes the Graft bit (Accepted 2026-11-26; supersedes ADR-4)
- **Context:** discussed in the "Graft app vs lathe project" chat. Lathe grew out of Graft as the author's idea of the tools he needs widened. He reviews agents' work on GitHub, so nothing waits on a Kotlin client; what he wants is to open a project and do everything in it, which is Lathe. Building Graft twice (Kotlin, then Rust and web) would be the most expensive line in either plan. Kotlin Graft is at G2: the G1 read-only browser is built and the working copy is in progress.
- **Decision:**
  - **Kotlin Graft stops** at a clean point in G2: unfinished work committed or shelved, and what G2 learned that the notes don't say yet written down.
  - **It's frozen as the reference** for the bit: tagged (for example `kotlin-final`) and kept on an archive branch, so history stays readable.
  - **`srctool/graft` becomes the Graft bit's repository**, with the bit on `main`. It replaces the `srctool/lathe-graft` name from ADR-34. The license stays GPL-3.0-or-later.
  - **Graft's design notes stay the spec** for the bit's features (ADR-40). Its Kotlin-only notes (stack, Gradle layout, module wiring, Compose UI) no longer apply.
  - **The Kotlin app proves the design:** its fixture repos, run through the Kotlin parsers once, give the expected output the Rust parsers are tested against. Its known bugs and fixes become test cases.
- **Consequences:** Lathe L3's "design proven in the Kotlin app" prerequisite is met for G1–G2; the graph-speed check moves from Graft's G0 to a Lathe spike (a large graph in a webview); Sinew and Camouflage Kotlin lose their first app; the repo changes themselves (tag, archive branch, new `main`, issue clean-up) are build-chat work ([Graft](../02%20-%20Sprouts/01%20-%20Graft.md)).

### ADR-42 The Graft bit's first slice is the everyday loop (Accepted 2026-11-26)
- **Context:** L3 was framed as "review agents' changes", but the author reviews agents' work in GitHub pull requests. What he wants from Lathe is to open a project and do the daily Git work in it.
- **Decision:** the first Graft slice (L3) is the everyday loop: see changes and diffs (with submodules), stage by file, hunk and line, commit and amend with guards, push and pull, switch and create branches, and a read-only graph with commit details. It matches what Kotlin Graft's G1–G2 already cover, so the reference and the first slice line up. PR review moves later.
- **Consequences:** L3's done-when becomes a week of everyday Git work in Lathe without the terminal; the L3 plugin API needs `process`, `fs`, projects, events, views and the branch popup's contribution ([Graft](../02%20-%20Sprouts/01%20-%20Graft.md)).

### ADR-43 Lathe 1.0 doesn't wait for full Graft parity (Accepted 2026-11-26; amends ADR-40's timing)
- **Context:** ADR-40 made Lathe 1.0 wait for the Graft bit to match Graft 1.0 (G1–G8). Much of that (shelves, changelists, stacks, profiles, SSH management, bisect) is beyond the author's everyday use, and it would decide when Lathe ships.
- **Decision:** Lathe 1.0 ships with the Graft bit's **everyday loop** (ADR-42). The rest of Graft's features still come, as Graft bit releases in Graft's milestone order, after Lathe 1.0. Full parity stays the goal (ADR-40), not a gate.
- **Consequences:** Lathe's release date depends on the host, the plugin API and the first bits, not on the largest bit; the Graft bit releases on its own schedule from `srctool/graft` ([Graft](../02%20-%20Sprouts/01%20-%20Graft.md)).

### ADR-44 Build the host and first-party bits in parallel (Accepted 2026-11-26)
- **Context:** the author plans to work on Lathe, Graft, Code, the API tester and Devices at the same time, not one after another.
- **Decision:** each runs as its own track in its own repository (ADR-34). The plugin contract (`lathe-protocol`, the SDKs and the fake host) is published first as tool post v0, so every track builds against it. Bits build their Rust cores as libraries and their views against the fake host until they join Lathe at their integration milestone (L3 to L6). Contract changes land first, with a version bump.
- **Consequences:** L3 to L6 become integration points; the fake host and the contract's changelog become critical shared tools; the risk is API churn hitting several tracks, managed by versioning ([Roadmap](01%20-%20Roadmap.md)).

### ADR-45 First-party bits get their own names (Accepted 2026-11-26)
- **Context:** Graft has its own name; "Code", "API tester" and "Devices" are only descriptions, and `lathe-` prefixed repos would tie every bit's identity to the host.
- **Decision:** each srctool bit has its **own product name**, like Graft: its repository is `srctool/<name>`, its id `srctool.<name>`, and its name and icon are srctool marks (ADR-20). "Code", "API tester" and "Devices" stay as descriptions of what each one is. Names go through the same checks as Lathe's (registries, trademark). Language extensions follow their bit's name (for example `<code-name>-flutter`).
- **Consequences:** the repo table and examples use placeholders until the names are chosen ([Open Source](03%20-%20Open%20Source.md), [Naming](04%20-%20Naming.md)).

### ADR-46 Names: Burin, Caliper, Jig (Accepted 2026-11-26, working names; superseded by ADR-47)
- **Context:** ADR-45 gives each first-party bit its own name. The author chose the workshop set, which matches Lathe's metaphor.
- **Decision:** **Burin** is the Code bit (`srctool/burin`, `srctool.burin`), **Caliper** the API tester (`srctool/caliper`, `srctool.caliper`), **Jig** the Devices bit (`srctool/jig`, `srctool.jig`). Language extensions take Burin's name (`srctool/burin-flutter`, interface `srctool.burin/language@1`). They're working names until the registry and trademark checks pass ([Naming](04%20-%20Naming.md)).
- **Consequences:** ids, repos and examples across the notes use the new names; the notes keep their descriptive file names (Code Bit, API Tester Bit, Devices Bit) so links stay stable.

### ADR-47 Rename to the garden: Croft, sprouts, fields, Tend, Pollen, Greenhouse (Accepted 2026-11-26; supersedes ADR-1 and ADR-46, changes ADR-33's word)
- **Context:** Graft's name comes from gardening. The author wants the whole family to follow it, with the host pictured as farmland, instead of mixing a workshop set (Lathe, Burin, Caliper, Jig) with a garden name.
- **Decision:**

  | Was | Now |
  |---|---|
  | Lathe (host), `srctool/lathe` | **Croft**, `srctool/croft` |
  | bits, `.bit`, `bit.toml`, "Bits" in the UI | **sprouts**, `.sprout`, `sprout.toml`, "Sprouts" in the UI |
  | spaces, `.lathe-space` | **fields**, `.croft-field` |
  | tool post | plugin API |
  | `lathe-protocol`, `lathe-host`, `@srctool/lathe-bit`, `srctool-lathe-bit`, the `lathe-bit` CLI | `croft-protocol`, `croft-host`, `@srctool/sprout`, `srctool-sprout`, the `sprout` CLI |
  | `lathe-bit://` frames, `lathe://install`, `lathe mcp` | `sprout://`, `croft://install`, `croft mcp` |
  | Burin (code), `srctool.burin` | **Tend**, `srctool/tend`, `srctool.tend` |
  | Caliper (API testing) | **Pollen**, `srctool/pollen`, `srctool.pollen` |
  | Jig (devices), `lathe-sim-helper` | **Greenhouse**, `srctool/greenhouse`, `greenhouse-sim-helper` |
  | Graft | **Graft**, unchanged |

  In the farm metaphor, a field holds plots: each open project is a plot. "Seeds" was considered for plugins and dropped, since developers use "seed" for seed data.
- **Consequences:** these notes moved to `projects/croft`, with the sprout notes renamed (Graft, Tend, Pollen, Greenhouse) and Spaces renamed Fields; older ADRs keep their wording; the name checks restart for Croft and the three new names ([Naming](04%20-%20Naming.md)); renaming the local `lathe` folder and the mockup's labels follows.

### ADR-48 Host screens as drawn in the mockup (Accepted 2026-11-26)
- **Context:** the host page of the mockup covers the whole host journey in 24 screens. Some behavior it shows wasn't in the notes yet.
- **Decision:** the [Host Screens](../01%20-%20Foundations/13%20-%20Host%20Screens.md) note lists every host screen with its spec. New behavior it adds:
  - **Settings** open as a tab in the main area (not a separate window), so they always belong to the window's field; focused tasks (Configure parts, installer, permission prompts, export) stay dialogs. Three groups: this field (Look, Keymap, Sprouts, Permissions), Croft (General, Storage, Memory, Agents, Updates, About), and each sprout's own settings.
  - **A Sprouts page** per field: installed sprouts with an on or off switch, parts, memory, updates, dev-mode reload, and sprouts only in other fields.
  - **Notifications:** toasts plus a notification center in the title bar; **dock badges** from sprouts or the host.
  - **The status bar's host side:** live sprouts and memory, background tasks, restarts.
  - **The command palette** with prefixes: `>` commands, none for files and symbols, `@` projects, `#` fields.
  - **Start actions:** sprouts add actions to onboarding's last step and the field-ready screen (Graft's Clone).
  - **Floating dock:** auto-hide after 2 seconds, `mod+shift+D` to show; a fuller dock menu.
  - **Field menu:** adds Import; field export makes sprout settings optional and never includes dev-mode sprouts.
  - **Crash recovery:** an inline panel per part with Restart, Show log and Turn the part off.
  - **Extensions** for an interface version the sprout doesn't provide install but don't start.
- **Consequences:** Container, Fields and Plugin Model describe these; L1's done-when can be checked screen by screen against Host Screens.


### ADR-49 Farmhand, the agent chat sprout, joins first (Accepted 2026-11-28)
- **Context:** the author works through Claude Code every day and keeps two setups, personal and work. Other tools already run the user's own Claude Code inside their window and keep the chats as normal Claude Code sessions, so a chat started there can be resumed in Claude Code later. A chat in Croft would be used every day while Croft itself is built, and it's thinner than Graft's everyday loop.
- **Decision:**
  - A new first-party sprout, **Farmhand** (`srctool/farmhand`, `srctool.farmhand`, MPL-2.0): a chat like the Claude desktop Code tab. Its Rust sidecar runs the user's installed `claude` in headless mode (`stream-json`, `--resume`). Chats are Claude Code's own session files, so they resume in Claude Code. Farmhand handles no sign-in ([Farmhand](../02%20-%20Sprouts/05%20-%20Farmhand.md)).
  - **Prompting only.** Farmhand shows the chat, the sessions and a session panel (environment, context, connectors, outputs). It shows no diffs: changes are looked at in Graft (a file's diff, or all of a chat's changes with Review in Graft); Tend opens a file only for a hand edit.
  - **Profiles** are Claude Code config folders (`CLAUDE_CONFIG_DIR`), switched from the session list, with a default per field.
  - **Claude Code only for 1.0.** Other agent CLIs may come later as adapters; no shared agent interface before 1.0.
  - Every session gets `croft mcp`, so the agent uses the tools of the field's sprouts (ADR-28).
  - **Farmhand joins at L3**, before Graft. Graft moves to L4, Tend to L5, Pollen to L6, Greenhouse to L7, the sprouts website to L8, and 1.0 to L9.
- **Consequences:** the Roadmap and the sprout notes use the new milestone numbers (older ADRs keep their wording). Graft is no longer the first sprout to prove the plugin API: Farmhand proves sidecars, permission prompts and the MCP server first, and Graft proves the heavy views after it. Spikes: whether the Claude desktop Code tab lists sessions started outside it, and the oldest Claude Code version with the flags Farmhand needs. Farmhand's listing must follow Anthropic's terms and not look like an Anthropic product.

### ADR-50 Hotkeys for sprouts and for switchers inside them (Accepted 2026-11-28)
- **Context:** the author wants keys to switch sprouts, and to switch things inside a sprout, such as Farmhand's personal and work profiles. Fixed manifest commands can't cover items that change at run time, and `mod+1…9` breaks when the dock order changes.
- **Decision:**
  - Every action is a command, and any command can get a key in **Settings › Keymap**, per field, stored as `keymap.toml` in the field on top of a preset (JetBrains, VS Code, Croft) ([Keymap](../01%20-%20Foundations/14%20-%20Keymap.md)).
  - Host commands to switch sprouts: by dock position (`mod+1…9`), **by name** (one Focus command per installed sprout, unbound), next and previous (`mod+alt+]`, `mod+alt+[`), last used (`mod+alt+;`).
  - A new contribution point, **switchers**: a sprout declares a list it switches between (Farmhand's profiles, Graft's identities, Pollen's environments). The host makes a picker, next and previous, and one **Switch to <item>** command per item, keyed by the item's id.
  - Each binding has a scope: anywhere, in this sprout, or a `when` condition. The user may widen a sprout's command to anywhere; it then focuses the sprout and runs. A sprout can't make its own keys global.
  - Conflicts are shown while recording; OS-reserved keys can't be set.
  - Not in 1.0: system-wide hotkeys (need an OS permission) and recording chords.
- **Consequences:** Plugin Model lists switchers; Farmhand declares a `profile` switcher; Host Screens adds Settings › Keymap (H25); fields export their keymap.

### ADR-51 The app menu follows the focused sprout (Accepted 2026-11-28)
- **Context:** Croft is a desktop app, and users expect a menu bar with every action and its key. Sprouts have their own actions, and which ones make sense depends on which sprout is focused.
- **Decision:**
  - The host owns the app menu: Croft (macOS), File, Edit, View, Go, Window, Help ([App Menu](../01%20-%20Foundations/15%20-%20App%20Menu.md)).
  - The **focused sprout** adds **one menu named after it** (after Go) and a section in File, Edit, View and Help. When focus changes, the host rebuilds the menu.
  - Menu items are commands, so they show the keys from the keymap (ADR-50); switchers show as submenus with the current item checked; `when` conditions grey items out.
  - A sprout can't remove or change the host's items, or add to Croft, Go or Window.
  - macOS uses the native menu bar (Tauri's menu API); Windows and Linux get a ≡ button in Croft's title bar, and `Alt` shows the menus as a row.
- **Consequences:** Plugin Model gets a `menus` contribution point; Host Screens adds the menu bar (H26) and the Windows and Linux menu (H27).

### ADR-52 Companion views: a sprout's view that stays beside other sprouts (Accepted 2026-11-28; which sprouts: ADR-53)
- **Context:** a running device is used while working in other sprouts: Tend runs the app, Farmhand's agent taps through it, Graft attaches screenshots to reviews. Showing it only when Greenhouse is focused means switching back and forth. An extension doesn't fit, because extensions add to one sprout (ADR-35), and Greenhouse needs its own parts, sidecar, permissions and memory budget.
- **Decision:**
  - A new contribution point, **companion views**: a sprout marks a view as a companion, and the user pins it. The host shows it in a **companion area** at the right edge of the window, outside every sprout's workbench, so it stays when focus moves to another sprout ([Container](../01%20-%20Foundations/07%20-%20Container.md)).
  - The companion can be docked, collapsed to a strip, or **popped out** into a small always-on-top window. Each project remembers whether it's pinned. Which sprouts it shows with is decided by integrations (ADR-53).
  - One companion at a time, with tabs if several are pinned. Open to every sprout, not only srctool's.
  - A pinned companion keeps its sprout live (it can't be frozen); it pauses when collapsed, hidden or minimized. It's still the sprout's sandboxed view with the sprout's permissions.
  - **Greenhouse's companion is the device mirror**, with one tab per running device like Android Studio's Running Devices window, and a toolbar. Its device tabs are a **switcher** (ADR-50), so each device can get a key. Greenhouse keeps its dock icon and workbench as the device manager, and keeps the `devices` provider other sprouts use.
- **Consequences:** Plugin Model lists companion views; Container gets the companion area; Greenhouse describes its companion; View › Companion joins the app menu (ADR-51); Host Screens adds the companion docked and popped out.

### ADR-53 Integrations between sprouts, shown only when both are there (Accepted 2026-11-28)
- **Context:** some settings only make sense for a pair of sprouts: Greenhouse's run targets in Tend, its device tools for Farmhand's agent, its screenshots in Graft's reviews, and whether the device companion shows beside each of them. With only one of the pair installed, those settings are noise.
- **Decision:**
  - An **integration** is a pair of sprouts joined by an interface: one `provides` it, the other `requires` or `recommends` it (ADR-30). It's **available** only when both are installed and turned on in this field.
  - Either sprout can declare **integration settings** for an interface (`[[contributes.integrations]]`). They appear on the sprout's **Integrations** settings page, one row per available partner, and only then. Removing or turning off the partner hides the row and keeps its values for when it comes back.
  - A row can turn the integration off for this field without uninstalling anything; the provider then treats that partner as absent.
  - A **companion shows with** the sprouts it has an available, turned-on integration with, plus the provider itself. That replaces picking sprouts by hand (ADR-52).
  - Greenhouse's integrations: Tend (devices as run targets, show the companion), Farmhand (device tools for the agent, `act` tools ask first or are allowed, show the companion), Graft (attach screenshots to review comments, show the companion).
- **Consequences:** Plugin Model gets an `integrations` contribution point; settings get an Integrations page per sprout (Host Screens H30); Farmhand and Graft add `recommends = ["devices"]`; Container's companion follows integrations.

### ADR-54 Two docks: workbench sprouts on the left, companions on the right (Accepted 2026-11-28)
- **Context:** more sprouts like Greenhouse are expected: things you keep beside your work (a device, a log tail, a timer) rather than switch to. Mixing them with workbench sprouts in one dock hides the difference: one icon takes over the window, the other opens a panel beside it.
- **Decision:**
  - The **left dock** holds sprouts with a **workbench**. Tapping one focuses it and it takes over the main area (unchanged, ADR-14).
  - A **companion rail** at the right edge holds one icon per **companion view** in this field. Tapping one opens or closes it in the companion area beside the focused sprout. One companion shows at a time; the rail replaces the tabs in the companion's header (ADR-52).
  - A sprout can have a workbench, a companion, or both. With both (Greenhouse) it has an icon in each: the left one opens its manager, the right one its device mirror. A sprout with only a companion has no left icon.
  - **Showing and hiding:** a companion opens on its own beside the sprouts it has an integration with (ADR-53) and closes beside others. Opening it from the rail beside any other sprout always works. **Keep open** in its menu leaves it open everywhere.
  - The rail shows only when at least one companion is installed. It stays at the right edge (it doesn't float), shows badges (a running device), and its icons can be reordered.
  - Each companion gets a Toggle <companion> command (ADR-50); `⌥⌘K` toggles the last one used.
- **Consequences:** Container describes both docks; the manifest marks a sprout's workbench and companions, and a sprout may have no workbench; Greenhouse has an icon in each dock.

### ADR-55 Bloom, the media sprout, built alongside and not gating the host (Accepted 2026-11-28)
- **Context:** a gallery for folders of images and videos (screenshots, design exports, captures) is useful in a development field and outside it. Every sprout lives in its own repository and is built at the same time as the host (ADR-34, ADR-44); what matters most is that the host works and is released.
- **Decision:**
  - A new first-party sprout, **Bloom** (`srctool/bloom`, `srctool.bloom`, MPL-2.0): opens any folder and shows every image and video, grouped by folder (sections in path order) and sorted by name (natural sort), as a **grid** or a **carousel**, and plays videos in the carousel ([Bloom](../02%20-%20Sprouts/06%20-%20Bloom.md)).
  - Viewing only: no editing. A Rust sidecar makes and caches thumbnails outside the project; the grid draws only what's on screen.
  - Integrations (ADR-53): opener for media files from any sprout; Greenhouse's captures; "Send to Farmhand"; Graft's image diffs later. A pin-one-image companion (ADR-54) comes later.
  - **No milestone of its own.** Bloom joins whenever it's ready, after plugin API v0 (L2). It never holds up a host milestone or the release.
- **Consequences:** the Roadmap lists Bloom as a parallel track; the sprouts' integration milestones are when each joins at the earliest, while host releases don't wait for any sprout beyond what L9 names.

### ADR-56 Bale, the archive sprout (Accepted 2026-11-29)
- **Context:** compressing and extracting come up in every kind of work, and so does looking inside an archive before deciding what to extract. It's useful both as a place to go and as an action on any file.
- **Decision:**
  - A new first-party sprout, **Bale** (`srctool/bale`, `srctool.bale`, MPL-2.0) ([Bale](../02%20-%20Sprouts/07%20-%20Bale.md)).
  - **A dock icon and a workbench**: Home (Compress…, Open or extract…, recent archives, jobs), one tab per open archive, and a New archive builder. The host's file tree stays visible so files can be dragged into a new archive.
  - **Archives open without extracting**: the list, a preview of one entry, opening one file in its usual sprout (extracted alone to a temporary folder), Extract All or Selected, Test.
  - **The file tree in any sprout** gets Compress…, Open, Extract Here and Extract to…; archives open in Bale on double-click.
  - Formats: ZIP, TAR (gz, zst, xz, bz2), 7z, single-file gz/zst/xz/bz2 both ways; RAR extract only. A Rust sidecar, nothing to install.
  - Safety: no writing outside the target (zip slip), no following symlinks out, a zip bomb warning, overwrites ask first.
  - **Archives can be changed** without extracting: add, remove, rename and move entries, saved as a new archive swapped in only when complete. Every format Bale can make; RAR stays read-only (Save as… a ZIP or 7z instead).
  - **Split archives** both ways: Bale makes ZIP, 7z and TAR sets by part size, and opens any part of a set, RAR's included.
  - Like Bloom (ADR-55): built alongside, joins whenever ready, gates nothing.
- **Consequences:** the Roadmap lists Bale as a parallel track; Bloom and Tend preview entries inside archives through integrations (ADR-53).

### ADR-57 Sprout actions in Finder and File Explorer (Accepted 2026-11-29)
- **Context:** compressing, extracting or opening media often starts in the OS file manager, not in Croft. Each OS has its own way to add right-click items, and none of them should be open to sprout code directly.
- **Decision:**
  - Sprouts declare **system actions** (`[[contributes.systemActions]]`): a title, a command, the files it matches, and whether it runs in the background or opens the window ([System Integration](../01%20-%20Foundations/16%20-%20System%20Integration.md)).
  - The **host** shows them in the file manager as **one Croft submenu**, listing only actions of installed, turned-on sprouts that fit the selection; plus **Open With › Croft** for file types sprouts open.
  - Per OS: a Finder Sync extension on macOS (Quick Actions as fallback); a shell extension with a sparse package identity on Windows 11, plus classic registry entries; Nautilus, Dolphin and Nemo integrations on Linux. One small signed helper owned by the host passes the action to Croft through `croft action`; no sprout code runs inside the file manager.
  - **Off until the user turns it on**, in Settings › General › System integration, with a switch per action, a field for system actions, and Remove. Background actions are jobs with a notification.
  - Lands with or right after 1.0, since it needs signed builds; Bale and Bloom are the first to use it.
- **Consequences:** Plugin Model lists system actions; Host Screens adds Settings › General › System integration (H31); Bale and Bloom declare their actions; the installer registers file types.

### ADR-58 Croft across devices: designed now, linked after 1.0 (Accepted 2026-11-29)
- **Context:** cases like developing on a VPS while testing on local devices, or playing a laptop's media on a phone, need Croft on several devices with a link between them. Sprout views already reach their sidecars only through the host, so a sidecar can run elsewhere, but only if nothing in the plugin API assumes it's local.
- **Decision:**
  - **Before 1.0:** the host is split into a **core** (broker, projects, sidecars, PTYs, files, MCP) and a **shell** (windows, views, menus), running in one process for now; resource addresses carry a device (`croft://<device>/<project>/<path>`, local implied); views never read OS paths themselves; every host call is async and cancellable; grants are recorded per device ([Devices and Remote](../01%20-%20Foundations/17%20-%20Devices%20and%20Remote.md)).
  - **After 1.0, in steps:** R1 a headless host (`croft serve`) and remote projects over **SSH**, with port forwarding; R2 pairing (QR or code) and peer-to-peer QUIC links with an encrypted relay fallback, no Croft account or server; R3 Croft on a phone (Tauri 2 mobile) with sprout views using sidecars on another device; R4 mobile parts and WebAssembly sidecars.
  - Every call is checked by the broker on the device where it runs.
  - **Words:** plain ones for this (devices, remote project, pair, link). Gardening names are only for the host and the sprouts; **fields** keep their name, since they're already in the UI and read plainly enough (2026-11-29).
- **Consequences:** Architecture describes core and shell; Plugin Model forbids local assumptions in views; the Roadmap gets R1–R4 after 1.0; MCP stays local in 1.0 (ADR-31).

### ADR-59 Farmhand's runs, builds and debugging happen in Tend (Accepted 2026-11-29)
- **Context:** when the agent builds, runs or reads logs through Claude Code's own shell, the output is hidden inside the chat and the process can't be watched, typed into or stopped by the user. Tend already has terminals and, later, run configurations and a debugger.
- **Decision:**
  - Tend contributes **MCP tools** (ADR-28) that run things **in Tend**: `tend_run` (a command in a new terminal tab), `tend_output` (read its output so far), `tend_input` (type into it, such as `r` for hot reload), `tend_stop`; with `run-debug`: `tend_run_config`, `tend_debug`, `tend_debug_state`, `tend_breakpoint`; with `lsp`: `tend_problems`. `act` tools ask first per session, or are allowed for the project.
  - With Tend on, Farmhand tells Claude Code (through `--append-system-prompt`) to use these tools for builds, runs, servers, tests and logs, so they show in Tend instead of the chat.
  - Tend shows each agent run as a **terminal tab marked with the chat's name**, with Stop and a note that you can type into it. A debug session the agent starts uses Tend's normal debug toolbar, shared by you and the agent.
  - Tend offers a **Terminal companion** (ADR-52): when the agent starts a run, it opens beside Farmhand on the companion rail, so you watch the output without leaving the chat.
  - **Mirror:** other commands Claude runs with its own shell are copied, after they finish, into one read-only "Farmhand · <chat>" tab in Tend, so nothing is invisible. Can be turned off.
  - Part of the Farmhand ↔ Tend integration (ADR-53): only when both are on. Without Tend, Farmhand works as before.
- **Consequences:** Tend lists its MCP tools, agent terminal tabs and the Terminal companion; Farmhand's integrations include "Run in Tend" and "Mirror commands"; terminal tools come with Tend's `terminal` part (L5), run and debug tools with `run-debug` (later).

### ADR-60 Phones and tablets connect to a device, pick a field, and use sprouts as tabs (Accepted 2026-11-29)
- **Context:** on a phone or tablet, Croft can't run sidecars (iOS) and has little room for the desktop's dock and workbench. It should feel familiar on mobile.
- **Decision:**
  - Croft mobile is a **client**: first **connect** to a paired device (laptop, desktop, VPS), then pick one of **that device's fields**, shown like Safari's profiles, then use the field's **sprouts as tabs**, shown like Safari's tab overview (phone) or tab bar (tablet).
  - Inside a sprout, a bottom bar like Safari's address bar shows **sprout · project**: tap to switch project, swipe to switch sprout, a tabs button returns to the overview.
  - Fields, sprouts, settings and secrets stay on the connected device; sidecars run there; the phone keeps only pairings and recent choices.
  - Sprouts without mobile parts show greyed with "Open on desktop".
  - Tablets add a sidebar (device, fields) and a split for a companion.
- **Consequences:** R3 in [Devices and Remote](../01%20-%20Foundations/17%20-%20Devices%20and%20Remote.md); manifests gain mobile parts and compact layouts; Host Screens H35–H38.

### ADR-61 The design trio: Petal, Bonsai and Trellis, sharing `croft-vector-ir` (Accepted 2026-11-29)
- **Context:** the author wants vector illustration, motion with state machines, and UI layout and prototyping inside Croft, both in a Design field and inside code repositories (draw an icon or animate a loader into `assets/` between edits in Tend).
- **Decision:**
  - Three first-party sprouts, each in its own repository (MPL-2.0): **Petal** (vector illustration), **Bonsai** (motion and state machines, compiled to `.bonsai` with runtimes for web, Flutter and Android published under Camouflage), **Trellis** (layout and prototyping with Camouflage tokens).
  - A fourth repository, **`croft-vector-ir`**, holds the shared, versioned geometry, paint and node schemas as a Rust crate and an npm package ([Shared Assets and Formats](../01%20-%20Foundations/18%20-%20Shared%20Assets%20and%20Formats.md)).
  - They work on the same project folder and reference each other's files; each provides a versioned interface (`srctool.petal/vector@1`, `srctool.bonsai/motion@1`) and MCP tools for agents.
  - Like Bloom and Bale: built alongside, join whenever ready, gate nothing.
  - They're Croft's own tools; they don't copy any existing product's look or file format.
- **Consequences:** doc sets in `projects/petal`, `projects/bonsai`, `projects/trellis`; a Design page in the mockup; Bonsai plays `.bonsai` on its own stage with the runtimes' engine, without a test app (Bonsai BN-5).

### ADR-62 Farmhand lives in the window, and runs as a workbench or a companion (Accepted 2026-11-29; changes ADR-49's per-field default)
- **Context:** switching fields stops sprouts enabled only in the old field (ADR-23), which would kill a running agent task. The author also wants the chat beside his work, like a chat panel next to the editor.
- **Decision:**
  - A new sprout scope, **`scope = "window"`**: the sprout belongs to the window, not to a field. It stays running and visible when the window switches fields. Farmhand is the first.
  - Farmhand has **two modes**: the full **workbench** (left dock) and a **companion** (right rail, beside Tend, Bonsai or any sprout). Switch with one button or `⌥⌘I`; the same chats in both.
  - **Agent profile and workspace are chosen separately:** each chat is pinned to an (agent profile, project folder) pair. Switching field or project doesn't move a running chat; it keeps its profile, folder and MCP tools.
  - **Isolation:** a chat can only reach its own project folder (Claude Code's working directory plus `--add-dir` only on request) and the MCP tools of sprouts enabled for that project's field. A Work chat never gets a Personal project's folder, and the other way round.
  - **Handoff:** "Hand off to…" sends files (for example a compiled `.bonsai`) and a short note from one chat to a chat with another profile and folder; the files are copied into the target project only after the user confirms where.
  - Field default profile stays (ADR-49) as the profile for **new** chats.
- **Consequences:** Plugin Model gets `scope = "window"`; Fields says window-scoped sprouts survive switches; Farmhand's docs gain the companion mode, pinning, isolation and handoff.

### ADR-63 Shared asset rules: lock file, atomic writes, versioned formats (Accepted 2026-11-29)
- **Context:** several sprouts and agents read and write the same files in a project, from separate repositories that update at different times.
- **Decision:** the host keeps `.croft/assets.lock` (asset UUID → path, kind, hash) up to date on renames even while sprouts are frozen; all writes are atomic (temp file then rename) and watchers are debounced; shared formats carry schema versions with round-trip of unknown fields and read-only opening of newer majors; `.bonsai` binaries use a section table so older runtimes skip what they don't know; `.croft/project.toml` says where exports go per project kind ([Shared Assets and Formats](../01%20-%20Foundations/18%20-%20Shared%20Assets%20and%20Formats.md)).
- **Consequences:** the host adds an asset service (L2 work); every design sprout and Farmhand's file tools go through it.

### ADR-64 Sidecar direct file access, a permission that becomes the sandbox rule (Accepted 2026-12-10)
- **Context:** a sidecar that walks and decodes thousands of project files (Bloom's thumbnails, srctool/croft#98) can't afford an `fs.read` round trip per file, and native decoders (RAW, HEIC) want paths. Views must never get OS paths (ADR-58), and sidecars aren't OS-sandboxed in 1.0 but will be after it, macOS first (ADR-31), and WebAssembly sidecars (R4) have no OS paths at all.
- **Options:** reuse `fs.read: project` and add a path lookup; return a `localPath` from `projects.roots` for sidecar callers; no paths, only bulk `fs` calls; a **separate permission** for direct access.
- **Decision:**
  - A new permission, **`fs.direct = ["project"]`**, shown on install as "its helper reads this project's files directly". It isn't implied by `fs.read`.
  - A new method **`fs.localPath(uri)` → `{ path }`**, for **sidecars only**: a view gets `-32000`. The path is on the sidecar's own device; a URI that names another device gets `-32004`. The broker checks `fs.direct` and logs the grant.
  - An untrusted project may be resolved (reading is allowed there); once sidecars are sandboxed, writing through a direct path also needs `fs.write`.
  - **After 1.0** the same grant becomes the sidecar's sandbox rule (the project root is let into its sandbox profile), and for WebAssembly sidecars the folder the host opens for them before they start. Sprouts don't change.
- **Consequences:** `croft-protocol` adds `fs.direct` to the manifest schema and `fs.localPath` to `fs`, with a changelog entry and a minor API bump (ADR-44); [Plugin API](../05%20-%20Host%20Development/03%20-%20Plugin%20API.md), [Security and Permissions](../01%20-%20Foundations/05%20-%20Security%20and%20Permissions.md), [Plugin Model](../01%20-%20Foundations/03%20-%20Plugin%20Model.md) and [Devices and Remote](../01%20-%20Foundations/17%20-%20Devices%20and%20Remote.md) say so. Bloom reads its folder through `fs.localPath` instead of an environment variable.

### ADR-65 One binary transport for streams: URLs on the sprout's own origin (Accepted 2026-12-10; superseded by ADR-70)
- **Context:** the `streams` namespace had `open`, `write` and `close` but no way for a view to receive data, and the real host's `fs.streamUrl` was sketched as `http://127.0.0.1:…`, which would bring a network origin into every view's CSP and loosen ADR-18 (srctool/croft#97, #106). Streams must also hold up at video rates (FR-49, L7) and across devices (ADR-58).
- **Options:** push events from the host; pull over RPC (`streams.read`); a fetch of a host URL. For the URL: loopback HTTP, a URL on the sprout's own `sprout://` origin, or `blob:`.
- **Decision:**
  - **One transport for binary data to views: URLs on the sprout's own origin.** `fs.streamUrl(uri)` returns `sprout://<id>/.croft/stream/<token>` with Range requests (206); a new **`streams.url(streamId)`** returns the same kind of URL for a sidecar's stream. The CSP's `'self'` already covers it, so **ADR-18 and the CSP stay as they are**.
  - Tokens are unguessable, tied to the sprout and to one resource, and expire; the broker checks permissions when the URL is issued.
  - **Backpressure end to end:** the view reads the response body as it arrives (the SDK wraps it as an async iterator); the host keeps a **bounded buffer per stream** (for example 1 MiB); when it's full, the reply to the sidecar's `streams.write` waits. Streams are one way in v0, sidecar to view.
  - Across devices the host proxies the bytes behind the same local URL.
  - The fake host may keep `blob:` behind the SDK's abstraction.
  - **Later:** a binary frame in the sidecar's stdio transport (its `Content-Length` framing allows one) replaces base64 chunks at video rates (L2-4 or L7).
  - **Not chosen:** loopback HTTP (a network origin in views, firewall prompts on Windows, breaks across devices); push events without credits (unbounded buffering); `blob:` in the real host (whole file in memory, no ranges).
- **Consequences:** Range playback of video through a custom scheme must be proven on WKWebView, WebView2 and WebKitGTK; that spike is **the first step of L2-4**. If it fails, the fallback is pull over RPC (`streams.read { streamId, maxBytes }` → `{ data, done }`) and a new decision, never loopback. `croft-protocol` adds `streams.url` and changes the description of `fs.streamUrl`'s result; [Plugin API](../05%20-%20Host%20Development/03%20-%20Plugin%20API.md), [Host Architecture](../05%20-%20Host%20Development/02%20-%20Architecture.md), [Tech Stack](../01%20-%20Foundations/08%20-%20Tech%20Stack.md) and [Work Breakdown](../05%20-%20Host%20Development/06%20-%20Work%20Breakdown.md) say so.

### ADR-66 A view calls its own sidecar through `sidecar.call` (Accepted 2026-12-10; extends ADR-5 and ADR-6)
- **Context:** plugin API v0 gave a view no way to send a request to its own sidecar and get a response back (parameters, result, error, cancel); the changelog said to use `events` meanwhile. Bloom fills the gap by declaring each sidecar method under `[[contributes.commands]]` and calling it with `commands.execute` (srctool/croft#96). But commands are user-facing: they get a title, a keybinding and a place in the palette, any sprout can run them by id with no broker rule, and their arguments are untyped `Json`.
- **Options:** keep `commands.execute` and add an `internal` flag that hides a command and limits it to its own sprout; a **new `sidecar.call` method** routed by the host to the caller's own sidecar; a direct channel (a `MessagePort` or stream pair) between view and sidecar.
- **Decision:**
  - A new namespace, **`sidecar`**, with one method: **`sidecar.call({ method, params? })` → `Json`**. A view sends it to the host; the host forwards it unchanged to the same sprout's sidecar, whose SDK hands it to the handler registered for `method`.
  - **No target:** the host takes the sprout from the view's origin (`sprout://<id>/`, ADR-18), so a view reaches only its own sidecar. The broker's one rule is "same sprout"; no manifest permission is needed, and every call can be logged (ADR-6).
  - **Lifecycle and errors:** a call activates a sleeping sidecar; a sprout without a sidecar, or whose part is off, gets `-32004`; the sidecar's own errors (`-32010…-32099`) come back unchanged; `$/cancelRequest` and `$/progress` pass through.
  - **Typing:** method names and payloads belong to the sprout; the SDKs give typed wrappers (`sidecar.call<M>()` in `@srctool/sprout`, handlers per method in `srctool-sprout`). The contract doesn't carry sprout schemas.
  - **One way:** view to sidecar. A sidecar pushes to its views with `events` (a sprout may have several views open), and binary data uses `streams` (ADR-65).
  - **`commands` are user-facing only:** a sprout doesn't declare private sidecar methods as commands.
  - **Not chosen:** the `internal` flag (two ideas on one mechanism, untyped, every private method declared as a command); a direct channel (gets around the broker and loses per-call cancel and logging).
- **Consequences:** `croft-protocol` adds `schema/api/sidecar.json` (`SidecarCallParams { method, params? }`), both SDKs and the fake host (which forwards to the sidecar endpoint), clarifies the `commands` description, and closes the v0 known gap with a changelog entry and a minor API bump (ADR-44); [Plugin API](../05%20-%20Host%20Development/03%20-%20Plugin%20API.md) says so. The real host routes it in L2-2. Bloom moves its transport from `commands.execute` to `sidecar.call`. The call goes through the host, so a remote sidecar (ADR-58) and a WebAssembly one (ADR-5) work the same.

### ADR-67 Resources: opening, handing off and OS actions (Accepted 2026-12-10; extends ADR-6, ADR-14 and ADR-31, amends ADR-57)
- **Context:** plugin API v0 had no way to reveal a file in Finder or File Explorer, open it in the default app, or offer Open With (srctool/croft#99), and no way to tell the sprout chosen as opener which resource to open (#103): `openers.open` asks the host, but nothing reaches the opener. Opening a file in its default app can run code (`.command`, `.app`, `.bat`, `.desktop`), so a sprout with `fs.write` and an unchecked "open" could get around the `process` rule. Files also arrive from outside the project (Finder, drops), and resources may name another device (ADR-58).
- **Options:** a new `system` namespace of OS calls; extending `fs` and `openers` only; a host-drawn resource menu. For hand-off: a host-to-sprout request, a command the opener declares (as `systemActions` do), or a host event.
- **Decision:**
  - **A click in host-drawn UI is the user's consent**, like an OS "Open" dialog. OS actions and hand-offs started from a host menu or picker need no extra permission.
  - **Resource menu:** `ui.resourceMenu({ uris, at: { x, y }, items })` → `{ chosen? }`. The host draws the menu in Croft's look with the sprout's own items, then one standard section, the same in every sprout: **Reveal in Finder** (Explorer, the file manager), **Open With ▸** (sprouts that open it, ranked, then **Default app**, then other apps from the OS), **Copy Path**. Standard items run in the host; the sprout learns only which of its own items was chosen.
  - **Calls without a menu:** `fs.reveal(uri)` needs only `fs.read` covering the URI. `openers.open(uri, { target, preferSprout? })` with `target` = `"sprout"` (default, as before), `"system"` (the default app) or `"ask"` (the host's Open With picker).
  - **A new permission, `system.open`**, gates `target: "system"`. It's flagged as wide on install and asks at run time with Allow once, for this session, always (ADR-31). Executable and script types always get an extra host confirmation, even with "always".
  - **Hand-off to the opener:** a host-to-sprout request **`openers.handle({ uris, openerId, viewId?, layoutId?, reason })`** → `{ handled }`, with `reason` = `"open"`, `"systemAction"` or `"drop"`. The host activates and focuses the sprout, applies the layout (ADR-68), holds the request until the sprout's `initialized`, and sends it to the view the opener names. On a timeout or `handled: false` it tries the next opener and shows a notice.
  - **Opener keys:** `[[contributes.openers]]` gains `view` (the view that receives it) and `access = "read" | "edit"`.
  - **One path:** the file tree, `openers.open`, Open With, files dropped on the window, Finder's **Open With › Croft** and system actions with `runs = "window"` all end in `openers.handle` (amends ADR-57).
  - **A hand-off grants access:** the receiving sprout gets access to exactly the handed URIs for the session: read, plus write when its opener declares `access = "edit"`. That is how files from outside the project open without wide `fs` permissions.
  - **Devices (ADR-58):** Reveal, the default app and other apps run in the shell, on the device the user is at. A resource on another device is opened from a temporary local copy, or returns `-32004` until remote projects exist (R1).
  - **Not chosen:** a `system` namespace (overlaps `openers`, and each sprout would draw its own file menu); a command per opener (untyped arguments, shows in the palette without a URI, unclear on cold start); a host event (no answer, lost before the view subscribes).
- **Consequences:** `croft-protocol` adds `ui.resourceMenu`, `fs.reveal`, the `target` option of `openers.open`, `openers.handle` (host to sprout), the opener keys `view` and `access`, and the `system.open` permission, with a changelog entry and a minor API bump (ADR-44). [Plugin API](../05%20-%20Host%20Development/03%20-%20Plugin%20API.md), [Security and Permissions](../01%20-%20Foundations/05%20-%20Security%20and%20Permissions.md), [Plugin Model](../01%20-%20Foundations/03%20-%20Plugin%20Model.md), [System Integration](../01%20-%20Foundations/16%20-%20System%20Integration.md) and [Work Breakdown](../05%20-%20Host%20Development/06%20-%20Work%20Breakdown.md) say so. Work: `fs.reveal` and `ui.resourceMenu` in L2-4, `system.open` in L2-3, openers and the hand-off grant in L2-5; the Finder routing with ADR-57's work at 1.0. The fake host gets `sprout dev --open <uri>` and a plain resource menu. Bloom uses the resource menu for Reveal, Open With and Open in default app, and handles `openers.handle` in its `viewer` view.

### ADR-68 Workbench layouts as a host-owned switcher (Accepted 2026-12-10; extends ADR-14, ADR-50 and ADR-51)
- **Context:** a sprout can declare several main-area views, but nothing shows one instead of another (srctool/croft#100). Bloom wants a grid and a carousel with a Grid/Carousel switch, keys and menu items; today it draws the carousel inside the grid's view.
- **Options:** `views.show(viewId)` for the sprout's own views; one main view per sprout, with switching left to the sprout; **named layouts declared in the manifest** that the host switches.
- **Decision:**
  - A sprout declares **layouts** under `[[contributes.workbench.layouts]]`: `id`, `title`, and the views in each area (Bloom: `grid` = `folders` beside `gallery`; `carousel` = `viewer`, full width). Layouts may carry compact variants for phones and tablets (ADR-60).
  - **The host owns switching.** Layouts become a **switcher** (ADR-50): a picker, next and previous, one bindable **Switch to <layout>** command each, checked items in the sprout's menu (ADR-51). The current layout is remembered per project and restored after a freeze.
  - **API:** `workbench.setLayout({ layoutId, params? })` → `null`, for the sprout's own layouts only; `workbench.current()` → `{ layoutId }`; the event `workbench.layoutChanged { layoutId, params? }` to the sprout. `params` gives the newly shown view its context (Bloom: the selected item), without an extra round of events.
  - Views keep `lifecycle` `shown` and `hidden`; a view the current layout doesn't show follows the freeze rules, so an extra view costs little.
  - **No permission:** a sprout changes only its own layouts.
  - **Not chosen:** `views.show` (no keys, menus or restore for free, and every sprout builds its own switch); one view per sprout (every sprout reinvents routing, and compact layouts have nothing to hang on).
- **Consequences:** `croft-protocol` adds `schema/api/workbench.json` and `contributes.workbench.layouts` to the manifest schema, with a changelog entry and a minor API bump (ADR-44). [Plugin API](../05%20-%20Host%20Development/03%20-%20Plugin%20API.md), [Plugin Model](../01%20-%20Foundations/03%20-%20Plugin%20Model.md) and [Work Breakdown](../05%20-%20Host%20Development/06%20-%20Work%20Breakdown.md) (new row L2-12) say so. Bloom declares `grid` and `carousel`, and its `bloom.grid` and `bloom.carousel` commands become the host's layout commands; until L2 it keeps the carousel inside the grid view.

### ADR-69 Per-OS budgets: Linux memory counted as private memory, macOS cold start gated on real hardware (Accepted 2026-12-11)
- **Context:** ADR-25 checks the budgets in L1, and a failed budget reopens the decision behind it. Two failed on CI. On Linux (xvfb, software rendering, no GPU) WebKitGTK's `WebKitWebProcess` alone holds about 201 MB of private memory, and Croft with no sprouts measured 275.4 MB private in two runs (PSS 388 MB), against a 150 MB budget. macOS cold start on shared CI runners is bimodal: 382–817 ms in some runs, 2.4–3.4 s in others, against 1 s.
- **Options:** change the design (another webview on Linux, or fewer webview processes); keep one figure for every OS and live with a red check; **per-OS budgets with a stated counting basis, and a real-hardware gate for cold start**.
- **Decision:**
  - **Memory with no sprouts (NFR-4):** Linux under **350 MB**; macOS and Windows stay under **150 MB**. Memory is counted as **private memory** (Private_Clean + Private_Dirty, or the OS's equivalent) summed over Croft and its webview child processes, so memory shared with the rest of the system isn't counted.
  - **Cold start (NFR-2):** still under 1 s. On macOS the figure measured on CI runners is **informational**; the gate is a measurement on real hardware before each release.
  - **Revisit** when Linux is measured on real hardware with a GPU; if it comes in well under 350 MB, the Linux budget comes down.
- **Consequences:** [Requirements](../05%20-%20Host%20Development/01%20-%20Requirements.md) (NFR-2, NFR-4) and [Performance](../01%20-%20Foundations/11%20-%20Performance.md) say so; the L1 budget checks report private memory per OS and mark the macOS CI cold start as informational; the release checklist gains the real-hardware cold-start measurement. ADR-18 and ADR-25 stand.

### ADR-70 Streams to views: pulled over RPC; file media keeps Range URLs where the webview plays them (Accepted 2026-12-18; supersedes ADR-65)
- **Context:** the spike ADR-65 asked for (L2-4a, srctool/croft#128) showed that a `<video>` plays and seeks a `sprout://…/.croft/stream/<token>` URL with Range requests on WKWebView and WebView2, but not on WebKitGTK. The follow-up (srctool/croft#130) pulled the bytes over RPC instead: they played and seeked on all three webviews, from a `blob:` URL and through Media Source. `blob:` needs the whole file in the view's memory, and Media Source needs fragmented media.
- **Options:** keep Range URLs where they work and pull on Linux; pull on every OS and drop Range (one path, but no OS could then seek a large ordinary MP4). Loopback HTTP stays ruled out.
- **Decision:**
  - **Sidecar streams are pulled, on every OS:** `streams.read { streamId, maxBytes }` → `{ data, done }`, with `data` in base64. The reply waits until there is data. The host keeps a **bounded buffer per stream** (for example 1 MiB), and when it's full the reply to the sidecar's `streams.write` waits. Streams are one way in v0, sidecar to view. `streams.url` isn't added.
  - **File media keeps Range URLs:** `fs.streamUrl(uri)` returns `sprout://<id>/.croft/stream/<token>` with Range requests (206). Tokens are unguessable, tied to the sprout and to one resource, and expire; the broker checks permissions when the URL is issued.
  - **On Linux** a media element can't load that URL, so the SDK's media helper pulls the file instead: a `blob:` URL up to a size limit, Media Source for fragmented media, and for anything else an error that says why. A large ordinary MP4 therefore **can't be played with seeking on Linux**.
  - **Media Source attach:** the helper tries a `blob:` URL, then `video.srcObject` (WebKit refuses the URL from the sandboxed frame).
  - **ADR-18 and the CSP stay as they are.** A view reads a stream URL only through an element (`connect-src 'none'`), and reads stream bytes through `streams.read`.
  - Across devices the host proxies the bytes behind the same URL and the same method.
  - The fake host may keep `blob:` behind the SDK's abstraction.
  - **Later:** a binary frame in the sidecar's stdio transport (its `Content-Length` framing allows one) replaces base64 chunks at video rates (L2-4 or L7).
- **Open, settled in L2-4c:** how a view pulls a *file* (a stream opened on a URI, read from an offset), designed in `croft-protocol` before use (ADR-44); the `blob:` size limit, to be measured. Not tested by the spikes: a file too large for memory, sound, MKV and WebM, and finding the fragment for a given time.
- **Consequences:** [Requirements](../05%20-%20Host%20Development/01%20-%20Requirements.md) (FR-49), [Plugin API](../05%20-%20Host%20Development/03%20-%20Plugin%20API.md), [Host Architecture](../05%20-%20Host%20Development/02%20-%20Architecture.md), [Tech Stack](../01%20-%20Foundations/08%20-%20Tech%20Stack.md), [Devices and Remote](../01%20-%20Foundations/17%20-%20Devices%20and%20Remote.md) and [Work Breakdown](../05%20-%20Host%20Development/06%20-%20Work%20Breakdown.md) say so.

### ADR-71 The file tree lives in each sprout; Croft governs it (Accepted 2026-12-18; supersedes the host's shared file tree in ADR-14 and FR-4; extends ADR-18 and ADR-68)
- **Context:** the host drew one file tree beside the workbench, and a sprout could `show`, `hide` or `replace` it. The sprout notes want the tree in different shapes: Graft replaces it with Changes (Stage, Discard), Pollen with a collections tree, Bloom with a folder list with counts, Greenhouse with devices, Farmhand with sessions by day; Tend keeps a plain tree plus a test tree; Bale needs the plain tree and adds Compress, Open and Extract to it. Hiding the host tree for five of seven sprouts leaves a dead panel and a second tree beside the sprout's own. Bloom already draws its Folders list as a view in its own iframe.
- **Options:** keep one host tree with a user toggle (#144); each sprout draws its own tree in its iframe, with a shared component in the SDK; a host-drawn tree view kind.
- **Decision:**
  - Croft draws **no tree** beside the workbench and has no `fileTree` view kind. A sprout's workbench has a `side` area, and the views the sprout puts there are its own: iframes under ADR-18, same CSP.
  - The SDK (`@srctool/sprout`) ships a **file tree component** (`<croft-file-tree>`, Lit, Camouflage rows at 24 px) for sprouts that want the plain tree (Tend, Bale's builder). A sprout may use it, extend it or draw its own.
  - The component is fed only through the plugin API: `projects.roots`, `fs.list`, `fs.watch` (so permissions apply), the shared selection (`projects.selection`), and tree state (expanded folders) kept per project by the host. Decorations and context actions come through the existing contribution points.
  - Croft **governs** what no sprout can bend: the resource menu (Reveal, Open With, Copy Path first, then contributed actions, `ui.resourceMenu`, ADR-67), opening files (`openers.open`), the 24 px row, keys and focus rules, decorations from any sprout, and one shared selection per project.
  - A sprout opens and closes its own side area with `workbench.setSide({ open })` (built in L2-19, #149). The manifest key `[workbench] fileTree` goes away with the host tree.
  - A sprout with no side view has an empty side area, which takes no space; Croft does not offer a default tree.
  - Dragging files from one sprout's frame into another's (Bale) is not part of this decision; if wanted, the host would carry the drag as a resource, in a later ADR.
- **Order:** the SDK component and the removal of the host tree (`croft-file-tree`, `layout.side_size`, the `fileTree` manifest handling) are their own tasks after L2-12, once `workbench` is served by the API router. Until then the host tree and `fileTree = "show" | "hide" | "replace"` keep working.
- **Consequences:** [Requirements](../05%20-%20Host%20Development/01%20-%20Requirements.md) (FR-4) and [Plugin API](../05%20-%20Host%20Development/03%20-%20Plugin%20API.md) (`workbench.setSide`) say so now. Still to change when the tree is removed: [Plugin Model](../01%20-%20Foundations/03%20-%20Plugin%20Model.md) (Workbench row, File tree decorations, "always looks like Croft"), [Container](../01%20-%20Foundations/07%20-%20Container.md), [UI Specification](../05%20-%20Host%20Development/04%20-%20UI%20Specification.md) (Panels), and the Bale, Graft, Pollen, Bloom and Tend notes' workbench lines. #144 is closed as superseded.
