---
tags: [croft, sprouts, agents]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 05 - Farmhand

> [!TIP]
> **Development docs**
> This note is the summary. The development-ready docs (requirements, architecture, protocol, UI specification, development, roadmap, decisions) are in Farmhand.

> [!NOTE]
> **One sentence**
> **Farmhand** is the agent chat sprout. It's a chat like the Claude desktop Code tab, inside Croft. It runs the user's own **Claude Code**, so every chat is a normal Claude Code session that you can resume later in the terminal or in Claude desktop.

On a croft, the farmhand is the help who does the work while you decide what gets done. Farmhand is the **first sprout** to join Croft (L3, ahead of Graft; [ADR-49](../03%20-%20Project/02%20-%20Decisions.md)). Drawn on the [Farmhand page of the mockup](https://claude.ai/artifact/K9JfSHbLPCuiBt3TVjUdpJ#page-farmhand).

## What it is, and what it isn't

| Farmhand does | Farmhand leaves to |
|---|---|
| prompting: the chat, the session list, attachments, slash commands | **Graft**: looking at the changes (diffs), staging, commits, review |
| shows what the agent is doing: tool calls, permission requests, plans, tasks | **Tend**: editing a changed file by hand |
| the session panel: environment, context, connectors, outputs | **Greenhouse** and **Pollen**: devices and API calls, which the agent reaches through Croft's MCP tools |
| switching between Claude Code profiles (personal, work) | |

**Changes are looked at in Graft.** Farmhand shows no diffs. A changed file appears under **Outputs** in the session panel, and clicking it opens **its diff in Graft**, because Graft is where changes are read, staged and committed. **Review in Graft** opens all of the chat's changes there at once. "Open file" in a row's menu opens it in Tend for a hand edit. All of this goes through openers ([Projects and Events](../01%20-%20Foundations/04%20-%20Projects%20and%20Events.md)), so Farmhand never calls Graft or Tend directly.

Until Graft is installed (Farmhand joins at L3, Graft at L4), a click offers to install Graft, and Outputs still lists the files with their line counts. Farmhand stays small and each tool lives in one place.

## How it works

```mermaid
flowchart LR
    VIEW["Farmhand view: chat, sessions, session panel"] -- "JSON-RPC" --> SIDE["Farmhand sidecar (Rust)"]
    SIDE -- "spawns, stream-json over stdio" --> CC["claude (the user's installed Claude Code)"]
    CC -- "reads and writes" --> STORE[("profile folder: settings, MCP servers, sessions as JSONL")]
    CC -- "MCP" --> MCP["croft mcp: tools from Tend, Graft, Pollen, Greenhouse"]
    CC -- "permission requests" --> SIDE
    SIDE -- "permission prompt (H18)" --> HOST["Croft host"]
```

- **It runs the user's own `claude`.** The sidecar starts Claude Code in headless mode, with `stream-json` input and output, once per chat. To continue a chat it uses `--resume <session id>`. Farmhand never ships its own model client and never handles a login: Claude Code keeps its own sign-in.
- **Sessions are Claude Code's own files.** Claude Code saves each chat as JSONL under its profile folder (`projects/<project path>/<session id>.jsonl`). Farmhand reads that list for its session list and adds nothing of its own besides a pin or a title it keeps in its own settings. So a chat started in Farmhand can be resumed with `claude --resume`, and the reverse works too.
- **Croft's tools are passed in.** Each session gets `croft mcp` as an extra MCP server, so the agent can use the tools of the enabled sprouts in this field: take a Greenhouse screenshot, read Graft's review feedback, send a Pollen request ([Agents and MCP](../01%20-%20Foundations/12%20-%20Agents%20and%20MCP.md)).
- **One way to say yes.** Claude Code's permission requests (run this command, edit that file) are shown as Croft's permission prompt, with Claude Code's own answers: allow once, allow for this session, or deny. The rules the user saved in Claude Code still apply.

> [!WARNING]
> **To check with a spike**
> - Does the **Claude desktop Code tab** list a session that Farmhand started? Claude desktop is expected to read the same local store, but this isn't confirmed. Resuming from the terminal (`claude --resume`) is expected to work, because it's the same file.
> - Which Claude Code version first has every flag Farmhand needs. Farmhand checks `claude --version` at start and says which version it needs.

## Profiles

You keep separate Claude Code setups, for example **personal** and **work**: different sign-ins, settings, MCP servers and chat histories. In Claude Code a setup is a **config folder**: `~/.claude` by default, or another one chosen with the `CLAUDE_CONFIG_DIR` environment variable.

| | |
|---|---|
| **A Farmhand profile** | a name, an icon and a config folder. Personal → `~/.claude`, Work → `~/.claude-work`. |
| **Switching** | a profile menu at the top of the session list, or keys: `mod+alt+P` opens the profile picker, and each profile can get its own key (for example `ctrl+alt+1` Personal, `ctrl+alt+2` Work) in Settings › Keymap. Switching shows that profile's sessions; new chats start with that profile. A running chat keeps the profile it started with. |
| **Per field** | each field picks a default profile, so the Work field opens with the Work profile ([Fields](../01%20-%20Foundations/10%20-%20Fields.md)). |
| **Sign-in** | done in Claude Code, per profile (`claude` in a terminal with that profile's folder). Farmhand only shows whether the profile is signed in and which account it uses. |
| **History** | stays in the profile's folder. Chats from the Work profile resume in Claude Code only with the same `CLAUDE_CONFIG_DIR`. Claude desktop only shows the history of the profile it uses. |
| **Export** | a field export includes the profile names and folders, never sign-ins or chats. |

## In the window, as a workbench or a companion

Farmhand belongs to the **window**, not to a field (`scope = "window"`, [ADR-62](../03%20-%20Project/02%20-%20Decisions.md)): switching fields or projects never stops a running chat.

| Mode | Where | When |
|---|---|---|
| **Workbench** | left dock; the full layout (session list, chat, session panel) | managing many chats, reading long ones |
| **Companion** | right rail, beside the focused sprout (Tend, Graft, Bonsai…), like a chat panel next to the editor | asking while you work; the session list collapses to a chat picker at the top |

One button in Farmhand's header (or `⌥⌘I`) moves it between the two; the same chats, scroll and draft come along.

**Agent profile and workspace are separate.** Each chat is pinned to an **(agent profile, project folder)** pair, shown on its tab ("Work · shop_app"). Switching field or project in the window changes what *new* chats use, not running ones.

| Rule | |
|---|---|
| **Isolation** | a chat reaches only its own project folder and the MCP tools of sprouts enabled for that project's field; a Work chat never gets a Personal project, and the other way round |
| **Handoff** | "Hand off to…" in a chat's menu: pick files (a compiled `.bonsai`, an exported `.svg`) and write a note; choose the target chat or start one with another profile and folder; the files are copied into the target project only after you confirm where |
| **Default profile** | the field's default (ADR-49) is used for **new** chats |

## Layout

```
┌ dock ┬ side ───────────────┬ main ───────────────────────────────┬ session ──────────┐
│      │ [● Work ▾]  [+ New] │ Fix login redirect          ⋯       │ Environment       │
│      │ ── Today ────────── │                                     │  ▭ This computer  │
│      │ ● Fix login redirect│  you: the redirect after login…     │  ▢ croft · /Vol…  │
│      │   Add order tests   │  ▸ Read  src/auth/login.ts          │  ▢ api            │
│      │ ── Yesterday ────── │  ▸ Bash  npm test (12 passed)       │ Context     14% ▬ │
│      │   Review PR feedback│  Claude: the redirect used …        │ Connectors  ›     │
│      │                     │  ┌ Allow `npm run build`? ────────┐ │  croft · github   │
│      │                     │  └ Once · This session · Deny ─────┘ │ Outputs           │
│      │                     │ ┌───────────────────────────────┐   │  ◇ login.ts   +12 │
│      │                     │ │ Ask Claude…   @ /   [Opus ▾] ↑│   │  ◇ login.test +40 │
└──────┴─────────────────────┴─────────────────────────────────────┴───────────────────┘
```

| Area | Holds |
|---|---|
| **Side** (replaces the file tree) | profile menu, New chat, sessions of this project grouped by day, with a dot for a running chat and a mark for one that waits for you; search |
| **Chat** | your messages and Claude's replies; each tool call as one collapsed row (Read, Edit, Bash…), which opens to show its input and result; plans and task lists as checklists; permission requests inline |
| **Prompt box** | text with `@` for files of the project and `/` for Claude Code's slash commands and skills; attach files or images; model and effort menus; Send and Stop |
| **Session panel** (right, can be hidden) | the same sections as the Claude desktop Code tab, below |

### The session panel

| Section | Shows | Click does |
|---|---|---|
| **Environment** | where it runs (this computer), the working folder and any added folders | reveal a folder in the file tree; add a folder |
| **Context** | how much of the context window is used, as a percent and a bar | show what fills it; compact |
| **Connectors** | the MCP servers in this session (Croft's own, and the profile's), with ones that need a sign-in marked | list each server's tools; turn one off for this session |
| **Outputs** | files the agent created or changed, with lines added and removed; artifacts it published | a file: its diff in Graft; Review in Graft: all of the chat's changes; the row menu: Open file in Tend |

Remote control and cloud sessions are left out of 1.0.

## Functions

| Function | Part | When |
|---|---|---|
| chat with Claude Code in a project; stream replies; stop | `chat` | 1.0 |
| session list per project and profile; resume, rename, pin, search | `chat` | 1.0 |
| tool calls, plans and tasks shown in the chat | `chat` | 1.0 |
| permission requests as Croft prompts | `chat` | 1.0 |
| `@` files, `/` commands and skills, attachments, model and effort | `chat` | 1.0 |
| session panel: environment, context, connectors, outputs | `session-panel` | 1.0 |
| profiles: switch, default per field, sign-in status | `profiles` | 1.0 |
| Croft's MCP tools passed to every session | `chat` | 1.0 |
| several chats running at once, with dock badges when one waits | `chat` | 1.0 |
| other agent CLIs through adapters | | later |
| remote and cloud sessions | | later |

## Parts

| Part | Default | Gives |
|---|---|---|
| `chat` | required | sessions, the chat, the prompt box, permission prompts |
| `session-panel` | on | the panel on the right |
| `profiles` | on | more than one Claude Code profile |

## Contributions

| Kind | Items |
|---|---|
| Views | `sessions` (side), `chat` view type (main), `session-panel` (right) |
| Commands | `farmhand.newChat`, `farmhand.resume`, `farmhand.stop` |
| Menus | a **Farmhand** menu while it's focused: New Chat, Resume a Chat…, Stop, Profile ▸, Model ▸, Effort ▸, Review Changes in Graft, Open the Chat in a Terminal; Session Panel in View ([App Menu](../01%20-%20Foundations/15%20-%20App%20Menu.md)) |
| Switchers | `profile`: Switch profile… (`mod+alt+P`), next and previous, and Switch to <profile> for each profile, with no keys until you set them ([Keymap](../01%20-%20Foundations/14%20-%20Keymap.md)) |
| Run in Tend | with Tend on, Claude Code is told (via `--append-system-prompt`) to use Tend's `tend_*` tools for builds, runs, servers, tests and logs, so they show live in Tend and in its Terminal companion beside the chat; other shell commands are mirrored into a read-only Tend tab. Both can be turned off under Integrations (ADR-59). |
| Interfaces | `recommends = ["devices", "scm", "terminal"]`: with Greenhouse on, its chats get device tools and the device companion shows beside it; with Graft on, outputs open as diffs (ADR-53) |
| Context actions | "Ask Farmhand about this" on files and selections in Tend; "Send to Farmhand" on Graft's review comments |
| Start actions | "Start a chat" on the field-ready screen |
| Sidecar | Rust: finds `claude`, runs one process per chat, streams events, reads the session store |
| Permissions | `process`: run `claude`; `fs`: read the profile folders (session list), read the project; `env`: set `CLAUDE_CONFIG_DIR` for the child process |

## Claude only, for 1.0

Farmhand 1.0 works with **Claude Code only** and lives in its own repository, `srctool/farmhand` (MPL-2.0, ADR-21, ADR-34). The sidecar keeps the Claude Code specifics in one module, so another agent CLI could be added later as an adapter, but no shared agent interface is published before 1.0.

## Terms

Farmhand never asks for a key or a password: the sign-in stays in the user's own Claude Code. Before listing Farmhand on the sprouts website, read Anthropic's current terms for tools that drive Claude Code, and say clearly that Farmhand is not made by Anthropic (no Anthropic or Claude logos; "works with Claude Code").

## Open questions

- [x] Name: Farmhand (2026-11-28, ADR-49).
- [x] Claude Code only for 1.0, in its own repository (2026-11-28, ADR-49).
- [x] No diffs in Farmhand: changes are looked at in Graft; Tend only for a hand edit (2026-11-28, ADR-49).
- [x] Profiles are Claude Code config folders, with a default per field (2026-11-28, ADR-49).
- [ ] Spike: does the Claude desktop Code tab list sessions started from Farmhand?
- [ ] Spike: the oldest Claude Code version that has every flag Farmhand needs.
- [ ] Name check for Farmhand (GitHub `srctool/farmhand`, npm, crates.io, trademark).
