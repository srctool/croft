---
tags: [croft, foundations, agents, mcp]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 12 - Agents and MCP

The author codes through agents (Claude Code, Claude Desktop, Cursor). Croft lets those agents use what sprouts can do, through **one local MCP server run by the host**. Sprouts add tools to it; they don't run servers of their own ([ADR-28](../03%20-%20Project/02%20-%20Decisions.md)).

## Shape

```mermaid
flowchart LR
    AGENT["agent (Claude Code, Claude Desktop, Cursor)"] -- "MCP over stdio" --> SHIM["croft mcp (small CLI)"]
    SHIM -- "local socket + token" --> HOST["Croft host: MCP router + permission broker"]
    HOST --> DEV["Greenhouse tools"]
    HOST --> GRAFT["Graft tools"]
    HOST --> OTHER["any sprout's tools"]
```

- **`croft mcp`** is what an agent is configured to run. It connects to the running Croft over a local socket (a named pipe on Windows) with a per-user token, and starts Croft if it isn't running.
- The host lists the tools of the **enabled sprouts in the agent's field**, routes each call to the sprout, and checks it like any other call.
- An agent sees tools named by sprout: `devices_screenshot`, `graft_review_feedback`.

## Sprouts contribute tools

```toml
[[contributes.mcpTools]]
name = "screenshot"            # exposed as devices_screenshot
part = "capture"
title = "Take a screenshot of a running device"
kind = "read"                  # read | act
input = "schemas/screenshot.json"
```

| `kind` | Means | Default approval |
|---|---|---|
| `read` | looks only: lists, screenshots, logs, diffs | allowed once the agent is connected |
| `act` | changes something: taps, typing, installing, staging, committing | asks the first time per session, then remembered for that session |

A tool belongs to a part, so turning the part off removes the tool.

## Connecting an agent

| Step | Detail |
|---|---|
| Settings → Agents → **Connect an agent** | shows the line to add to Claude Code, Claude Desktop or Cursor, with copy buttons ("Add to Cursor" where the agent supports it) |
| First call | Croft shows which agent connected and which field it sees; the user allows or blocks it |
| Per field | each field has its own list of allowed agents and tools; a Streaming field's tools are never offered to a coding agent unless the user allows it |
| Activity | a log of every tool call: agent, tool, time, result; the dock shows a small badge while an agent is acting |
| Stop | one button disconnects every agent |

**Inside Croft:** [Farmhand](../02%20-%20Sprouts/05%20-%20Farmhand.md) connects its Claude Code sessions to `croft mcp` on its own, so there's nothing to set up there. Its sessions show in the activity log as "Farmhand · <profile>" (ADR-49).

## Rules

- **Local only.** The socket isn't reachable from the network; the token is in the OS keychain. Agents on other machines aren't supported in 1.0 (ADR-31).
- **Server only, for now.** Croft serves tools to agents; acting as an MCP **client** (sprouts using external MCP servers) comes after 1.0.
- **The broker still applies.** A tool can't do more than its sprout's approved permissions.
- **Screens and logs are data.** What a tool returns (a screenshot, a log line) may contain text from apps; agents must treat it as content, not instructions. Croft marks tool results as untrusted output.
- **No hidden actions.** `act` tools show in the activity log and, for device input, as a highlight on the device view.

## First tools

| Sprout | Tools |
|---|---|
| Greenhouse | `list`, `start`, `screenshot`, `tap`, `swipe`, `type`, `press_button`, `launch_app`, `logs` ([Greenhouse](../02%20-%20Sprouts/04%20-%20Greenhouse.md)) |
| Graft | `status`, `diff`, `review_feedback`, `stage`, `commit`, `shelve` (from Graft's MCP design) ([Graft](../02%20-%20Sprouts/01%20-%20Graft.md)) |
| Tend | `open_file`; `tend_run`, `tend_output`, `tend_input`, `tend_stop`; with `run-debug`: `tend_run_config`, `tend_debug`, `tend_debug_state`, `tend_breakpoint`; with `lsp`: `tend_problems` (ADR-59) |
| Pollen | `send_request`, `list_requests` |

## Open questions

- [x] Agents on another machine: local only for 1.0 (2026-11-26, ADR-31).
- [x] Croft as an MCP client: after 1.0 (2026-11-26, ADR-31).
