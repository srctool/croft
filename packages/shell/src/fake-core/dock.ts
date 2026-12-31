// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { type Dock, type DockPrefs, emptyDock } from "../dock.ts";
import type { InstalledSprout } from "../install.ts";
import { fakeIcons } from "./icons.ts";

/** The dock over the fake installer's list, with the core's ordering rule. */
export function createFakeDock(
  installed: Record<string, InstalledSprout[]>,
): Dock & { changed(): void; onUninstall(handler: (id: string) => void): void } {
  const prefs = new Map<string, DockPrefs>();
  const watchers = new Set<() => void>();
  /** Who else keeps a record of a sprout, to drop it when the sprout is uninstalled. */
  const forgetters = new Set<(id: string) => void>();
  const changed = (): void => {
    for (const watcher of watchers) watcher();
  };
  return {
    changed,
    onUninstall: (handler) => {
      forgetters.add(handler);
    },
    state: async (field) => {
      const kept = prefs.get(field) ?? emptyDock.prefs;
      const place = (id: string): number => {
        const at = kept.order.indexOf(id);
        return at < 0 ? kept.order.length : at;
      };
      return {
        prefs: kept,
        items: (installed[field] ?? [])
          .map((s) => ({
            id: s.id,
            name: s.name,
            dev: s.dev,
            needsProject: true,
            ...fakeIcons(s.name),
          }))
          .sort((a, b) => place(a.id) - place(b.id)),
      };
    },
    save: async (field, next) => {
      prefs.set(field, next);
    },
    disable: async (field, id) => {
      installed[field] = (installed[field] ?? []).filter((s) => s.id !== id);
      changed();
    },
    uninstall: async (id) => {
      for (const field of Object.keys(installed)) {
        installed[field] = (installed[field] ?? []).filter((s) => s.id !== id);
      }
      for (const forget of forgetters) forget(id);
      changed();
    },
    watch: async (handler) => {
      watchers.add(handler);
    },
  };
}
