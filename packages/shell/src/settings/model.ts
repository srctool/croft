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

/** What each page is about, beyond its name, so the search finds it (FR-65). */
const PAGE_WORDS: Record<SettingsPage, string> = {
  look: "theme dark light density font colour color accent compact comfortable",
  keymap: "keyboard shortcuts keys bindings",
  integrations: "companions panels agents tools",
  sprouts: "install uninstall add remove tools dock",
  permissions: "allow deny access trust folders network",
  options: "preferences sprout settings",
  general: "start login startup window",
  appearance: "icons status bar",
  storage: "disk space cache files",
  memory: "ram freeze stop running live",
  agents: "mcp ai claude cursor",
  updates: "version release upgrade",
  about: "version licence license croft",
};

/** The pages whose name or subject contains every word of `query`; all of them for no query. */
export function filterGroups(query: string): typeof GROUPS {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  if (words.length === 0) return GROUPS;
  return GROUPS.map((group) => ({
    title: group.title,
    pages: group.pages.filter(([id, label]) => {
      const text = `${label} ${PAGE_WORDS[id]}`.toLowerCase();
      return words.every((w) => text.includes(w));
    }),
  })).filter((group) => group.pages.length > 0);
}

/** `croft://settings/<page>` (or just `<page>`) as a page, or `null` for anything else. */
export function parseSettingsLink(text: string): SettingsPage | null {
  const name = text.startsWith("croft://settings/") ? text.slice("croft://settings/".length) : text;
  return GROUPS.flatMap((g) => g.pages).find(([id]) => id === name)?.[0] ?? null;
}
