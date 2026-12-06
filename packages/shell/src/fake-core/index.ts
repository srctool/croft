// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { Core } from "../core.ts";

/** In-memory answers to the core's typed commands, for `pnpm shell:dev`, Vitest and Playwright. */
export const fakeCore: Core = {
  appInfo: async () => ({ name: "Croft", version: "dev" }),
  shellReady: async () => {},
};
