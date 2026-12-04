---
tags: [croft, foundations, distribution]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 09 - Distribution

> [!NOTE]
> **Why drag and drop**
> Anyone should be able to make a sprout and share it **without deploying anything to a server**. A sprout is one `.sprout` file. The author hosts it wherever they like (GitHub Releases, a package registry, their own site, a shared drive), and users install it by dropping the file on Croft. srctool only runs a **website that lists sprouts and links to them** ([ADR-19](../03%20-%20Project/02%20-%20Decisions.md)).

## From idea to installed

```mermaid
flowchart LR
    A["author writes a sprout (folder with sprout.toml)"] --> B["sprout pack + sign → my-sprout.sprout"]
    B --> C["uploads it anywhere: GitHub Releases, npm, own site"]
    C --> D["optionally lists it on the Croft sprouts website (a link, not the file)"]
    D --> E["user downloads the .sprout from the author's link"]
    C --> E
    E --> F["drops it on Croft → installer → parts, permissions"]
```

No step needs a Croft server. The website is optional: a sprout shared in a chat or a README installs the same way.

## For authors

| Step | How |
|---|---|
| **Develop** | drop the sprout's **folder** (with `sprout.toml`) on Croft to install it in **dev mode**: loaded from the folder, reloaded on change, marked "Dev" in the dock |
| **Pack** | `sprout pack ./my-sprout` → `my-sprout-0.1.0.sprout` (a zip with the manifest, icon, views, sidecars). `--target aarch64-apple-darwin` builds one file per platform, so users download only theirs ([Performance](11%20-%20Performance.md)) |
| **Sign** | `sprout keygen` once, then `sprout sign` with the author's own minisign key. No central authority. |
| **Host** | anywhere that serves a file: GitHub Releases (recommended), a package registry, a website |
| **List** | submit a listing on the Croft sprouts website: name, description, icon, screenshots, source repo, download link, the author's public key |

Packing and signing are a small CLI in the Croft repo ([Tech Stack](08%20-%20Tech%20Stack.md)), and the same commands are in Croft's command palette.

## For users

- **Drop a `.sprout` file** anywhere on the window, or use Browse… in the installer ([Container](07%20-%20Container.md)).
- **Or click Install on the website.** A `croft://install?url=…` link opens Croft, downloads the file from the author's link (HTTPS only), and opens the same installer with signature, parts and permissions. Nothing installs without it (ADR-31).
- The installer shows who signed it, the parts to choose and their permissions.
- **Uninstall** from the dock's context menu.

## Sharing fields

A whole setup shares the same way: a **`.croft-field`** file lists sprouts with their download links and keys, chosen parts, look and settings. Dropping it on Croft creates the field and fetches each sprout through the normal installer. The website lists fields as **starter kits** next to sprouts ([Fields](10%20-%20Fields.md)).

## The sprouts website

A static site, no accounts needed to browse.

| It has | It doesn't have |
|---|---|
| a listing per sprout: name, icon, description, screenshots, author, source link | the `.sprout` files themselves |
| the **download link** the author gave (GitHub Releases, registry, own site) | user uploads of binaries |
| the author's **public key**, so users can compare it with what the installer shows | a guarantee the sprout is safe |
| tags, search, "works with API version" | reviews or ratings (later, maybe) |

**Listing a sprout** is a pull request to a public repository of listings (one TOML file per sprout), so the site itself is built from Git and needs no backend. **Anyone may open one** (ADR-31). Automated checks run on every pull request: the listing's schema, the branding rule (no srctool names, icons or `srctool.` ids unless it's srctool's), that the download link works, and that the linked file's signature matches the listed key. srctool merges after the checks pass. A form that opens the pull request for the author can come later.

```toml
# listings/srctool.graft.toml
id = "srctool.graft"
name = "Graft"
author = "srctool"
summary = "Git: review changes, stage, commit, PRs"
source = "https://github.com/srctool/graft"
download = "https://github.com/srctool/graft/releases/latest"
public_key = "RWQ…"
api = "^1.0"
```

## Trust without a server

| Concern | Answer |
|---|---|
| Who made this file? | The installer shows the signing key and, if the sprout is listed, the listing's author and key. |
| Is an update from the same author? | **Key pinning:** the key of the first install is saved per sprout id. An update signed by another key is refused unless the user confirms a key change. |
| Unsigned sprouts | allowed, with a clear warning; dev-mode folders are always unsigned |
| A copycat with the same id | ids are namespaced (`author.name`); a different key for a known id is flagged |
| A fork of a srctool sprout | welcome, under its own id, name, icon and key; listed with a "forked from" link. Listings that reuse srctool's branding are refused ([Open Source](../03%20-%20Project/03%20-%20Open%20Source.md), ADR-20) |
| A malicious sprout | permissions per part, the broker, no network in views ([Security and Permissions](05%20-%20Security%20and%20Permissions.md)). Listing on the website is not a review. |

## Updates

There is no update server. A sprout may declare where its releases are:

```toml
[updates]
source = "github:srctool/graft"   # or a URL to a small JSON file
```

Update checks are **on by default** (ADR-31): Croft checks that source (at most daily, and only for sprouts that declare one; can be turned off per sprout or for all), shows "Update available" in the dock, and downloads only when the user agrees. The new file goes through the same signature and key checks. Sprouts without `[updates]` are updated by dropping a newer `.sprout`.

## Open questions

- [x] One-click `croft://install?url=…`: yes, HTTPS only, always through the installer (2026-11-26, ADR-31).
- [x] Update checks: on by default for sprouts that declare a source; notify only (2026-11-26, ADR-31).
- [x] Listings: open to anyone by pull request, with automated checks; srctool merges (2026-11-26, ADR-31).
