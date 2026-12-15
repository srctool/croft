// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { SproutUsage, Usage } from "../usage.ts";

const MB = 1024 * 1024;

/** Sample numbers that the Clear and Remove buttons change. */
export function createFakeUsage(): Usage {
  let sprouts: SproutUsage[] = [
    {
      id: "srctool.graft",
      name: "Graft",
      version: "0.2.0",
      files: 12 * MB,
      previous_version: "0.1.0",
      previous: 11 * MB,
      data: 2 * MB,
      cache: 40 * MB,
      dev: false,
    },
  ];
  let tools = 120 * MB;
  let budget = 600;
  const change = (id: string, patch: Partial<SproutUsage>): void => {
    sprouts = sprouts.map((s) => (s.id === id ? { ...s, ...patch } : s));
  };
  return {
    storage: async () => ({
      sprouts,
      fields: [{ id: "software", bytes: 3 * MB }],
      tool_cache: tools,
    }),
    clearCache: async (id) => change(id, { cache: 0 }),
    clearTools: async () => {
      tools = 0;
    },
    removePrevious: async (id) => change(id, { previous_version: null, previous: 0 }),
    memory: async () => ({
      total_mb: 16384,
      croft_mb: 84,
      children_mb: 0,
      includes_webview: false,
      budget_mb: budget,
    }),
    setBudget: async (mb) => {
      budget = Math.max(100, mb);
    },
  };
}
