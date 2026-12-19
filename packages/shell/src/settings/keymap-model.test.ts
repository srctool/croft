// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import type { KeymapRow } from "../keymap.ts";
import { filterRows, groupRows, recordKey, scopeLabel, showKey } from "./keymap-model.ts";

const press = (
  code: string,
  mods: Partial<Record<"meta" | "ctrl" | "alt" | "shift", boolean>> = {},
) => ({
  code,
  metaKey: mods.meta ?? false,
  ctrlKey: mods.ctrl ?? false,
  altKey: mods.alt ?? false,
  shiftKey: mods.shift ?? false,
});

test("FR-46 a key is recorded by its place with mod for the platform's main key", () => {
  expect(recordKey(press("KeyP", { meta: true, alt: true }), true)).toBe("mod+alt+p");
  expect(recordKey(press("KeyP", { ctrl: true, alt: true }), false)).toBe("mod+alt+p");
  // On a Mac Ctrl is its own modifier; on the others the Windows key can't be recorded.
  expect(recordKey(press("Digit2", { ctrl: true, alt: true }), true)).toBe("ctrl+alt+2");
  expect(recordKey(press("Digit2", { meta: true }), false)).toBeNull();
  expect(recordKey(press("BracketRight", { meta: true, alt: true }), true)).toBe("mod+alt+]");
});

test("FR-46 a press that isn't a hotkey isn't recorded", () => {
  expect(recordKey(press("KeyP"), true)).toBeNull();
  expect(recordKey(press("KeyP", { shift: true }), true)).toBeNull();
  expect(recordKey(press("MetaLeft", { meta: true }), true)).toBeNull();
  expect(recordKey(press("F5"), true)).toBe("f5");
  expect(recordKey(press("Escape"), true)).toBe("escape");
});

test("FR-46 a key shows as symbols on a Mac and words elsewhere", () => {
  expect(showKey("mod+alt+p", true)).toBe("⌘⌥P");
  expect(showKey("mod+shift+f5", false)).toBe("Ctrl+Shift+F5");
  expect(showKey("ctrl+tab", true)).toBe("⌃Tab");
});

const row = (id: string, source: string, keys: string[]): KeymapRow => ({
  id,
  title: id.toUpperCase(),
  source,
  sprout: source === "Croft" ? null : source,
  when: null,
  scope: "anywhere",
  keys: keys.map((key) => ({ key, scope: "anywhere", changed: false, conflicts: [] })),
  missing: false,
});

test("FR-46 search finds by name or, in Find by key, by key", () => {
  const rows = [row("a.run", "Tend", ["ctrl+r"]), row("b.commit", "Graft", ["mod+k"])];
  expect(filterRows(rows, "comm", "name").map((r) => r.id)).toEqual(["b.commit"]);
  expect(filterRows(rows, "tend", "name").map((r) => r.id)).toEqual(["a.run"]);
  expect(filterRows(rows, "mod+k", "key").map((r) => r.id)).toEqual(["b.commit"]);
  expect(filterRows(rows, "comm", "key")).toEqual([]);
  expect(filterRows(rows, "  ", "name")).toHaveLength(2);
});

test("FR-46 rows are grouped by source with Croft first", () => {
  const rows = [
    row("a", "Tend", []),
    row("b", "Croft", []),
    row("c", "Tend", []),
    row("d", "Graft", []),
  ];
  expect(groupRows(rows).map((g) => [g.source, g.rows.length])).toEqual([
    ["Croft", 1],
    ["Tend", 2],
    ["Graft", 1],
  ]);
});

test("FR-46 scopes are said in words", () => {
  expect(scopeLabel("anywhere", null)).toBe("Anywhere");
  expect(scopeLabel("sprout", null)).toBe("In this sprout");
  expect(scopeLabel("when", "editor")).toBe("When editor");
});
