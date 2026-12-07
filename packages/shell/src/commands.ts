// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The commands the palette offers, from the core's registry (a copy of it in a browser). */

export interface CommandInfo {
  readonly id: string;
  readonly title: string;
  /** The group it is listed in: Croft, or a sprout's name. */
  readonly source: string;
}

export interface Commands {
  /** Grouped by source, Croft first. */
  list(): Promise<CommandInfo[]>;
}

export const appCommands: Commands = {
  list: async () => (await import("./bindings.ts")).commands.commandsList(),
};
