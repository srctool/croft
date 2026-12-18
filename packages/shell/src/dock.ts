// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The shell's side of `croft-core::dock`: typed commands and one event in the app. */

/** The window edge a docked dock sits at. */
export type DockEdge = "left" | "right" | "top" | "bottom";

export interface DockPrefs {
  readonly floating: boolean;
  readonly auto_hide: boolean;
  /** Names beside the icons; collapsed, the rail shows icons only. */
  readonly expanded: boolean;
  readonly order: string[];
  /** The floating bar's place as fractions of the window; `null` until it was moved. */
  readonly x: number | null;
  readonly y: number | null;
  readonly edge: DockEdge;
}

export interface DockItem {
  readonly id: string;
  readonly name: string;
  readonly dev: boolean;
  /** SVG source, or `null` to draw the initial. */
  readonly icon: string | null;
}

export interface DockState {
  readonly prefs: DockPrefs;
  readonly items: readonly DockItem[];
}

export const emptyDock: DockState = {
  prefs: {
    floating: false,
    auto_hide: false,
    expanded: false,
    order: [],
    x: null,
    y: null,
    edge: "left",
  },
  items: [],
};

export interface Dock {
  state(field: string): Promise<DockState>;
  save(field: string, prefs: DockPrefs): Promise<void>;
  /** Turns a sprout off in one field; its settings and data stay. */
  disable(field: string, id: string): Promise<void>;
  uninstall(id: string): Promise<void>;
  /** Calls `handler` when a sprout was installed, turned off or removed, in any window. */
  watch(handler: () => void): Promise<void>;
}

const bindings = () => import("./bindings.ts");
const commands = async () => (await bindings()).commands;

export const appDock: Dock = {
  state: async (field) => (await (await commands()).dockState(field)) as DockState,
  save: async (field, prefs) => {
    await (await commands()).dockSave(field, prefs);
  },
  disable: async (field, id) => {
    await (await commands()).sproutsDisable(field, id);
  },
  uninstall: async (id) => {
    await (await commands()).sproutsUninstall(id);
  },
  watch: async (handler) => {
    await (await bindings()).events.sproutsChanged.listen(() => handler());
  },
};
