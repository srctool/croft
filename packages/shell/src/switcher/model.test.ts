// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import { barNeighbour, barShown } from "./model.ts";

const idle = { pointer: false, focus: false, summoned: false, fullScreen: false };

test("FR-66 the bar hides when idle and shows for the pointer, a key, or the shortcut", () => {
  expect(barShown(idle)).toBe(false);
  expect(barShown({ ...idle, pointer: true })).toBe(true);
  expect(barShown({ ...idle, focus: true })).toBe(true);
  expect(barShown({ ...idle, summoned: true })).toBe(true);
});

test("FR-66 the bar never shows over a sprout in full screen", () => {
  expect(barShown({ pointer: true, focus: true, summoned: true, fullScreen: true })).toBe(false);
});

test("FR-66 arrow keys move along the bar and wrap", () => {
  expect(barNeighbour(["a", "b", "c"], "c", 1)).toBe("a");
  expect(barNeighbour(["a", "b", "c"], "a", -1)).toBe("c");
  expect(barNeighbour(["a", "b"], null, 1)).toBe("a");
  expect(barNeighbour([], "a", 1)).toBeNull();
});
