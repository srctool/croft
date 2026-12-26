# What to check by hand on the release build

Nothing below was run in a real window or on a real Windows or Linux install: CI proves the code
and the tests, not the app on a screen. Check these on the release build and tell me what fails.

## Any system
1. **Start the app** from the installed build (not a dev run): it opens, the dock and the
   Settings page appear, and quitting and starting again keeps your fields.
2. **Settings › Options** (a sprout that declares settings, such as Tend after its next release):
   a number, a text, a path, a choice and a switch each show under the sprout's name; a change
   is kept after restarting Croft; a number outside its limits is refused with a message; the
   sprout's view hears the change at once (`settings.changed`).
3. **A sprout that moves between its workbench and its companion** (Farmhand after its next
   release): the move button focuses the sprout you were on and shows the companion beside it;
   "open my workbench" closes the companion and focuses the sprout.
4. **Agents** (Settings › Agents): an agent connected over MCP is listed under its own name and a
   tool call reaches the sprout with that agent's name (the chat name appears only when the
   agent says it).
5. **`projects.open` and worktrees** (Tend, Graft after their next releases): the worktree list of
   a repository is right (branch, current), and opening another worktree opens it as a project.
6. **A terminal that runs a command** (Tend): a tab started with a program and an environment runs
   it by itself, shows its output and reports its exit code.

## macOS
7. **Install from the `.dmg`**: drag to Applications, first start passes Gatekeeper the way the
   notes say, the Dock icon is the new one.
8. **The `croft` command-line archive**: unpack it, run `croft --version`, and start the MCP server
   from it; the version is the release's.

## Windows (new in this release; never run on a real PC)
9. **Install** with the `.exe` (NSIS) or the `.msi`: it installs, starts from the Start menu and
   uninstalls cleanly.
10. **Agent socket**: with Croft running, an MCP agent started with the `croft` archive's command
    connects (a named pipe, not a file); the call shows in Settings › Agents.
11. **Paths**: open a project on a drive other than `C:`; files open, and the project's address
    looks right.

## Linux (new in this release; never run on a real PC)
12. **Install** the `.deb`, or run the `AppImage` (`chmod +x` first): it starts, the window and
    Settings render, and the keychain prompt (Secret Service) works when a sprout stores a secret.
13. **The `croft` archive** runs the same as on macOS (item 8).
