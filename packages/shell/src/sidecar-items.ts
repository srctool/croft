// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The helpers sprouts show in the status bar (`contributes.statusItems`, `kind = "sidecar"`,
 * srctool/croft#217). The core lists them with where each helper stands and the text of the
 * setting the item names; Start and Stop go to the core, and the item's command, if it has one,
 * runs the way a menu item does.
 */

import type { SidecarState } from "./sidecars.ts";
import type { SidecarItem } from "./status-bar/model.ts";

export interface SidecarItems {
  list(field: string): Promise<SidecarItem[]>;
  start(field: string, sprout: string): Promise<void>;
  stop(field: string, sprout: string): Promise<void>;
  /** Runs the item's command in its sprout (`commands.execute`). */
  run(field: string, command: string): Promise<void>;
}

const bindings = () => import("./bindings.ts");

const states: readonly SidecarState[] = ["sleeping", "running", "restarting", "crashed", "off"];

const stateOf = (state: string): SidecarState =>
  states.find((known) => known === state) ?? "sleeping";

export const appSidecarItems: SidecarItems = {
  list: async (field) =>
    (await (await bindings()).commands.sidecarStatusItems(field)).map((item) => ({
      sprout: item.sprout,
      sprout_name: item.sprout_name,
      part: item.part,
      id: item.id,
      label: item.label,
      command: item.command ?? null,
      text: item.text ?? null,
      running: item.running,
      state: stateOf(item.state),
    })),
  start: async (field, sprout) => {
    await (await bindings()).commands.sidecarStart(field, sprout);
  },
  stop: async (field, sprout) => {
    await (await bindings()).commands.sidecarStop(field, sprout);
  },
  run: async (field, command) => {
    await (await bindings()).commands.menuRun(field, command);
  },
};
