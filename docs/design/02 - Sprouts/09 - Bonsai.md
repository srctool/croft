---
tags: [croft, sprouts, design, motion]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 09 - Bonsai

> [!TIP]
> **Development docs**
> This note is the summary. The development-ready docs are in Bonsai.

> [!NOTE]
> **One sentence**
> **Bonsai** is the motion sprout: it rigs vectors with bones, animates them on a timeline with easing and path morphing, wires animations into interactive **state machines**, and compiles them to small `*.bonsai` files that play in apps through Camouflage's runtimes for web, Flutter and Android.

A bonsai is a tree shaped carefully over time. Bonsai lives in `srctool/bonsai` (MPL-2.0); its runtimes are published as `@camouflage/bonsai` (npm), `camouflage_bonsai` (pub.dev) and `camouflage-bonsai` (Maven) ([ADR-61](../03%20-%20Project/02%20-%20Decisions.md)).

| | |
|---|---|
| **Where it's used** | a Design field; inside a Flutter or Android repo to animate a loader, played on Bonsai's stage (no test app) |
| **Files** | `*.bonsai.json` (source, agent-friendly), `*.bonsai` (compiled binary with a section table) |
| **Runtimes** | one Rust engine computes each frame's shapes and transforms; each platform draws them on its own canvas (HTML canvas, Flutter `Canvas`, Android `Canvas`), so the runtimes stay small |
| **Provides** | `srctool.bonsai/motion@1`; MCP tools for agents |
| **Integrations** | reads Petal's vectors; Trellis embeds animations; Farmhand's agent generates animations from a description |
