// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The tab strip a sprout sends with `ui.setTabs` (FR-61), as the top bar draws it. */

export interface SproutTab {
  readonly id: string;
  readonly title: string;
  readonly dirty: boolean;
  readonly closable: boolean;
}

export interface SproutTabs {
  readonly tabs: readonly SproutTab[];
  readonly activeId: string | null;
}

/** Reads `ui.setTabs` params; the host already checked the limits, so a bad one reads as none. */
export function readTabs(params: Record<string, unknown>): SproutTabs {
  const list = Array.isArray(params.tabs) ? params.tabs : [];
  const tabs: SproutTab[] = [];
  for (const raw of list) {
    const tab = raw as Record<string, unknown>;
    if (typeof tab.id !== "string" || typeof tab.title !== "string") continue;
    tabs.push({
      id: tab.id,
      title: tab.title,
      dirty: tab.dirty === true,
      closable: tab.closable !== false,
    });
  }
  const active = typeof params.activeId === "string" ? params.activeId : null;
  return { tabs, activeId: tabs.some((t) => t.id === active) ? active : null };
}

export const tabsKey = (field: string, sprout: string): string => `${field}\n${sprout}`;

/** The tabs of the sprout in front, or `null` to keep Croft's project tabs. */
export function tabsInFront(
  all: ReadonlyMap<string, SproutTabs>,
  field: string | undefined,
  sprout: string | null,
): SproutTabs | null {
  return field && sprout ? (all.get(tabsKey(field, sprout)) ?? null) : null;
}

/** The tab to move to with an arrow key, wrapping at both ends. */
export function nextTab(ids: readonly string[], from: string, step: 1 | -1): string | null {
  const at = ids.indexOf(from);
  if (at < 0 || ids.length === 0) return null;
  return ids[(at + step + ids.length) % ids.length] ?? null;
}
