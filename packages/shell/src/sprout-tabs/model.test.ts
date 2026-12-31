// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import { nextTab, readTabs, tabsInFront, tabsKey } from "./model.ts";

test("FR-61 a sprout's tabs are read with their marks, and an unknown active id reads as none", () => {
  const read = readTabs({
    tabs: [
      { id: "a", title: "Music", dirty: true },
      { id: "b", title: "Photos", closable: false },
      { id: 3, title: "bad" },
    ],
    activeId: "b",
  });
  expect(read.tabs).toEqual([
    { id: "a", title: "Music", dirty: true, closable: true },
    { id: "b", title: "Photos", dirty: false, closable: false },
  ]);
  expect(read.activeId).toBe("b");
  expect(readTabs({ tabs: [{ id: "a", title: "A" }], activeId: "x" }).activeId).toBeNull();
  expect(readTabs({})).toEqual({ tabs: [], activeId: null });
});

test("FR-61 the top bar uses the tabs of the sprout in front only", () => {
  const mine = readTabs({ tabs: [{ id: "a", title: "A" }] });
  const all = new Map([[tabsKey("f", "acme.burrow"), mine]]);
  expect(tabsInFront(all, "f", "acme.burrow")).toBe(mine);
  expect(tabsInFront(all, "f", "acme.graft")).toBeNull();
  expect(tabsInFront(all, "g", "acme.burrow")).toBeNull();
  expect(tabsInFront(all, "f", null)).toBeNull();
  // A sprout that sent an empty strip still has one (its + button).
  expect(
    tabsInFront(new Map([[tabsKey("f", "s"), readTabs({ tabs: [] })]]), "f", "s"),
  ).not.toBeNull();
});

test("FR-61 arrow keys move between tabs and wrap", () => {
  expect(nextTab(["a", "b", "c"], "c", 1)).toBe("a");
  expect(nextTab(["a", "b", "c"], "a", -1)).toBe("c");
  expect(nextTab(["a"], "x", 1)).toBeNull();
});
