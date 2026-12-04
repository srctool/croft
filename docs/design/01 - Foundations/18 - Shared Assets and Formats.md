---
tags: [croft, foundations, assets, formats]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 18 - Shared Assets and Formats

Rules for sprouts that read and write each other's files in a project: the design trio (Petal, Bonsai, Trellis), plus Greenhouse previewing their output and Farmhand's agent editing them. It covers the shared contract crate, asset references, safe writes, version drift between repositories, the `.bonsai` binary, and exporting to the right place in an app project ([ADR-61, ADR-63](../03%20-%20Project/02%20-%20Decisions.md)).

## The shared contract: `croft-vector-ir`

Petal, Bonsai and Trellis live in separate repositories (ADR-34), so what they share lives in a fourth: **`srctool/croft-vector-ir`** (MPL-2.0), published as a Rust crate and an npm package generated from the same JSON Schemas.

| It holds | |
|---|---|
| **Geometry** | points, Bézier paths (move, line, cubic, quad, close), fill rules, transforms (2×3 matrix) |
| **Paint** | solid colors, linear and radial gradients with stops, strokes (width, cap, join, dash), opacity, blend modes |
| **Nodes** | group, path, shape (rect, ellipse, polygon, star with parameters), image reference, text (later), with stable `uuid` ids |
| **Tokens** | references to Camouflage design tokens (`token:color.primary`) resolved at render time |
| **Asset references** | `{ assetId, path }` pairs (below) |
| **Versions** | `schema` field on every document: `"croft-vector-ir/1.2"` |

Each sprout's own format **embeds** IR nodes and adds its own parts: Petal's artboards and guides, Bonsai's bones, timelines and state machines, Trellis's frames, layout and prototype links.

| File | Written by | Holds | Schema id |
|---|---|---|---|
| `*.petal.json` | Petal | artboards of IR nodes, guides, symbols | `petal/1.x` + `croft-vector-ir/1.x` |
| `*.svg` | Petal (export) | flattened SVG for code | — |
| `*.bonsai.json` | Bonsai | rig (bones, meshes), animations (keyframes, easing), state machines (inputs, states, transitions), references to vectors | `bonsai/1.x` |
| `*.bonsai` | Bonsai (compile) | binary for runtimes (below) | `BNSI` v1 |
| `*.trellis.json` | Trellis | pages, frames, auto layout, components and variants, prototype links, token bindings | `trellis/1.x` |

JSON files are **pretty-printed, keys sorted, one node per line block**, so Graft's diffs and agents can read them.

## Version drift between repositories

A sprout updated ahead of the others may meet files or IR it doesn't fully know.

| Rule | Behavior |
|---|---|
| **SemVer on the IR** | minor versions only add optional fields and node kinds; a major version is a breaking change |
| **Readers ignore unknown optional fields** and keep them when saving (round trip), so an older Trellis doesn't strip what a newer Petal wrote |
| **Unknown node kinds** are kept as opaque blocks and drawn as a labelled placeholder |
| **Newer major version** | the file opens **read-only** with "Made with a newer Petal (IR 2.0). Update to edit." |
| **Negotiation between sprouts** | the `vector` interface (ADR-30) is versioned (`srctool.petal/vector@1`); a consumer asks for the highest version both support |
| **CI across repos** | `croft-vector-ir` runs a compatibility suite: fixtures from each released version must load in the current one |

## Asset references: `.croft/assets.lock`

Files reference each other (a Trellis frame embeds a `.bonsai`, which references a `.petal.json`). Paths break when files move, especially while the sprout that owns the reference is frozen.

- Every asset a design sprout creates gets a **UUID** in its own file (`"assetId": "…"`).
- References store **both** the `assetId` and the relative `path`.
- `.croft/assets.lock` (committed) maps `assetId → path, kind, hash`. It's maintained by the **host's asset service**, not by one sprout, so it's up to date even when the referencing sprout is frozen.
- The host watches renames and moves inside the project (`fs.changed` with rename pairs, plus Graft's renames on checkout) and updates the lock. On wake, a sprout resolves references through the lock and rewrites stale paths on its next save.
- A reference whose asset is gone shows a **missing asset** placeholder with **Relink…** (pick a file) and **Find by content** (match by hash).
- **Cycles** (A embeds B embeds A) are refused when linking and drawn as a placeholder if found on load; nesting depth is capped at 16.

```toml
# .croft/assets.lock
version = 1

[assets."6f1c…"]
path = "design/icons/loader.petal.json"
kind = "petal"
hash = "blake3:9ab2…"

[assets."b77e…"]
path = "assets/anim/loader.bonsai"
kind = "bonsai"
source = "6f1c…"            # compiled from, or derived from
```

## Safe writes and watching

- Every sprout and the host write files **atomically**: write to `name.tmp-<random>` in the same folder, flush, then rename over the target. The host's `fs.write` does this by default; agents' writes through Farmhand's tools go through the same API.
- Watchers ignore `*.tmp-*` and are **debounced** (150 ms) and coalesced per file.
- Readers check the file's schema header and hash; a file that fails to parse is retried once after 200 ms before reporting an error (an external tool writing non-atomically).
- A sprout with unsaved edits to a file changed on disk shows a conflict bar (Keep mine, Load theirs, Compare), like Tend.

## Graphics through freeze and wake

Sprout views are web frames, so drawing uses **WebGL2 or WebGPU** in the view (with Canvas 2D as a fallback), not GPU state in the host.

| Moment | Rule |
|---|---|
| `hidden` | stop the render loop; keep the context |
| `saveState` (freeze) | serialize the document id, selection, viewport (pan, zoom), tool, playhead, and **unsaved edits as a patch**; release GPU buffers |
| frame unloaded | the context is gone with the frame |
| `restoreState` (wake) | rebuild the scene from the file plus the patch; recreate GPU resources lazily, first frame from a cached low-resolution snapshot |
| context lost (driver reset) | handle `webglcontextlost`/`device.lost`: rebuild from the scene graph without losing edits |

A design sprout with unsaved edits whose patch can't be serialized refuses to freeze (ADR-25 rule).

## The `.bonsai` binary

Compiled for runtimes, zero-copy where possible, and safe to read by older runtimes.

```
offset  size  field
0       4     magic "BNSI"
4       2     format major
6       2     format minor
8       4     flags
12      4     section count N
16      N×16  section table: { kind u32, offset u32, length u32, version u16, flags u16 }
…             sections (each an rkyv archive of one part: geometry, rig, animations, state machines, strings)
```

| Rule | |
|---|---|
| Sections are independent rkyv archives with their own version | a runtime reads the sections it knows and **skips unknown ones** |
| A section flagged **required** that the runtime doesn't know | the file is refused with "needs camouflage-bonsai ≥ x.y" |
| Older runtime, newer minor format | plays everything it knows; new features (a new easing kind) fall back to linear or are skipped, and a warning is logged once |
| Validation | `rkyv`'s checked access (bytecheck) on load; never trust offsets without checks |
| Source of truth | `*.bonsai.json`; the binary can always be rebuilt |

## Exporting to the right place: `.croft/project.toml`

The host detects the project kind (`pubspec.yaml` → Flutter, `build.gradle.kts` → Android, `package.json` → Web) and writes defaults the user can change:

```toml
# .croft/project.toml
[assets]
svg = "assets/icons"              # Flutter default; Android: app/src/main/res/drawable (as VectorDrawable later); Web: src/assets/icons
bonsai = "assets/anim"
register = true                   # Flutter: add the folder to pubspec.yaml's assets after asking
```

Export never overwrites a file Croft didn't write without asking; each exported file keeps its `assetId` in a sidecar comment or the lock.
