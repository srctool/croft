// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { AutoHide, clampPosition, dropIndex, edgeFor, moveItem, neighbour } from "./model.ts";

describe("FR-3 dock order", () => {
  it("moves an item to where it was dropped", () => {
    expect(moveItem(["a", "b", "c"], 0, 2)).toEqual(["b", "c", "a"]);
    expect(moveItem(["a", "b", "c"], 2, 0)).toEqual(["c", "a", "b"]);
    expect(moveItem(["a", "b"], 0, 9)).toEqual(["b", "a"]);
    expect(moveItem(["a", "b"], 5, 0)).toEqual(["a", "b"]);
  });

  it("lands after every item whose middle is above the pointer", () => {
    const middles = [15, 47, 79];
    expect(dropIndex(middles, 5, 2)).toBe(0);
    expect(dropIndex(middles, 50, 0)).toBe(1);
    expect(dropIndex(middles, 100, 0)).toBe(2);
    expect(dropIndex(middles, 47, 1)).toBe(1);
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

describe("FR-3 floating dock", () => {
  it("stays inside the window", () => {
    const bar = { width: 50, height: 200 };
    const window = { width: 1000, height: 500 };
    expect(clampPosition(2, -1, bar, window)).toEqual({ x: 0.95, y: 0 });
    expect(clampPosition(0.5, 0.9, bar, window)).toEqual({ x: 0.5, y: 0.6 });
    expect(clampPosition(0.5, 0.5, { width: 50, height: 900 }, window).y).toBe(0);
  });

  it("returns from the nearer edge", () => {
    expect(edgeFor(0.1)).toBe("left");
    expect(edgeFor(0.8)).toBe("right");
  });
});

describe("FR-3 auto-hide", () => {
  const seen: boolean[] = [];
  let dock: AutoHide;

  beforeEach(() => {
    vi.useFakeTimers();
    seen.length = 0;
    dock = new AutoHide((hidden) => seen.push(hidden));
  });
  afterEach(() => vi.useRealTimers());

  it("hides after 2 s and returns on reveal", () => {
    dock.setEnabled(true);
    vi.advanceTimersByTime(1999);
    expect(dock.hidden).toBe(false);
    vi.advanceTimersByTime(1);
    expect(dock.hidden).toBe(true);
    dock.reveal();
    expect(dock.hidden).toBe(false);
    vi.advanceTimersByTime(2000);
    expect(seen).toEqual([true, false, true]);
  });

  it("stays while the pointer or focus is on it", () => {
    dock.setEnabled(true);
    dock.hold("pointer", true);
    dock.hold("focus", true);
    vi.advanceTimersByTime(10_000);
    expect(dock.hidden).toBe(false);
    dock.hold("pointer", false);
    vi.advanceTimersByTime(10_000);
    expect(dock.hidden).toBe(false);
    dock.hold("focus", false);
    vi.advanceTimersByTime(2000);
    expect(dock.hidden).toBe(true);
  });

  it("never hides when auto-hide is off, and comes back when it is turned off", () => {
    vi.advanceTimersByTime(10_000);
    expect(dock.hidden).toBe(false);
    dock.setEnabled(true);
    vi.advanceTimersByTime(2000);
    dock.setEnabled(false);
    expect(dock.hidden).toBe(false);
    vi.advanceTimersByTime(10_000);
    expect(dock.hidden).toBe(false);
  });
});
