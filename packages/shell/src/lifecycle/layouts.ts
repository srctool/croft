// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** Workbench layouts (ADR-68): which view is shown in which area. */

export type Area = "side" | "main" | "bottom";

export interface Layout {
  readonly id: string;
  readonly title: string;
  /** `area:viewId` entries, such as `side:folders`. */
  readonly views: readonly string[];
}

/** Where each view of a layout goes; a view the layout doesn't list isn't shown. */
export function placements(layout: Layout | undefined): ReadonlyMap<string, Area> {
  const placed = new Map<string, Area>();
  for (const entry of layout?.views ?? []) {
    const [area, view] = entry.split(":", 2);
    if (view && (area === "side" || area === "main" || area === "bottom")) placed.set(view, area);
  }
  return placed;
}

/**
 * What changes when the layout does: the views to show (with their area), and the views to hide.
 * Without a layout, every view stays where its manifest put it.
 */
export function arrange<V extends { readonly id: string; readonly area: Area }>(
  views: readonly V[],
  layout: Layout | undefined,
): { show: { view: V; area: Area }[]; hide: V[] } {
  if (!layout) return { show: views.map((view) => ({ view, area: view.area })), hide: [] };
  const placed = placements(layout);
  const show: { view: V; area: Area }[] = [];
  const hide: V[] = [];
  for (const view of views) {
    const area = placed.get(view.id);
    if (area) show.push({ view, area });
    else hide.push(view);
  }
  return { show, hide };
}
