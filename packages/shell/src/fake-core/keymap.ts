// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { BoundKey, Conflict, Keymap, KeymapPage, KeymapRow } from "../keymap.ts";

/** A few of `croft_core::keymap`'s host commands, so the page works in a browser. */
const HOST: readonly (readonly [id: string, title: string, key: string])[] = [
  ["croft.sprout.next", "Next Sprout", "mod+alt+]"],
  ["croft.sprout.previous", "Previous Sprout", "mod+alt+["],
  ["croft.field.switch", "Switch Field…", "mod+alt+s"],
  ["croft.project.quickSwitch", "Switch Project…", "mod+p"],
  ["croft.palette.open", "Command Palette", "mod+shift+p"],
  ["croft.settings.open", "Open Settings", "mod+,"],
];

const RESERVED = ["mod+q", "mod+h", "mod+tab", "alt+f4"];

/** The same rules as the core on a small catalog: any key shared by two rows is a conflict. */
export function createFakeKeymap(): Keymap {
  let preset = "croft";
  // command → keys the user has now (defaults at first)
  const keys = new Map<string, string[]>(HOST.map(([id, , key]) => [id, [key]]));
  const handlers: ((field: string) => void)[] = [];

  const conflictsFor = (command: string, key: string): Conflict[] =>
    HOST.filter(([id]) => id !== command && keys.get(id)?.includes(key)).map(([id, title]) => ({
      command: id,
      title,
      source: "Croft",
      when: null,
    }));

  const page = (): KeymapPage => ({
    preset,
    presets: ["croft", "jetbrains", "vscode"],
    rows: HOST.map(([id, title, key]): KeymapRow => {
      const now = keys.get(id) ?? [];
      return {
        id,
        title,
        source: "Croft",
        sprout: null,
        when: null,
        scope: "anywhere",
        missing: false,
        keys: now.map(
          (k): BoundKey => ({
            key: k,
            scope: "anywhere",
            changed: k !== key,
            conflicts: conflictsFor(id, k),
          }),
        ),
      };
    }),
  });

  const norm = (key: string) => key.toLowerCase();
  return {
    page: async () => page(),
    check: async (_f, command, key) => ({
      key: norm(key),
      reserved: RESERVED.includes(norm(key)),
      conflicts: conflictsFor(command, norm(key)),
    }),
    bind: async (_f, command, key, _scope, replace) => {
      const k = norm(key);
      if (RESERVED.includes(k))
        throw {
          code: "croft-keymap-bind-reserved",
          message: `${k} is kept by the system and can't be set`,
        };
      const others = conflictsFor(command, k);
      if (others.length && !replace) {
        throw {
          code: "croft-keymap-bind-conflict",
          message: `${k} is used by Croft › ${others[0]?.title}`,
        };
      }
      for (const other of others)
        keys.set(
          other.command,
          (keys.get(other.command) ?? []).filter((x) => x !== k),
        );
      keys.set(command, [...(keys.get(command) ?? []).filter((x) => x !== k), k]);
      return page();
    },
    unbind: async (_f, command, key) => {
      keys.set(
        command,
        (keys.get(command) ?? []).filter((k) => k !== norm(key)),
      );
      return page();
    },
    reset: async (_f, command) => {
      for (const [id, , key] of HOST) if (!command || command === id) keys.set(id, [key]);
      return page();
    },
    setPreset: async (_f, next) => {
      preset = next;
      return page();
    },
    watch: async (handler) => {
      handlers.push(handler);
    },
  };
}
