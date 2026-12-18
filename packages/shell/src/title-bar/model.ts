// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The title bar's decisions as plain functions, so they're tested without a browser. */

import type { ProjectInfo, ProjectStatus } from "../projects.ts";

const URGENCY: readonly ProjectStatus[] = ["error", "warning", "info"];

export function mostUrgent(statuses: readonly ProjectStatus[]): ProjectStatus | null {
  return URGENCY.find((s) => statuses.includes(s)) ?? null;
}

export const STATUS_LABEL: Record<ProjectStatus, string> = {
  error: "has errors",
  warning: "has warnings",
  info: "has changes",
};

/**
 * Which chips fit in `available` pixels: a prefix in the user's order, with the active project
 * always shown. The rest are reached through the `▾` menu.
 */
export function fitChips(
  widths: readonly number[],
  available: number,
  active: number,
  gap: number,
): number[] {
  const total = widths.reduce((sum, w) => sum + w, 0) + gap * Math.max(0, widths.length - 1);
  if (total <= available) return widths.map((_, i) => i);
  const shown: number[] = [];
  let used = active >= 0 ? (widths[active] ?? 0) : 0;
  for (let i = 0; i < widths.length; i++) {
    if (i === active) continue;
    const next = used + (widths[i] ?? 0) + (used > 0 ? gap : 0);
    if (next > available) break;
    used = next;
    shown.push(i);
  }
  if (active >= 0) shown.push(active);
  return shown.sort((a, b) => a - b);
}

export function nextProject(
  open: readonly ProjectInfo[],
  active: string | null,
  step: 1 | -1,
): string | null {
  if (open.length === 0) return null;
  const at = open.findIndex((p) => p.id === active);
  return open[(at + step + open.length) % open.length]?.id ?? null;
}

export function matchProjects<T extends { name: string; path: string }>(
  projects: readonly T[],
  query: string,
): T[] {
  const q = query.trim().toLowerCase();
  return projects.filter((p) => !q || `${p.name} ${p.path}`.toLowerCase().includes(q));
}

export type Shortcut =
  | "commandPalette"
  | "settings"
  | "quickSwitch"
  | "nextProject"
  | "previousProject"
  | "fieldSwitcher"
  | "newField"
  | "newWindowWithField"
  | "nextRegion"
  | "previousRegion"
  | "showDock"
  | "nextSprout"
  | "previousSprout"
  | "lastSprout"
  /** The nth sprout of the dock, from 1. */
  | `sprout:${number}`;

export interface KeyLike {
  readonly code: string;
  readonly metaKey: boolean;
  readonly ctrlKey: boolean;
  readonly altKey: boolean;
  readonly shiftKey: boolean;
}

/** `mod` is ⌘ on macOS and Ctrl elsewhere. Keys are matched by position: Alt changes the letter. */
export function shortcutFor(event: KeyLike, mac: boolean): Shortcut | null {
  const { code, metaKey, ctrlKey, altKey, shiftKey } = event;
  if (code === "F6" && !metaKey && !ctrlKey && !altKey) {
    return shiftKey ? "previousRegion" : "nextRegion";
  }
  if (code === "Tab" && ctrlKey && !metaKey && !altKey) {
    return shiftKey ? "previousProject" : "nextProject";
  }
  const mod = mac ? metaKey && !ctrlKey : ctrlKey && !metaKey;
  if (!mod) return null;
  if (code === "KeyP" && !altKey && !shiftKey) return "quickSwitch";
  if (code === "KeyP" && !altKey && shiftKey) return "commandPalette";
  if (code === "Comma" && !altKey && !shiftKey) return "settings";
  if (code === "KeyS" && altKey && !shiftKey) return "fieldSwitcher";
  if (code === "KeyN" && altKey && !shiftKey) return "newField";
  if (code === "KeyN" && shiftKey && !altKey) return "newWindowWithField";
  if (code === "KeyD" && shiftKey && !altKey) return "showDock";
  if (altKey && !shiftKey) {
    if (code === "BracketRight") return "nextSprout";
    if (code === "BracketLeft") return "previousSprout";
    if (code === "Semicolon") return "lastSprout";
  }
  const digit = /^Digit([1-9])$/.exec(code)?.[1];
  if (digit && !altKey && !shiftKey) return `sprout:${Number(digit)}`;
  return null;
}

/** F6 order (UI Specification, Keyboard and focus). Only the regions on screen take part. */
export const REGIONS = ["title-bar", "dock", "side", "main", "companion", "status-bar"] as const;

export function nextRegion(
  present: readonly string[],
  current: string | null,
  step: 1 | -1,
  edge: "left" | "right" | "top" | "bottom" = "left",
): string | null {
  // A dock at the right or the bottom comes after the work it is beside.
  const spec: readonly string[] =
    edge === "right" || edge === "bottom"
      ? REGIONS.filter((r) => r !== "dock").flatMap((r) => (r === "status-bar" ? ["dock", r] : [r]))
      : REGIONS;
  const order = spec.filter((r) => present.includes(r));
  if (order.length === 0) return null;
  const at = order.findIndex((r) => r === current);
  if (at < 0) return (step === 1 ? order[0] : order.at(-1)) ?? null;
  return order[(at + step + order.length) % order.length] ?? null;
}
