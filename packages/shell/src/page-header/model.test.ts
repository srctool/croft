// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { describe, expect, it } from "vitest";
import { backLabel, escLeavesPage } from "./model.ts";

const el = (tag: string, role: string | null = null, editable = false) => ({ tag, role, editable });
const esc = (path: ReturnType<typeof el>[], defaultPrevented = false) =>
  escLeavesPage({ key: "Escape", defaultPrevented, path });

describe("#302 the page header", () => {
  it("names the place Back leads to", () => {
    expect(backLabel("Tend")).toBe("Back to Tend");
    expect(backLabel("  Graft ")).toBe("Back to Graft");
    expect(backLabel("")).toBe("Back");
    expect(backLabel(null)).toBe("Back");
  });

  it("Esc leaves the page unless something inside has the key", () => {
    expect(esc([el("button"), el("section"), el("croft-settings"), el("body")])).toBe(true);
    // Another key never leaves.
    expect(escLeavesPage({ key: "a", defaultPrevented: false, path: [] })).toBe(false);
    // A handler below already took it.
    expect(esc([el("button")], true)).toBe(false);
    // A text field, a menu, a dialog, the palette (a dialog) or an editable area has Esc.
    expect(esc([el("input"), el("camo-text-field")])).toBe(false);
    expect(esc([el("textarea")])).toBe(false);
    expect(esc([el("div", "menu")])).toBe(false);
    expect(esc([el("div", "dialog")])).toBe(false);
    expect(esc([el("div", null, true)])).toBe(false);
    expect(esc([el("select")])).toBe(false);
  });
});
