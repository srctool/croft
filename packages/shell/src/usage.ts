// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** Disk and memory for Settings: typed commands in the app, sample numbers in a browser. */

export interface SproutUsage {
  readonly id: string;
  readonly name: string;
  readonly version: string;
  readonly files: number;
  readonly previous_version: string | null;
  readonly previous: number;
  readonly data: number;
  readonly cache: number;
  readonly dev: boolean;
}

export interface Storage {
  readonly sprouts: readonly SproutUsage[];
  readonly fields: readonly { readonly id: string; readonly bytes: number }[];
  readonly tool_cache: number;
}

export interface MemoryReport {
  readonly total_mb: number;
  readonly croft_mb: number;
  readonly children_mb: number;
  readonly includes_webview: boolean;
  readonly budget_mb: number;
}

export interface Usage {
  storage(): Promise<Storage>;
  clearCache(sprout: string): Promise<void>;
  clearTools(): Promise<void>;
  removePrevious(sprout: string): Promise<void>;
  memory(): Promise<MemoryReport>;
  setBudget(mb: number): Promise<void>;
}

const commands = () => import("./bindings.ts").then((m) => m.commands);

export const appUsage: Usage = {
  // The generated types allow `null` for any number (a float could be NaN); sizes never are.
  storage: async () => {
    const report = await (await commands()).storageReport();
    return {
      tool_cache: report.tool_cache ?? 0,
      fields: report.fields.map((f) => ({ id: f.id, bytes: f.bytes ?? 0 })),
      sprouts: report.sprouts.map((s) => ({
        ...s,
        files: s.files ?? 0,
        previous: s.previous ?? 0,
        data: s.data ?? 0,
        cache: s.cache ?? 0,
      })),
    };
  },
  clearCache: async (sprout) => {
    await (await commands()).storageClearCache(sprout);
  },
  clearTools: async () => {
    await (await commands()).storageClearTools();
  },
  removePrevious: async (sprout) => {
    await (await commands()).storageRemovePrevious(sprout);
  },
  memory: async () => (await commands()).memoryReport(),
  setBudget: async (mb) => {
    await (await commands()).memorySetBudget(mb);
  },
};
