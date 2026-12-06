// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The shell's only door to the core (ADR-58): typed commands and events. In the app they are the
 * generated `tauri-specta` bindings; in a browser (`pnpm shell:dev`, tests) the fake core answers.
 */

import { fakeCore } from "./fake-core/index.ts";

export interface AppInfo {
  readonly name: string;
  readonly version: string;
}

export interface Core {
  appInfo(): Promise<AppInfo>;
  shellReady(): Promise<void>;
}

export function getCore(): Core {
  if (!("__TAURI_INTERNALS__" in window)) return fakeCore;
  return {
    appInfo: async () => (await import("./bindings.ts")).commands.appInfo(),
    shellReady: async () => {
      await (await import("./bindings.ts")).commands.shellReady();
    },
  };
}
