---
tags: [croft, sprouts, code]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 02 - Tend

> [!TIP]
> **Development docs**
> This note is the summary. The development-ready docs (requirements, architecture, protocol, UI specification, development, roadmap, decisions) are in Tend.

> [!NOTE]
> **One sentence**
> **Tend**, the code sprout, is the coding workbench: text editor, terminal, run and debug, tests and language support, each a part the user can pick at install and turn on or off later.

**Light first.** The author codes mostly through agents (Claude Code, in Croft through [Farmhand](05%20-%20Farmhand.md)) and uses Croft to review, so Tend starts with what review needs: the editor, a terminal and git marks (L5). Language servers, debugging, tests and language extensions come later ([ADR-26](../03%20-%20Project/02%20-%20Decisions.md)).

Focusing Tend in the dock shows the file tree, editor tabs, and the bottom panel with terminal and run output ([Container](../01%20-%20Foundations/07%20-%20Container.md)).

## Parts

| Part | Default | Needs | Gives | Permissions | When |
|---|---|---|---|---|---|
| `editor` | required | | open, edit, save; tabs, split; find and replace; multiple cursors; syntax highlighting | `fs` project | L5 |
| `terminal` | on | | integrated terminals in the bottom panel, one per project root; xterm.js in the view over the host's PTY, no sidecar | `terminal` | L5 |
| `run-debug` | on | `editor` | run configurations, breakpoints, step, variables, call stack (Debug Adapter Protocol) | `process` user-approved | later |
| `tests` | on | `editor` | test tree, run all / file / at cursor, rerun failed, results with links to code | `process` the build tools | later |
| `lsp` | off | `editor` | completion, go to definition, hover, diagnostics through language servers | `process` the configured servers | later |
| `git-gutter` | on | `editor` | changed-line marks, from any sprout that provides `scm` (Graft) | none | L5 |

Parts are explained in [Plugin Model](../01%20-%20Foundations/03%20-%20Plugin%20Model.md).

## Editor component

| Option | For | Against |
|---|---|---|
| **CodeMirror 6** | small, modular, MIT; good accessibility; easy to theme from Camouflage's `--camo-*` tokens and Atom One syntax colors (ADR-37) | fewer IDE features built in; LSP client added separately |
| Monaco | VS Code's editor; rich features out of the box | heavy; built for one app's layout; harder to theme and to fit in a sandboxed view |

**Decided:** CodeMirror 6, themed from Camouflage's tokens and Atom One syntax colors (ADR-32).

## Run, debug and tests

- **Debugging** speaks the **Debug Adapter Protocol**, so existing adapters work (for example for Node, Python, Rust and the JVM). The sidecar starts the adapter.
- **Tests** use framework adapters through the `testFramework` provider ([Projects and Events](../01%20-%20Foundations/04%20-%20Projects%20and%20Events.md)):

  | Adapter step | Example (Gradle) |
  |---|---|
  | Detect | `build.gradle.kts` in a root |
  | Discover | list test classes and methods |
  | Run | `./gradlew test --tests …` |
  | Parse | JUnit XML from `build/test-results` |

  First adapters: JUnit XML (Gradle, Maven), `cargo test`, Jest and Vitest, `flutter test`. A generic adapter runs any command that writes JUnit XML or TAP.
- Run configurations are saved in the project (`.croft/code/run.toml`), so the team shares them.

## Runs started by an agent

Farmhand's agent runs builds, apps, servers and tests **in Tend**, so you see them live, can type into them and stop them ([ADR-59](../03%20-%20Project/02%20-%20Decisions.md)).

| Tool (MCP, ADR-28) | Kind | Part | Does |
|---|---|---|---|
| `tend_run` | act | `terminal` | runs a command in a new terminal tab named after the chat; returns a run id |
| `tend_output` | read | `terminal` | the run's output so far, or its last lines |
| `tend_input` | act | `terminal` | types into the run (`r` for Flutter's hot reload, `q` to quit) |
| `tend_stop` | act | `terminal` | stops the run |
| `tend_run_config` | act | `run-debug` | starts a saved run configuration |
| `tend_debug` | act | `run-debug` | starts a debug session |
| `tend_debug_state` | read | `run-debug` | where it's paused, the call stack and variables |
| `tend_breakpoint` | act | `run-debug` | sets or removes a breakpoint |
| `tend_problems` | read | `lsp` | current diagnostics |

| In Tend | Shows |
|---|---|
| **Agent terminal tabs** | marked with Farmhand's icon and the chat's name ("Farmhand · Fix login"), with a line "Started by Farmhand. You can type here." and **Stop** |
| **Debug sessions** | the normal debug toolbar; you and the agent share it, and the agent's breakpoints are marked |
| **Mirror tab** | "Farmhand · <chat> (mirror)": commands Claude ran with its own shell, copied after they finish, read-only |
| **Terminal companion** | Tend's terminal on the companion rail (ADR-54): it opens beside Farmhand when the agent starts a run, so you watch the output from the chat |

`act` tools ask the first time in a session, or are allowed for the project in Settings › Tend › Integrations › Farmhand.

## Language extensions

Most of what a VS Code language extension does is start a **language server** (LSP) and a **debug adapter** (DAP). The `lsp` and `run-debug` parts speak both directly, so a language needs only a **language extension**: an extension of Tend's `srctool.tend/language@1` interface ([Plugin Model](../01%20-%20Foundations/03%20-%20Plugin%20Model.md), ADR-35), which says how to start its servers and adds the few features specific to it. They're listed under Tend → Extensions.

| Extension | Language server | Debugger | Adds |
|---|---|---|---|
| **Flutter / Dart** (first) | built into the Dart SDK (`dart language-server`) | built in (`flutter debug_adapter`) | device picker from the [Greenhouse](04%20-%20Greenhouse.md), hot reload and hot restart through DAP custom requests, `pubspec.yaml` actions |
| Rust | `rust-analyzer` | CodeLLDB or `lldb-dap` | cargo commands |
| Kotlin | JetBrains' Kotlin language server (still early) | community adapters, limited | Gradle tasks |
| TypeScript | `typescript-language-server` | `js-debug` | npm scripts |

- Servers are downloaded on demand into Croft's tool cache, never bundled ([Performance](../01%20-%20Foundations/11%20-%20Performance.md)).
- An extension declares its expected memory; language servers are often the heaviest thing running.
- **Kotlin is the weak spot.** Android and multiplatform work still needs Android Studio or IntelliJ; Tend doesn't try to replace them.

## Why not VS Code extensions

Running VS Code extensions was considered and is a **non-goal** ([ADR-26](../03%20-%20Project/02%20-%20Decisions.md)):

| Cost | Detail |
|---|---|
| **A second platform** | extensions run in a Node.js extension host against the large `vscode` API (editors, workspace, languages, debug, tree views, webviews, tasks, SCM). Re-implementing it is years of work, as Eclipse Theia shows, and extensions still break on details. |
| **A bundled runtime** | the extension host needs Node.js, against ADR-22. |
| **Where to get them** | Microsoft's Marketplace terms limit it to Microsoft's products, so Open VSX would be the source, and some key Microsoft extensions (Pylance, C# Dev Kit) are licensed for VS Code only. |
| **Memory** | an extension host commonly grows to a few hundred MB with many extensions, before their language servers. Croft would end up near VS Code's footprint whenever Tend is open. |

Language extensions get most of the value at a fraction of the work and memory. A third party may still build a VS Code extension host as its own sprout; the plugin model allows it, srctool won't build it.

## Scope

Deep language work (refactoring across a codebase, profiling) stays in a full IDE. Tend is for the work around review: read, fix, and later run, test and debug.

## Contributions

| Kind | Items |
|---|---|
| Workbench | file tree on; main: editor tabs; bottom: terminal, output, problems; side: tests, run |
| Openers | text files by extension, ranked low so specialised sprouts win (Pollen gets `*.http`) |
| Commands | `code.save`, `code.find`, `code.run`, `code.debug`, `code.test.runFailed` |
| MCP tools | `tend_run`, `tend_output`, `tend_input`, `tend_stop`; with `run-debug`: `tend_run_config`, `tend_debug`, `tend_debug_state`, `tend_breakpoint`; with `lsp`: `tend_problems` (ADR-59) |
| Companion | **Terminal**: the bottom panel's terminals beside any sprout it integrates with (Farmhand) |
| Views | TypeScript: CodeMirror, xterm.js, the tests and run panels |
| Sidecar | Rust, small: debug adapters, language servers, test commands and report parsing; only started when `run-debug`, `tests` or `lsp` is on |

## Open questions

- [x] CodeMirror 6 (2026-11-26, ADR-32).
- [x] `lsp` in 1.0? No: L5 ships highlighting only (L4 before ADR-49); `lsp`, `run-debug` and `tests` come later with language extensions (2026-11-26, ADR-26).
- [x] Agent runs, builds and debugging happen in Tend through its MCP tools, with a Terminal companion beside Farmhand (2026-11-29, ADR-59).
- [x] `tests` stays a part of Tend (2026-11-26, ADR-32).
