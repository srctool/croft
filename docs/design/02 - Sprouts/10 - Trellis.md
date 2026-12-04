---
tags: [croft, sprouts, design, layout]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 10 - Trellis

> [!TIP]
> **Development docs**
> This note is the summary. The development-ready docs are in Trellis.

> [!NOTE]
> **One sentence**
> **Trellis** is the layout and prototyping sprout: frames on an infinite canvas with auto layout, Camouflage design tokens, components with variants, and clickable prototypes, placing Petal's vectors and Bonsai's animations straight from the project.

A trellis is the frame a plant grows along. Trellis lives in `srctool/trellis` (MPL-2.0) and shares `croft-vector-ir` with Petal and Bonsai ([ADR-61](../03%20-%20Project/02%20-%20Decisions.md)). ("Trellis" was once a candidate name for the host; it now names this sprout.)

| | |
|---|---|
| **Where it's used** | a Design field; reviewing screens for an app beside its code |
| **Files** | `*.trellis.json` (pages, frames, layout, components, prototype links) |
| **Provides** | `srctool.trellis/layout@1`; MCP tools for agents |
| **Integrations** | places Petal vectors and Bonsai animations by asset id (hot reload on change); plays prototypes inside Trellis in a device frame; Farmhand's agent lays out screens through its tools |
