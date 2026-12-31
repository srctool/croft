// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The shell's side of `croft-core::dock`: typed commands and one event in the app. */

export interface DockPrefs {
  readonly order: string[];
  /** The sprout button's place as fractions of the window; `null` until it was moved. */
  readonly x: number | null;
  readonly y: number | null;
}

export interface DockItem {
  readonly id: string;
  readonly name: string;
  readonly dev: boolean;
  /** SVG source, or `null` to draw the initial. */
  readonly icon: string | null;
  /** SVG source of the color tile art, if the sprout has any. */
  readonly iconArt: string | null;
  /** Whether the sprout works only while a project is open (`[field] needsProject`). */
  readonly needsProject: boolean;
}

export interface DockState {
  readonly prefs: DockPrefs;
  readonly items: readonly DockItem[];
}

export const emptyDock: DockState = {
  prefs: { order: [], x: null, y: null },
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
  state: async (field) => {
    const dock = await (await commands()).dockState(field);
    const items = dock.items.map(({ icon_art, needs_project, ...item }) => ({
      ...item,
      icon: item.icon ?? null,
      iconArt: icon_art ?? null,
      needsProject: needs_project,
    }));
    return { prefs: dock.prefs as DockPrefs, items };
  },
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
