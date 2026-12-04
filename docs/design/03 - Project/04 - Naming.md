---
tags: [croft, project, naming]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# Croft — Naming

> [!NOTE]
> **Decision**
> **Croft** (2026-11-26), released under **srctool** next to Graft, Camouflage and Sinew ([ADR-47](02%20-%20Decisions.md)). Back to [Overview](../00%20-%20Overview.md).

## Croft and its sprouts (2026-11-26)

Graft's name comes from gardening, so the whole family now does: the host is a farm, plugins are sprouts, spaces are fields.

| Was | Now | Meaning |
|---|---|---|
| Lathe (host) | **Croft** | a small farm worked by its owner: your own land, set up your way |
| bits (plugins), `.bit` | **sprouts**, `.sprout` | something you plant that grows into a tool |
| spaces | **fields** | one field per kind of work |
| Burin (code) | **Tend** | the everyday care of a garden |
| Caliper (API testing) | **Pollen** | carries things between flowers, as requests go between client and server |
| Jig (devices) | **Greenhouse** | where plants grow under glass and you watch them |
| Graft (Git) | **Graft** | unchanged: joining a branch onto a tree |
| (new, 2026-11-29) | **Petal**, **Bonsai**, **Trellis** | a petal: the smallest drawn part of a flower; a bonsai: a tree shaped over time; a trellis: the frame a plant grows along ([ADR-61](02%20-%20Decisions.md)) |
| (new, 2026-11-29) | **Bale** | hay pressed into a tight bundle: compressing and extracting ([ADR-56](02%20-%20Decisions.md)) |
| (new, 2026-11-28) | **Bloom** | flowers on show: the media gallery ([ADR-55](02%20-%20Decisions.md)) |
| (new, 2026-11-28) | **Farmhand** | the help on a croft who does the work while you decide what gets done: the agent chat ([ADR-49](02%20-%20Decisions.md)) |

**Rule since 2026-11-29 (ADR-58):** gardening names are for the host and the sprouts; anything new gets a plain word (devices, companion, integration). **Fields** keep their name.

Also considered for the host: Acre, Grange, Meadow (a .NET IoT platform), Homestead (Laravel Homestead), Trellis, Rootstock (RSK, a Bitcoin platform), Espalier. For code: Till, Sow, Prune. For the agent chat: Trellis, Almanac, Wren. For the gallery: Posy, Orchard. For archives: Silo, Sheaf. "Seeds" was dropped for plugins because developers already use "seed" for seed data and random seeds.

**Known overlaps to check:** small JavaScript projects named Croft; Pollen, a Racket publishing tool; Greenhouse, a recruiting product; Sprout Social. Farmhand is a common word; check it like the others. Still to do for each name: GitHub `srctool/<name>`, npm and crates.io under srctool, a Class 9 trademark search.

## History: Lathe (2026-11-24 to 2026-11-26)

Everything below records how **Lathe** was chosen before the rename, kept as it was.

## Criteria

The platform is meant for anyone to use and extend, so the name has to:
- be easy to say, spell and type as a CLI (`lathe`);
- work in plugin and package names;
- stay general, not suggest one kind of tool such as Git or an editor;
- not clash with Graft's own words (for example Shelves).

Fitting the Camouflage, Sinew and Graft family is a bonus, not a requirement.

## Candidates checked

| Name | Result |
|---|---|
| **Lathe** | chosen. Light overlap only (see below), and a personal story behind it. |
| Atelier | out: a direct competitor (a macOS workspace for code, Git review and agents) and a live Class 9 mark |
| Graphite | out: a major code review company in the same space, and too close to "Graft" |
| Shelve | out: clashes with Graft's Shelves feature |
| Rack | out: Ruby's Rack dominates developer searches |
| Armature | runner-up: least direct overlap (an agent-tooling product); trademark unchecked |
| Orchard, Trellis, Bench, Rootstock, Carapace | bare names taken everywhere; product conflicts not searched |
| Cradle, Vise, Gantry, Cabinet, Pegboard | suggested, not checked |

## Lathe checks (2026-11-24, first pass)

**Product conflicts**
- A small Go CLI called Lathe generates technical tutorials (MIT, different category).
- Macro Lathe Simulator, a CNC code editor app. Not a developer tool.

**Under srctool**

| Where | Result |
|---|---|
| GitHub `srctool/lathe` | free |
| npm `srctool-lathe`, `@srctool/lathe` | free |
| crates.io `srctool-lathe` | free |
| PyPI `srctool-lathe` | free |
| Homebrew formula `lathe` | free |
| `srctool.dev`, `.app`, `.io` | returned 404, may be free; not confirmed |

**Bare names** (they don't matter under srctool): npm, crates.io, PyPI, RubyGems and the GitHub org `lathe` are taken; `lathe.dev`, `lathe.app` and others are registered.

## Still to do

- [ ] Trademark search for "Lathe" in Class 9: USPTO, EUIPO, DJKI.
- [ ] Confirm the `srctool.*` domains, or use `lathe.srctool.com` or a page on `srctool.github.io`.
- [ ] Create `srctool/lathe` on GitHub to hold the name.
- [ ] Icon.

## Names for the first-party bits

Each srctool bit gets its own name (ADR-45). Graft is taken; the others are open.

| Bit | Candidates | Status |
|---|---|---|
| Git | **Graft** | chosen |
| Code | **Burin** (an engraver's fine cutting tool); also considered Chisel (crowded: a hardware design language), Awl | working name, 2026-11-26 |
| API tester | **Caliper** (measures a piece exactly); also considered Probe | working name; Hyperledger Caliper exists (a blockchain benchmark), check the overlap |
| Devices | **Jig** (holds a piece in place to work on it repeatedly); also considered Loupe | working name |

The workshop set matches Lathe's metaphor: the lathe holds the work, Burin shapes it, Caliper measures it, Jig holds devices steady, and Graft joins branches. Still to do for each: GitHub `srctool/<name>`, npm and crates.io under srctool, and a Class 9 trademark search.

