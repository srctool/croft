---
tags: [croft, foundations]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 01 - Vision and Scope

## Vision

One desktop workspace for everything a developer does around the code: review, check, test and ship. It starts **empty**. You install only the tools you need, each one is a plugin (a **sprout**), and anyone can write a sprout for a tool that doesn't exist yet.

## Users

| User | Needs |
|---|---|
| Developer working with AI agents | review what Claude Code, Codex, Cursor or Copilot changed, across a repo and its submodules, then commit or send feedback |
| Backend developer | call and test APIs next to the code, without a separate Postman install |
| Developer who juggles many tools | one window, one layout, one keymap, instead of five apps |
| Creator outside software (streaming, recording, editing) | a field set up with their own sprouts, working on their shows and sessions as projects |
| Tool author | publish a small tool for others without building a whole desktop app |

## Goals (1.0)

1. A container that starts empty, onboards the user into a field, installs sprouts, and lets one project use many sprouts; different fields for different kinds of work ([Fields](10%20-%20Fields.md)) ([Container](07%20-%20Container.md)).
2. A **public, documented, versioned plugin API** (the plugin API) that first-party sprouts use too. No private shortcuts for first-party sprouts.
3. First-party sprouts: Graft (Git), Tend (editor, terminal, run and debug, tests), Pollen (API testing) and Greenhouse (devices).
4. Sprouts are **safe to install**: each declares its permissions, and the host enforces them.
5. Small and fast: a Tauri app with a Rust core, not a bundled browser.
6. Free and open source, local first, no account needed.

## Non-goals (1.0)

| Not doing | Why |
|---|---|
| Replacing VS Code or JetBrains as a full IDE | Tend is for reading and light edits next to review; deep language tooling stays in real IDEs |
| AI inside the host | the author uses external agents; an AI sprout can come from anyone later |
| Cloud sync, accounts, telemetry by default | privacy, local first |
| A store or registry server | authors host their own `.sprout` files; srctool only lists them on a website ([Distribution](09%20-%20Distribution.md)) |
| Compatibility with VS Code extensions | a second platform (Node.js extension host, the whole `vscode` API), a bundled runtime, Marketplace limits, and VS Code-sized memory; language extensions over LSP and DAP instead ([Tend](../02%20-%20Sprouts/02%20-%20Tend.md), ADR-26) |

## Principles

1. **The host does almost nothing on its own.** Windows, layout, commands, settings, permissions, sprout management. Everything else is a sprout.
2. **Dogfood the API.** First-party sprouts use only the public plugin API.
3. **Permissions are explicit.** A sprout gets nothing it didn't declare and the user didn't approve.
4. **Sprouts don't know about each other.** They share state through the host's projects, events and providers, never by importing each other ([Projects and Events](04%20-%20Projects%20and%20Events.md)).
5. **One look.** Sprouts draw with Camouflage web components, so the app feels like one product ([Architecture](02%20-%20Architecture.md)).
6. **No server needed to share.** A sprout is one file the author can host anywhere; installing is dropping it on the window ([Distribution](09%20-%20Distribution.md)).
7. **Files over databases.** A sprout's user data (API collections, settings) is plain text the user can commit, where that makes sense.

## Similar products, for reference

VS Code (extension host, contribution points), JetBrains Gateway and Fleet, Zed (extensions in WebAssembly), Theia, Bruno and Postman (API testing), GitKraken and Graft (Git), Raycast (a small host with installable extensions).
