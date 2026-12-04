---
tags: [croft, sprouts, archives]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 07 - Bale

> [!TIP]
> **Development docs**
> This note is the summary. The development-ready docs (requirements, architecture, protocol, UI specification, development, roadmap, decisions) are in Bale.

> [!NOTE]
> **One sentence**
> **Bale** is the archive sprout: it compresses files and folders, extracts archives, and opens an archive to look inside **without extracting it**, from its own place in the dock or straight from the file tree.

Baling presses loose hay into a tight bundle; you open a bale to use what's inside. Bale lives in its own repository (`srctool/bale`, MPL-2.0), is built alongside everything else, and joins whenever it's ready, like Bloom ([ADR-56](../03%20-%20Project/02%20-%20Decisions.md)). Drawn on the [Bale page of the mockup](https://claude.ai/artifact/K9JfSHbLPCuiBt3TVjUdpJ#page-bale).

## Two ways in

| From | You can |
|---|---|
| **Its dock icon** (left dock) | focus Bale's workbench: start a new archive, open or extract one, see running jobs |
| **The file tree, in any sprout** | right-click files or folders › **Compress…**; right-click an archive › **Open**, **Extract Here**, **Extract to…**; double-click an archive to open it in Bale |

## The workbench

The host's file tree stays visible (`fileTree = "show"`), with archives marked, so you can drag files from it into a new archive.

| Tab | Shows |
|---|---|
| **Home** | two actions: **Compress…** (drop files and folders, or choose) and **Open or extract…** (drop an archive, or choose); recent archives in this project; running and finished jobs |
| **An archive** (one tab per archive opened) | its contents without extracting (below) |
| **New archive** | the compress builder (below) |

### Looking inside without extracting

| Piece | Behavior |
|---|---|
| **Path bar** | where you are inside the archive; click to go up |
| **List** | name, size, packed size, ratio, modified; folders first; sort by any column; filter by name |
| **Preview** | the selected file shown beside the list: an image (through Bloom if installed), text or code, or details for anything else. Bale reads just that entry, nothing else is unpacked. |
| **Open** | double-click a file to open it in its usual sprout (Tend, Bloom…); Bale extracts only that file to a temporary folder first, and cleans up later |
| **Extract** | Extract All, or Extract Selected, to a folder you choose |
| **Test** | check every entry against its checksum, without writing anything |
| **Info** | format, total size, number of files, encrypted or not, split into how many parts, comment |
| **Add and remove** | Add Files… (or drag from the file tree into the list) and Remove on selected entries; Rename an entry (see Changing an archive) |

Encrypted archives ask for the password once per tab; it isn't saved unless you choose to keep it in the keychain.

### Changing an archive

An open archive can be changed without extracting it first:

| Change | How |
|---|---|
| **Add** | Add Files…, or drag files and folders from the file tree into the archive's list, into the folder shown |
| **Remove** | select entries › Remove |
| **Rename or move** | rename an entry, or drag it to another folder inside the archive |
| **Replace** | adding a file with the same name asks: Replace, Keep both, Skip |

Changes are collected first: the tab shows "3 changes" with **Save** and **Discard**. Save writes a new archive next to the old one, with the same format, level and password, and swaps it in only when it's complete, so a failed or cancelled save leaves the original untouched. ZIP can append without rewriting when only adding; everything else is rewritten. Saving runs as a job.

Works for every format Bale can make (ZIP, TAR and its compressed kinds, 7z, single-file gz/zst/xz/bz2 where it means replacing the one file). **RAR stays read-only**, so a RAR tab has no Add, Remove or Save; **Save as…** writes the changed contents to a new ZIP or 7z instead.

### Making an archive

| Piece | Behavior |
|---|---|
| **Items** | the files and folders to include, added by dragging from the file tree, Add…, or Compress… in the tree; each with its size |
| **Leave out** | ignored files on by default (`.gitignore`, plus `.git`, `node_modules`, `build`); shows how many files are left out, with a list |
| **Format** | ZIP, 7z, `.tar.gz`, `.tar.zst`, `.tar.xz` |
| **Level** | Fastest … Smallest |
| **Password** | optional, for ZIP (AES-256) and 7z |
| **Split into parts** | off, or a part size: 100 MB, 700 MB, 1 GB, 4 GB (FAT32's limit) or custom. ZIP and 7z make standard split sets (`.zip`, `.z01`, `.z02`… and `.7z.001`, `.7z.002`…); TAR kinds are split as `.001`, `.002`… |
| **Save as** | folder and name, suggested from the selection |
| **Create** | runs as a job; the estimated size is shown before you start |

## Formats

| Format | Make | Open and extract |
|---|---|---|
| ZIP, with AES passwords | yes | yes |
| TAR, `.tar.gz`, `.tar.zst`, `.tar.xz`, `.tar.bz2` | yes | yes |
| 7z, with passwords | yes | yes |
| gz, zst, xz, bz2 (one file) | yes | yes |
| RAR | no | yes (its license allows extracting only) |
| **Split archives** | yes: ZIP, 7z and TAR kinds, by part size | yes: `.zip` + `.z01…`, `.7z.001…`, `.001…`, and RAR's `.part1.rar…`; opening any part opens the whole set, and a missing part is named |

Everything runs in a Rust sidecar using existing Rust libraries, so nothing needs installing.

## Jobs

Compressing and extracting run in the background. Each job shows on the Home tab and in the host's background tasks in the status bar, with progress, time left and **Cancel**. A cancelled extract removes what it already wrote; a cancelled compress removes the partial archive.

## Safety

- **No writing outside the target folder:** entries like `../../x` or absolute paths are refused (zip slip).
- **Symlinks** are never followed out of the target folder.
- **Zip bombs:** a warning before extracting when the unpacked size is far larger than the archive, or above a size you set.
- **Overwrites ask first:** Replace, Keep both or Skip, with "apply to all".
- Writes only go where you extract or save, through the host.

## Working with other sprouts

| With | Does (only when both are installed and on, ADR-53) |
|---|---|
| **Any sprout** | Compress…, Open, Extract on the file tree; opener for archive files |
| **Bloom** | previews images and videos inside an archive; Bloom can open an archive's media as a gallery without extracting it all |
| **Tend** | previews text and code inside an archive with highlighting |
| **Farmhand** | later: `archive_list` (read) and `archive_extract` (act, asks first) tools for the agent |

## Parts

| Part | Default | Gives |
|---|---|---|
| `browse` | required | opening archives without extracting, preview, extract, test |
| `compress` | on | the New archive builder and Compress… in the file tree |
| `rar` | on | reading RAR archives |
| `edit` | on | adding, removing and renaming entries in an existing archive |

## Contributions

| Kind | Items |
|---|---|
| Views | `home`, `archive` view type, `new-archive` (main) |
| Openers | `*.zip`, `*.7z`, `*.tar`, `*.tar.gz`, `*.tgz`, `*.tar.zst`, `*.tar.xz`, `*.tar.bz2`, `*.gz`, `*.zst`, `*.xz`, `*.bz2`, `*.rar` |
| Context actions | Compress… on files and folders; Open, Extract Here, Extract to… on archives |
| File tree decorations | an archive mark on archive files |
| System actions | in Finder and File Explorer (ADR-57): Compress with Bale… on files and folders; Extract Here and Extract to… (in the background) and Open in Bale on archives |
| Commands | `bale.compress`, `bale.open`, `bale.extractHere`, `bale.extractTo`, `bale.test`, `bale.addFiles`, `bale.remove`, `bale.save` |
| Menus | a **Bale** menu: New Archive…, Open Archive…, Extract All, Extract Selected, Add Files…, Remove, Save Changes, Test, Show Jobs |
| Sidecar | Rust: reads, writes and tests archives; streams entries for preview |
| Permissions | `fs` read the project; `fs` write only to the folders you extract to or save in, through the host |

## Done when (first version)

- [ ] A 2 GB ZIP opens in under a second and its list scrolls smoothly, without extracting.
- [ ] An image inside an archive previews without extracting anything else.
- [ ] A folder compresses to `.tar.zst` with ignored files left out, and the job can be cancelled cleanly.
- [ ] An archive with a `../` entry extracts nothing outside the target.
- [ ] RAR opens and extracts; making RAR isn't offered.
- [ ] A file added to and one removed from a 7z are saved, and cancelling a save leaves the original untouched.
- [ ] A 3 GB folder splits into 1 GB ZIP parts, and opening `.z02` opens the whole set.

## Open questions

- [x] Name: Bale (2026-11-29, ADR-56).
- [x] Dock icon with its own workbench, plus file tree actions; archives open without extracting (2026-11-29, ADR-56).
- [x] Adding, removing and renaming entries in an existing archive, in every format Bale can make; RAR read-only (2026-11-29, ADR-56).
- [x] Split archives: Bale makes them (ZIP, 7z, TAR kinds) and extracts them, RAR's too (2026-11-29, ADR-56).
- [ ] Name check for Bale (GitHub `srctool/bale`, npm, crates.io, trademark).
