---
tags: [croft, sprouts, media]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 06 - Bloom

> [!TIP]
> **Development docs**
> This note is the summary. The development-ready docs (requirements, architecture, protocol, UI specification, development, roadmap, decisions) are in Bloom.

> [!NOTE]
> **One sentence**
> **Bloom** is the media sprout: it opens any folder and shows every image and video in it at once, grouped by folder and sorted by name, as a grid or a carousel, and plays videos.

Flowers on show: the garden at its best, which is what a gallery is. Bloom is built in its own repository (`srctool/bloom`, MPL-2.0) at the same time as everything else, and joins Croft whenever it's ready; it doesn't hold up any host milestone ([ADR-55](../03%20-%20Project/02%20-%20Decisions.md)). Drawn on the [Bloom page of the mockup](https://claude.ai/artifact/K9JfSHbLPCuiBt3TVjUdpJ#page-bloom).

## What it shows

**Any folder.** The open project, or any folder opened as a project (a folder of photos works too). Bloom includes every subfolder.

**Grouped by folder, sorted by name**

| Rule | |
|---|---|
| **Sections** | one per folder that holds media, headed by its path and a count: `screenshots/android · 24` |
| **Section order** | by folder path, folders before their subfolders |
| **File order** | by name, with natural sort: `img2` before `img10` |
| **Collapsing** | each section can be collapsed; Bloom remembers it per project |
| **Side list** | the folders with their counts, replacing the file tree (`fileTree = "replace"`); clicking one jumps to its section |
| **Filter** | All, Images, Videos; a name filter at the top |

## Two views

| View | Shows | Keys |
|---|---|---|
| **Grid** | every item at once as thumbnails, section by section; a size slider (small to large); videos have a play badge and their length | arrows move the selection; `Space` or `Enter` opens the carousel |
| **Carousel** | one item large, fitted to the window; a filmstrip below; the folder and name above | `←` `→` previous and next (crossing into the next folder in the same order as the grid); `Esc` back to the grid; `F` full screen; `0` fit, `1` actual size; pinch or `⌘+` to zoom |

Switch views with the toggle in the toolbar, or with `Space` and `Esc`. (`⌘1…9` stay with the dock, ADR-50.)

## Video

Videos play in the carousel with play and pause (`Space`), a scrubber, volume, loop and speed. In the grid they show their first frame and length.

Bloom plays **any format** (Bloom BL-5, from 1.1). The webview plays what it can directly; for everything else Bloom runs **FFmpeg** as a separate program:

| File | How it plays |
|---|---|
| MP4 (H.264), WebM; MOV and HEVC on macOS | directly in the webview |
| supported codecs in another container (MKV, AVI, TS, FLV…) | **remuxed** to fragmented MP4, no re-encoding |
| any other codec (HEVC or AV1 where missing, ProRes, MPEG-2, WMV, DivX…) | **transcoded live** to H.264/AAC, with the GPU when there is one |
| audio (FLAC, Opus, ALAC, WMA…) | directly, or transcoded to AAC |

FFmpeg comes from the system, or Bloom downloads a pinned build when the user presses **Get FFmpeg**; Bloom never ships codecs itself. Without FFmpeg, an unsupported file shows its first frame with **Get FFmpeg** and **Open in default app**. Audio and subtitle tracks can be picked in the player.

## Images

PNG, JPEG, GIF (animated), WebP, AVIF and SVG directly; HEIC, RAW, TIFF, PSD, JPEG XL and EXR decoded by Bloom's sidecar (1.1), on every platform. The info panel (`⌘I`) shows name, folder, size, dimensions, dates and, later, EXIF.

## Fast with thousands of files

- **Thumbnails come from a Rust sidecar** and are cached in Croft's cache folder, never in the project. Video thumbnails are the first frame.
- **The grid draws only what's on screen**, so a folder of 10,000 photos scrolls smoothly.
- **It watches the folder**: new or renamed files appear without a refresh (a Greenhouse screenshot shows up at once).
- **Full-size images load on demand** in the carousel, with the next and previous ones loaded ahead.

## Not an editor

Bloom only views. The context menu has Reveal in Finder (Explorer), Copy Path, Rename, Move to Trash, and Open With ▸ (another sprout or the default app); renaming and deleting go through the host's file API.

## Working with other sprouts

| With | Does |
|---|---|
| **Any sprout** (opener) | double-clicking an image or video in the file tree opens it in Bloom's carousel |
| **Greenhouse** | its screenshots and recordings folder appears as a section, and new captures show up at once |
| **Farmhand** | "Send to Farmhand" attaches the selected images to the prompt |
| **Graft** | later: changed images before and after, beside the diff |

These are integrations ([ADR-53](../03%20-%20Project/02%20-%20Decisions.md)): each shows only when the other sprout is installed and on.

## Parts

| Part | Default | Gives |
|---|---|---|
| `gallery` | required | the grid, sections, side list, filters |
| `viewer` | required | the carousel, zoom, full screen |
| `video` | on | playing videos; off means videos show as stills |
| `companion` | later | pin one image on the companion rail, to compare a design with the running app (ADR-54) |

## Contributions

| Kind | Items |
|---|---|
| Views | `folders` (side), `gallery` and `viewer` (main) |
| Openers | `*.png`, `*.jpg`, `*.jpeg`, `*.gif`, `*.webp`, `*.avif`, `*.svg`, `*.heic`, `*.mp4`, `*.webm`, `*.mov` |
| System actions | in Finder and File Explorer (ADR-57): Open in Bloom on folders, images and videos |
| Commands | `bloom.grid`, `bloom.carousel`, `bloom.next`, `bloom.previous`, `bloom.info`, `bloom.fullScreen` |
| Menus | a **Bloom** menu: Grid, Carousel, Sort ▸, Filter ▸, Thumbnail Size ▸, Show Info |
| Sidecar | Rust: walks the folder, sorts, makes and caches thumbnails, watches for changes |
| Permissions | `fs` read the project; `fs` write only for Rename and Move to Trash, through the host |

## Done when (first version)

- [ ] A folder with nested subfolders opens as sections in path order, files in natural name order.
- [ ] 10,000 images scroll smoothly in the grid, with thumbnails cached across restarts.
- [ ] The carousel moves through every item across folders with the arrow keys.
- [ ] An MP4 plays in the carousel on all three OSes.
- [ ] A Greenhouse screenshot appears in Bloom without a refresh.

## Open questions

- [x] Name: Bloom (2026-11-28, ADR-55).
- [x] Built in parallel in its own repo; joins when ready and doesn't hold up the host (2026-11-28, ADR-55).
- [ ] The pin-one-image companion: later, as the `companion` part.
- [ ] Other sort orders (date taken, size) besides folder and name.
- [ ] Name check for Bloom (GitHub `srctool/bloom`, npm, crates.io, trademark).
