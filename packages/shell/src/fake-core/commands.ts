// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { Commands } from "../commands.ts";

/** `croft_core::commands::HOST_COMMANDS`; a test keeps the two the same. */
export const HOST_COMMANDS: readonly (readonly [id: string, title: string])[] = [
  ["croft.project.open", "Open Folder…"],
  ["croft.project.next", "Next Project"],
  ["croft.project.close", "Close Project"],
  ["croft.project.move", "Move Project to New Window"],
  ["croft.project.reveal", "Reveal Project in File Manager"],
  ["croft.field.new", "New Field…"],
  ["croft.field.newWindow", "New Window with Field…"],
  ["croft.field.duplicate", "Duplicate Field"],
  ["croft.field.edit", "Edit Field…"],
  ["croft.field.delete", "Delete Field…"],
  ["croft.sprout.add", "Add Sprout…"],
  ["croft.sprout.manage", "Install and Configure Sprouts…"],
  ["croft.notifications.show", "Show Notifications"],
  ["croft.settings.open", "Open Settings"],
  ["croft.settings.memory", "Open Settings › Memory"],
  ["croft.settings.keymap", "Open Settings › Keymap"],
  ["croft.palette.open", "Command Palette…"],
  ["croft.app.quit", "Quit Croft"],
  ["croft.window.close", "Close Window"],
];

export const fakeCommands: Commands = {
  list: async () =>
    HOST_COMMANDS.map(([id, title]) => ({ id, title, source: "Croft" })).sort((a, b) =>
      a.title.localeCompare(b.title),
    ),
};
