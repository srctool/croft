// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { SettingsButton } from "../settings-buttons.ts";

/** The Settings tab's pages (Host Screens, Settings map) and how it writes numbers. */

export type SettingsPage =
  | "look"
  | "keymap"
  | "integrations"
  | "sprouts"
  | "permissions"
  | "options"
  | "general"
  | "appearance"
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
      ["integrations", "Integrations"],
      ["sprouts", "Sprouts"],
      ["permissions", "Permissions"],
      ["options", "Sprout options"],
    ],
  },
  {
    title: "Croft",
    pages: [
      ["general", "General"],
      ["appearance", "Appearance"],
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
  general: "There is nothing to set for Croft as a whole yet.",
  updates: "Updates are checked once releases of Croft exist.",
};

/** The buttons grouped by their sprout, in the order the sprouts first appear. */
export function bySprout(buttons: readonly SettingsButton[]): SettingsButton[][] {
  const groups = new Map<string, SettingsButton[]>();
  for (const button of buttons) {
    const own = groups.get(button.sprout) ?? [];
    own.push(button);
    groups.set(button.sprout, own);
  }
  return [...groups.values()];
}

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
