// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** Settings › Keymap (H25): recording a key, showing it, searching and grouping rows. */

import type { KeymapRow } from "../keymap.ts";

export interface KeyEventLike {
  readonly code: string;
  readonly metaKey: boolean;
  readonly ctrlKey: boolean;
  readonly altKey: boolean;
  readonly shiftKey: boolean;
}

const NAMED: Readonly<Record<string, string>> = {
  BracketLeft: "[",
  BracketRight: "]",
  Semicolon: ";",
  Comma: ",",
  Period: ".",
  Slash: "/",
  Backslash: "\\",
  Quote: "'",
  Backquote: "`",
  Minus: "-",
  Equal: "=",
  Space: "space",
  Tab: "tab",
  Enter: "enter",
  Escape: "escape",
  Backspace: "backspace",
  Delete: "delete",
  ArrowUp: "up",
  ArrowDown: "down",
  ArrowLeft: "left",
  ArrowRight: "right",
  Home: "home",
  End: "end",
  PageUp: "pageup",
  PageDown: "pagedown",
};

/** The key's place, not the letter it types: Alt changes the letter on a Mac. */
function keyName(code: string): string | null {
  const letter = /^Key([A-Z])$/.exec(code)?.[1];
  if (letter) return letter.toLowerCase();
  const digit = /^Digit([0-9])$/.exec(code)?.[1];
  if (digit) return digit;
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(code)) return code.toLowerCase();
  return NAMED[code] ?? null;
}

/**
 * What a key press records as, in the keymap's own form (`mod+alt+p`), or `null` for a press
 * that isn't a hotkey: only modifiers, a key with no name, or a plain letter. `mod` is ⌘ on a
 * Mac and Ctrl elsewhere; the other of the two is `ctrl` on a Mac, and not recordable elsewhere.
 */
export function recordKey(event: KeyEventLike, mac: boolean): string | null {
  const name = keyName(event.code);
  if (!name) return null;
  const mod = mac ? event.metaKey : event.ctrlKey;
  if (!mac && event.metaKey) return null;
  const ctrl = mac && event.ctrlKey;
  const parts = [mod && "mod", ctrl && "ctrl", event.altKey && "alt", event.shiftKey && "shift"];
  const held = parts.filter((p): p is string => typeof p === "string");
  const alone = held.length === 0 || (held.length === 1 && held[0] === "shift");
  if (alone && !/^f\d+$/.test(name) && name !== "escape") return null;
  return [...held, name].join("+");
}

const MAC: Readonly<Record<string, string>> = { mod: "⌘", ctrl: "⌃", alt: "⌥", shift: "⇧" };
const OTHER: Readonly<Record<string, string>> = {
  mod: "Ctrl",
  ctrl: "Ctrl",
  alt: "Alt",
  shift: "Shift",
};

/** A key as the person reads it: `⌘⌥P` on a Mac, `Ctrl+Alt+P` elsewhere. */
export function showKey(key: string, mac: boolean): string {
  const parts = key.split("+");
  const name = parts.pop() ?? "";
  const pretty =
    name.length === 1 ? name.toUpperCase() : name.charAt(0).toUpperCase() + name.slice(1);
  const marks = parts.map((p) => (mac ? MAC : OTHER)[p] ?? p);
  return mac ? `${marks.join("")}${pretty}` : [...marks, pretty].join("+");
}

/** The words that say where a key works. */
export function scopeLabel(scope: string, when: string | null): string {
  if (scope === "anywhere") return "Anywhere";
  if (scope === "when") return when ? `When ${when}` : "In a view";
  return "In this sprout";
}

/** Rows whose name, sprout or any key matches; `key` looks only at keys (Find by key). */
export function filterRows(
  rows: readonly KeymapRow[],
  query: string,
  mode: "name" | "key",
): KeymapRow[] {
  const q = query.trim().toLowerCase();
  if (!q) return [...rows];
  return rows.filter((row) =>
    mode === "key"
      ? row.keys.some((k) => k.key === q)
      : `${row.title} ${row.source} ${row.id}`.toLowerCase().includes(q),
  );
}

/** Croft first, then each sprout in the order the rows came. */
export function groupRows(rows: readonly KeymapRow[]): { source: string; rows: KeymapRow[] }[] {
  const groups: { source: string; rows: KeymapRow[] }[] = [];
  for (const row of rows) {
    const group = groups.find((g) => g.source === row.source);
    if (group) group.rows.push(row);
    else groups.push({ source: row.source, rows: [row] });
  }
  return groups.sort((a, b) => Number(b.source === "Croft") - Number(a.source === "Croft"));
}
