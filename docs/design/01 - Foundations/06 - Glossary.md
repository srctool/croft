---
tags: [croft, foundations, glossary]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 06 - Glossary

One meaning per term, in code, UI and docs.

| Term | Meaning | Not |
|---|---|---|
| **Croft** | the platform: the host plus the plugin API. A croft is a small farm worked by its owner | a sprout; Lathe (its old name) |
| **Host** | the Rust and Tauri app: windows, layout, commands, settings, permissions, sprout manager | "core" (ambiguous) |
| **Sprout** | a plugin: a mini app with a dock icon, a workbench and parts, shipped as a `.sprout` file. The UI says "Sprouts" everywhere; the welcome tab explains "Sprouts are plugins" once (ADR-33) | extension, add-on, plugin (in UI and docs) |
| **Part** | a piece of a sprout the user picks at install and can turn on or off later | feature, module |
| **Workbench** | the layout a sprout shows when it's focused | perspective |
| **Container** | the host's window with no sprout focused, or the area a focused sprout fills | |
| **Sprout dock** | the strip (pinned) or bar (floating) of installed sprouts' icons | activity bar |
| **Focus** | which sprout the container is showing | |
| **Welcome tab** | the first-start tab that onboards the user to install a sprout | |
| **File tree** | the host's tree of the active project, shared by all sprouts; a sprout can hide or replace it | |
| **Project switcher** | the chips in the title bar, one per open project, with the `▾` menu | tabs |
| **Plugin API** | everything a sprout can call on the host, as a whole | tool post (the old Lathe term) |
| **View** | a web bundle a sprout shows in an area of the window | panel (an area, not a view) |
| **Sidecar** | a sprout's optional separate process, speaking JSON-RPC | daemon, service |
| **Area** | a region of a workbench: side, main, bottom, status bar | |
| **Field** | a setup of the host for one kind of work (it was "space"): enabled sprouts, parts, settings, look, keymap, recent projects, secrets; one per window | profile (Graft's word for git identities), workspace |
| **Starter kit** | a shared `.croft-field` file, listed on the sprouts website | template |
| **Frozen** | a sprout whose state is saved and whose view is unloaded to save memory; restored on focus | suspended |
| **Tool cache** | the shared folder of on-demand tools (language servers, debug adapters), one copy per version for all sprouts and fields | |
| **Extension** | an add-on to one sprout, from anyone: a `.sprout` file with `kind = "extension"`, shown inside its sprout, never in the dock (ADR-35) | plugin, part |
| **Language extension** | an extension of Tend's `srctool.tend/language@1` that gives Tend a language: how to start its language server and debugger, plus language-specific features | extension |
| **Interface** | a contract one sprout implements and others use: core ones from the host (`scm`), or published by a sprout, namespaced and versioned (`srctool.tend/language@1`) | provider SPI |
| **MCP tool** | a tool a sprout contributes to the host's MCP server for agents; `read` or `act` | |
| **State scope** | whether a sprout's state follows the project (`project`) or stays the same across projects (`field`) | |
| **Project** | any folder where a piece of work lives (a repo, a stream setup, a video edit); a window can have several, one active | workspace (Graft uses "workspace" for a group of repos) |
| **Active project** | the project sprouts act on right now; the plot being worked, in the metaphor | |
| **Root** | a project's folder; submodules are nested roots | |
| **Kind** | a tag on a project that sprouts activate on (`git`, `cargo`) | type |
| **Resource** | anything a sprout can open, named by a URI | |
| **Opener** | a sprout's claim that it can open certain resources | |
| **Contribution** | anything a sprout adds through its manifest: commands, views, settings… | |
| **Provider** | a sprout's implementation of a host-defined interface (`scm`, `testFramework`) | Graft's Provider SPI, which is for Git hosting only |
| **Permission** | a declared, user-approved right to reach files, processes, network or secrets | |
| **Sprouts website** | srctool's static site that lists sprouts and links to where their authors host them; it never hosts the files | registry, store, marketplace |
| **Dev mode** | a sprout installed from its folder, reloaded on change, for authors | |
| **Key pinning** | remembering a sprout's signing key at first install, so updates must match it | |
| **Graft** | the Git sprout: all of Graft's features, built as a Croft sprout | Kotlin Graft, the frozen reference app |
| **Tend** | the code sprout: editor, terminal, run and debug, tests | |
| **Pollen** | the API testing sprout: requests, collections, environments | |
| **Greenhouse** | the devices sprout: simulators, emulators, mirroring | |
| **Farmhand** | the agent chat sprout: chats with the user's own Claude Code, saved as Claude Code sessions | |
| **Profile** (Farmhand) | one Claude Code setup (a config folder), such as personal or work | field, which is Croft's own setup per kind of work |
| **System action** | a sprout's item in the OS file manager's right-click menu, shown under Croft's submenu | shell extension |
| **Integration** | two sprouts working together through an interface; its settings show only when both are installed and on | dependency |
| **Companion rail** | the strip of companion icons at the right edge; the sprout dock on the left is for workbench sprouts | dock |
| **Companion view** | a sprout's view the user pins so it stays beside every sprout, such as Greenhouse's device mirror | panel, extension |
| **Switcher** | a list a sprout switches between (profiles, environments); the host makes bindable commands for its items | |
| **Petal** | the vector illustration sprout | |
| **Bonsai** | the motion sprout: timelines, state machines, `.bonsai` files and app runtimes | |
| **Trellis** | the layout and prototyping sprout | |
| **Window-scoped sprout** | a sprout that belongs to the window and keeps running across field switches (Farmhand) | |
| **Bale** | the archive sprout: compress, extract, and look inside archives without extracting | |
| **Bloom** | the media sprout: a gallery of a folder's images and videos, grid or carousel | |
| **Device** | one place Croft runs (laptop, VPS, phone), paired with your others | node |
| **Remote project** | a project whose files and sidecars are on another device, used from this one | |
| **Plot** | a project, in the farm metaphor | |
