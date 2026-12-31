// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import { createFakeLifecycle } from "../fake-core/lifecycle.ts";
import { restoredSprout, sproutToShow } from "./restore.ts";

const dock = [{ id: "acme.graft" }, { id: "acme.tend" }];

test("FR-6 the remembered sprout comes back only while the field still has it", () => {
  expect(restoredSprout("acme.tend", dock)).toBe("acme.tend");
  expect(restoredSprout("acme.gone", dock)).toBeNull();
  expect(restoredSprout(null, dock)).toBeNull();
});

test("FR-6 a field with no project open remembers its sprout apart from its projects", async () => {
  const lifecycle = createFakeLifecycle();
  expect(await lifecycle.remembered("software", null)).toBeNull();
  await lifecycle.focus("software", null, "acme.tend");
  await lifecycle.focus("software", "aaaa", "acme.graft");
  expect(await lifecycle.remembered("software", null)).toBe("acme.tend");
  expect(await lifecycle.remembered("software", "aaaa")).toBe("acme.graft");
  expect(await lifecycle.remembered("streaming", null)).toBeNull();
});

const item = (id: string, needsProject: boolean) => ({ id, needsProject });

test("FR-62 opening a field shows the last sprout, else the first in dock order", () => {
  const items = [item("a", true), item("b", true), item("c", true)];
  expect(sproutToShow("b", items, true)).toEqual({ sprout: "b", sheet: null });
  expect(sproutToShow(null, items, true)).toEqual({ sprout: "a", sheet: null });
  // A remembered sprout that is gone falls back to the first.
  expect(sproutToShow("gone", items, true)).toEqual({ sprout: "a", sheet: null });
  expect(sproutToShow(null, [], true)).toEqual({ sprout: null, sheet: null });
});

test("FR-62 with no project open a sprout that needs one is skipped for one that needs none", () => {
  const items = [item("graft", true), item("burrow", false), item("tend", true)];
  expect(sproutToShow("graft", items, false)).toEqual({ sprout: "burrow", sheet: null });
  expect(sproutToShow("burrow", items, false)).toEqual({ sprout: "burrow", sheet: null });
  expect(sproutToShow(null, items, false)).toEqual({ sprout: "burrow", sheet: null });
  expect(sproutToShow("graft", items, true)).toEqual({ sprout: "graft", sheet: null });
});

test("FR-62 when every sprout needs a project and none is open, Croft asks for a folder", () => {
  const items = [item("graft", true), item("tend", true)];
  expect(sproutToShow("tend", items, false)).toEqual({ sprout: null, sheet: "tend" });
  expect(sproutToShow(null, items, false)).toEqual({ sprout: null, sheet: "graft" });
});
