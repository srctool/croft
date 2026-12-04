---
tags: [croft, project, license]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 03 - Open Source

Croft and srctool's first-party sprouts are open source. Anyone may fork and change them. A fork must carry **its own name, icon and id**, never srctool's branding ([ADR-8, ADR-20, ADR-21](02%20-%20Decisions.md)). Changes to srctool's own sprout files stay open source.

> [!NOTE]
> **Not legal advice**
> These are design decisions. The license texts and `TRADEMARKS.md` are worth a lawyer's read before the public beta (L8).

## Licenses

| Code | License | Why |
|---|---|---|
| **Host** (`croft-host`, shell) | **Apache-2.0** | anyone can write sprouts under any license, closed included; patent grant; common in dev tooling |
| **Plugin API SDKs and protocol** (`croft-protocol`, `@srctool/sprout`, `srctool-sprout`) | **Apache-2.0** | sprouts link these, so they must not limit a sprout's license |
| **`sprout` CLI** (pack, sign) | Apache-2.0 | |
| **First-party sprouts:** Tend, Pollen, later ones | **MPL-2.0** | forkable and changeable; a shared fork must publish the srctool files it changed, and may keep its own new files closed (ADR-21) |
| **Sample sprouts and the sprout template** | **Apache-2.0** | authors copy them as a starting point under any license |
| **Graft** | **GPL-3.0-or-later** | like Graft (Graft ADR-10); it reuses Graft's parsers, fixtures and contributions, which are GPL |
| **Docs** | CC BY 4.0 | |

A GPL sprout running as its own process beside an Apache-2.0 host is a normal setup of separate programs, so Graft's license doesn't reach the host or other sprouts.

## What a fork must share (MPL-2.0)

| A fork that's shared does this | Required |
|---|---|
| changes a srctool file | keep that file under MPL-2.0 and make its source available (a link to the fork's repo is enough) |
| adds new files | any license, closed included |
| keeps srctool files unchanged | keep their notices; nothing else |
| is only used privately | nothing |

Sprouts ship JavaScript, often minified; the source of changed files must be in readable form, not only minified.

## Branding: fork it, rename it

The licenses allow forking. None of Apache-2.0 (section 6), MPL-2.0 (section 2.3) or GPL-3.0 grants rights to names or logos, so the brand is protected by a **trademark policy** instead, and Croft's own rules make a rebrand the natural path.

| Layer | What it does |
|---|---|
| **`TRADEMARKS.md`** in each repo | "Croft", "Graft", the srctool name, and each first-party sprout's name and icon are srctool's marks. A modified version must use a different name and icon, and may say "based on srctool Tend" or "a fork of Graft". Unmodified copies may keep the name. |
| **Sprout id** | first-party sprouts use the `srctool.` namespace (`srctool.tend`). A fork must use its own (`alice.code-plus`): Croft treats a different id as a different sprout. |
| **Signing key** | first-party sprouts are signed with srctool's key. A fork signs with its author's key; installing it over `srctool.tend` fails key pinning, so a fork can't pass as an update of the original ([Distribution](../01%20-%20Foundations/09%20-%20Distribution.md)). |
| **Sprouts website** | a listing that uses a srctool name, icon or `srctool.` id without being srctool's is refused. Forks are welcome under their own name, with a "forked from" link. |
| **Manifest** | an optional `forked_from = "srctool.tend"` field, shown in the installer and on the website, so credit is visible. |

**What a fork must change:** the `id`, `name`, `icon`, the signing key, and any srctool logo inside its views. **What it may keep:** the code, the structure, the parts, the docs (with attribution under each license).

## Repositories

| Repo | Holds | License |
|---|---|---|
| `srctool/croft` | host, shell, protocol, SDKs, `sprout` CLI, sample sprouts | Apache-2.0 |
| `srctool/tend` | Tend, the code sprout (ADR-47) | MPL-2.0 |
| `srctool/pollen` | Pollen, the API testing sprout | MPL-2.0 |
| `srctool/greenhouse` | Greenhouse, the devices sprout | MPL-2.0 |
| `srctool/tend-flutter` (and later ones) | language extensions for Tend, one repo each | MPL-2.0 |
| `srctool/graft` | Graft (since ADR-41); the Kotlin app frozen on an archive branch as its reference | GPL-3.0-or-later |
| `srctool/sprouts-site` | the sprouts website and its listings | Apache-2.0 for code, listings CC0 |

The local folder is `/Volumes/Projects/maintained/desktop/croft` (renamed from `lathe` on 2026-11-26), empty and not yet a Git repository.

## Contributing

Same model as Graft: DCO sign-off, no CLA, and `TRADEMARKS.md` in every repo.

## Open questions

- [x] Forks of first-party sprouts: changed srctool files stay open (MPL-2.0); new files may use any license (2026-11-26, ADR-21).
- [x] One repo per sprout: each has its own license, GitHub Releases (the update source and download link) and fork story (2026-11-26, ADR-34).
