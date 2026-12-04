---
tags: [croft, sprouts, design, vector]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 08 - Petal

> [!TIP]
> **Development docs**
> This note is the summary. The development-ready docs are in Petal.

> [!NOTE]
> **One sentence**
> **Petal** is the vector illustration sprout: pen and shape tools, path booleans, gradients and strokes on artboards, saved as editable `*.petal.json` and exported as clean `*.svg` into the project.

A petal is the smallest drawn part of a flower. Petal lives in `srctool/petal` (MPL-2.0), shares geometry with Bonsai and Trellis through `croft-vector-ir`, and joins whenever it's ready ([ADR-61](../03%20-%20Project/02%20-%20Decisions.md)). Drawn on the [Design page of the mockup](https://claude.ai/artifact/K9JfSHbLPCuiBt3TVjUdpJ#page-design).

| | |
|---|---|
| **Where it's used** | a Design field with Bonsai and Trellis; inside a code repository, to draw an icon into `assets/` between edits in Tend |
| **Files** | `*.petal.json` (source), `*.svg` (export) ([Shared Assets and Formats](../01%20-%20Foundations/18%20-%20Shared%20Assets%20and%20Formats.md)) |
| **Provides** | `srctool.petal/vector@1` (other sprouts read and place its vectors); MCP tools for agents |
| **Integrations** | Bonsai animates its vectors; Trellis places them; Farmhand's agent draws through its tools; exports follow `.croft/project.toml` |
