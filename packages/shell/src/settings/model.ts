// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The Settings tab's pages (Host Screens, Settings map) and how it writes numbers. */

export type SettingsPage =
  | "look"
  | "keymap"
  | "sprouts"
  | "permissions"
  | "general"
  | "storage"
  | "memory"
  | "agents"
  | "updates"
  | "about";

export const GROUPS: readonly {
  readonly title: string;
  readonly pages: readonly (readonly [SettingsPage, string])[];
}[] = [
  {
    title: "This field",
    pages: [
      ["look", "Look"],
      ["keymap", "Keymap"],
      ["sprouts", "Sprouts"],
      ["permissions", "Permissions"],
    ],
  },
  {
    title: "Croft",
    pages: [
      ["general", "General"],
      ["storage", "Storage"],
      ["memory", "Memory"],
      ["agents", "Agents"],
      ["updates", "Updates"],
      ["about", "About"],
    ],
  },
];

/** Pages that aren't built yet, and what will be there. */
export const LATER: Partial<Record<SettingsPage, string>> = {
  keymap: "Keys can be changed once sprouts register commands.",
  sprouts: "Installed sprouts and their parts will be listed here.",
  permissions: "What each sprout may do will be listed here once sprouts can run.",
  general: "There is nothing to set for Croft as a whole yet.",
  agents: "Agents connect once Croft serves its tools to them.",
  updates: "Updates are checked once releases of Croft exist.",
};

export function formatBytes(bytes: number): string {
  const units = ["B", "KB", "MB", "GB"];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit++;
  }
  return `${unit === 0 || value >= 10 ? Math.round(value) : value.toFixed(1)} ${units[unit]}`;
}

/** A sprout that is live or frozen (`lifecycle`). */
export interface RunningSprout {
  readonly id: string;
  readonly name: string;
  readonly state: "live" | "frozen";
  readonly mb: number;
  /** Never frozen: it has no `saveState`, or it declares `keepAlive`. */
  readonly alwaysLive?: boolean;
  /** Has the window's focus, so it can't be frozen or stopped. */
  readonly focused?: boolean;
}
