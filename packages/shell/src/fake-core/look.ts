// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { defaultLook, type IconLook, type Looks } from "../look.ts";

/** The icon look in memory; every watcher stands for a window. */
export function createFakeLooks(): Looks {
  let look: IconLook = defaultLook;
  const watchers = new Set<(look: IconLook) => void>();
  return {
    get: async () => look,
    set: async (next) => {
      look = next;
      for (const watcher of watchers) watcher(next);
    },
    watch: async (handler) => {
      watchers.add(handler);
    },
  };
}
