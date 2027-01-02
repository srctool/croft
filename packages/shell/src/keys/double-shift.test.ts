// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { describe, expect, it } from "vitest";
import { createDoubleShift, DOUBLE_SHIFT_MS } from "./double-shift.ts";

const tap = (d: ReturnType<typeof createDoubleShift>, at: number): boolean => {
  const second = d.down({ key: "Shift", repeat: false }, at);
  d.up({ key: "Shift" }, at + 30);
  return second;
};

describe("FR-71 double Shift", () => {
  it("is two lone Shift presses close together", () => {
    const d = createDoubleShift();
    expect(tap(d, 0)).toBe(false);
    expect(tap(d, 150)).toBe(true);
  });

  it("is not two presses that are far apart", () => {
    const d = createDoubleShift();
    tap(d, 0);
    expect(tap(d, 30 + DOUBLE_SHIFT_MS + 50)).toBe(false);
  });

  it("does not count a Shift used with another key", () => {
    const d = createDoubleShift();
    d.down({ key: "Shift", repeat: false }, 0);
    d.down({ key: "A", repeat: false }, 40);
    d.up({ key: "A" }, 80);
    d.up({ key: "Shift" }, 90);
    expect(tap(d, 150)).toBe(false);
  });

  it("does not count a key pressed between the two", () => {
    const d = createDoubleShift();
    tap(d, 0);
    d.down({ key: "a", repeat: false }, 100);
    d.up({ key: "a" }, 120);
    expect(tap(d, 200)).toBe(false);
  });

  it("does not count a held Shift that repeats", () => {
    const d = createDoubleShift();
    d.down({ key: "Shift", repeat: false }, 0);
    expect(d.down({ key: "Shift", repeat: true }, 50)).toBe(false);
    d.up({ key: "Shift" }, 100);
    expect(tap(d, 150)).toBe(false);
  });

  it("starts again after a double Shift", () => {
    const d = createDoubleShift();
    tap(d, 0);
    expect(tap(d, 100)).toBe(true);
    expect(tap(d, 200)).toBe(false);
  });

  it("forgets the first press when reset", () => {
    const d = createDoubleShift();
    tap(d, 0);
    d.reset();
    expect(tap(d, 100)).toBe(false);
  });
});
