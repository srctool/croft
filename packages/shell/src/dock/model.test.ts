// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { describe, expect, it } from "vitest";
import {
  clampPosition,
  gridStep,
  isDrag,
  moveItem,
  nearestIndex,
  neighbour,
  pickerSide,
  project,
  showsSproutButton,
  snap,
} from "./model.ts";

describe("FR-3 dock order", () => {
  it("moves an item to where it was dropped", () => {
    expect(moveItem(["a", "b", "c"], 0, 2)).toEqual(["b", "c", "a"]);
    expect(moveItem(["a", "b", "c"], 2, 0)).toEqual(["c", "a", "b"]);
    expect(moveItem(["a", "b"], 0, 9)).toEqual(["b", "a"]);
    expect(moveItem(["a", "b"], 5, 0)).toEqual(["a", "b"]);
  });

  it("lands on the tile nearest the pointer", () => {
    const centers = [
      { x: 50, y: 50 },
      { x: 140, y: 50 },
      { x: 50, y: 140 },
    ];
    expect(nearestIndex(centers, 60, 40)).toBe(0);
    expect(nearestIndex(centers, 150, 80)).toBe(1);
    expect(nearestIndex(centers, 40, 200)).toBe(2);
  });

  it("walks a grid of three columns with the arrow keys, round the ends", () => {
    // Seven tiles: 0 1 2 / 3 4 5 / 6
    expect(gridStep(2, 1, 7, 3)).toBe(3);
    expect(gridStep(0, -1, 7, 3)).toBe(6);
    expect(gridStep(1, 3, 7, 3)).toBe(4);
    expect(gridStep(4, 3, 7, 3)).toBe(1);
    expect(gridStep(0, 3, 7, 3)).toBe(3);
    expect(gridStep(0, -3, 7, 3)).toBe(6);
    expect(gridStep(1, -3, 7, 3)).toBe(4);
  });

  it("goes round the ends to the next and previous sprout", () => {
    const ids = ["a", "b", "c"];
    expect(neighbour(ids, "c", 1)).toBe("a");
    expect(neighbour(ids, "a", -1)).toBe("c");
    expect(neighbour(ids, null, 1)).toBe("a");
    expect(neighbour(ids, "gone", -1)).toBe("c");
    expect(neighbour([], null, 1)).toBeNull();
  });
});

describe("FR-3 sprout button", () => {
  const button = { width: 44, height: 44 };
  const window = { width: 1000, height: 600 };

  it("keeps a press under 5 px a tap", () => {
    expect(isDrag(0, 0)).toBe(false);
    expect(isDrag(3, 3)).toBe(false);
    expect(isDrag(5, 0)).toBe(true);
    expect(isDrag(-4, -4)).toBe(true);
  });

  it("stays inside the window", () => {
    expect(clampPosition(2, -1, button, window)).toEqual({ x: 1 - 44 / 1000, y: 0 });
  });

  it("snaps to the nearest edge and keeps its place along it", () => {
    // Nearest the left edge, a third of the way down.
    expect(snap(0.1, 0.33, button, window, 8)).toEqual({ x: 8 / 1000, y: 0.33 });
    // Nearest the right edge.
    expect(snap(0.8, 0.5, button, window, 8)).toEqual({ x: 1 - 52 / 1000, y: 0.5 });
    // Nearest the top: the horizontal place is kept.
    expect(snap(0.5, 0.02, button, window, 8)).toEqual({ x: 0.5, y: 8 / 600 });
    // Nearest the bottom.
    expect(snap(0.5, 0.95, button, window, 8)).toEqual({ x: 0.5, y: 1 - 52 / 600 });
  });

  it("falls into a corner when it is dropped near one", () => {
    const corner = snap(0.01, 0.01, button, window, 8);
    expect(corner).toEqual({ x: 8 / 1000, y: 8 / 600 });
    const far = snap(0.99, 0.99, button, window, 8);
    expect(far).toEqual({ x: 1 - 52 / 1000, y: 1 - 52 / 600 });
  });

  it("carries a flick on toward the edge it was thrown at", () => {
    // Let go at the middle, moving right at 2 px/ms: the right edge is where it lands.
    const thrown = project(0.5, 0.5, 2, 0, button, window);
    expect(thrown.x).toBeCloseTo(0.5 + 280 / 1000);
    expect(snap(thrown.x, thrown.y, button, window, 8).x).toBe(1 - 52 / 1000);
    // Not moving: where it was let go.
    expect(project(0.3, 0.4, 0, 0, button, window)).toEqual({ x: 0.3, y: 0.4 });
    // Never off the window.
    expect(project(0.9, 0.5, 9, 0, button, window).x).toBeCloseTo(1 - 44 / 1000);
  });

  it("tells a picker below the button from one above, and left from right", () => {
    expect(pickerSide(0.1, 0.1)).toEqual({ below: true, right: false });
    expect(pickerSide(0.9, 0.9)).toEqual({ below: false, right: true });
  });
});

it("FR-3 the sprout button is hidden with no or one sprout on and shown with two or more (#301)", () => {
  expect([0, 1, 2, 3].map(showsSproutButton)).toEqual([false, false, true, true]);
});
