// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import { createFakeProjects } from "../fake-core/projects.ts";
import { compactTheme, schemeFor } from "../theme/compact.ts";
import {
  fitChips,
  matchProjects,
  mostUrgent,
  nextProject,
  nextRegion,
  shortcutFor,
} from "./model.ts";

const key = (code: string, mods: string[] = []) => ({
  code,
  metaKey: mods.includes("meta"),
  ctrlKey: mods.includes("ctrl"),
  altKey: mods.includes("alt"),
  shiftKey: mods.includes("shift"),
});

test.each([
  ["all fit", [50, 50, 50], 160, 0, [0, 1, 2]],
  ["the tail overflows", [50, 50, 50], 120, 0, [0, 1]],
  ["the active chip stays", [50, 50, 50], 120, 2, [0, 2]],
  ["only the active one fits", [50, 80, 50], 90, 1, [1]],
  ["no project open", [], 100, -1, []],
])("FR-2 chips overflow into the ▾ menu: %s", (_, widths, available, active, shown) => {
  expect(fitChips(widths, available, active, 4)).toEqual(shown);
});

test("FR-2 the status dot shows the most urgent", () => {
  expect(mostUrgent(["info", "error", "warning"])).toBe("error");
  expect(mostUrgent(["info", "warning"])).toBe("warning");
  expect(mostUrgent([])).toBeNull();
});

test.each([
  ["mod+P on macOS", key("KeyP", ["meta"]), true, "quickSwitch"],
  ["mod+P elsewhere", key("KeyP", ["ctrl"]), false, "quickSwitch"],
  ["ctrl+P is not mod on macOS", key("KeyP", ["ctrl"]), true, null],
  ["ctrl+tab", key("Tab", ["ctrl"]), true, "nextProject"],
  ["ctrl+shift+tab", key("Tab", ["ctrl", "shift"]), false, "previousProject"],
  ["mod+alt+S", key("KeyS", ["meta", "alt"]), true, "fieldSwitcher"],
  ["mod+alt+N", key("KeyN", ["ctrl", "alt"]), false, "newField"],
  ["mod+shift+N", key("KeyN", ["meta", "shift"]), true, "newWindowWithField"],
  ["mod+shift+P", key("KeyP", ["meta", "shift"]), true, "commandPalette"],
  ["mod+,", key("Comma", ["meta"]), true, "settings"],
  ["F6", key("F6"), true, "nextRegion"],
  ["shift+F6", key("F6", ["shift"]), false, "previousRegion"],
  ["mod+shift+D", key("KeyD", ["meta", "shift"]), true, "showDock"],
  ["mod+1", key("Digit1", ["meta"]), true, "sprout:1"],
  ["mod+9 elsewhere", key("Digit9", ["ctrl"]), false, "sprout:9"],
  ["mod+0 is free", key("Digit0", ["meta"]), true, null],
  ["mod+alt+]", key("BracketRight", ["meta", "alt"]), true, "nextSprout"],
  ["mod+alt+[", key("BracketLeft", ["ctrl", "alt"]), false, "previousSprout"],
  ["mod+alt+;", key("Semicolon", ["meta", "alt"]), true, "lastSprout"],
])("FR-2 keys: %s", (_, event, mac, shortcut) => {
  expect(shortcutFor(event, mac)).toBe(shortcut);
});

test("NFR-8 F6 walks the regions on screen in the specified order", () => {
  const present = ["main", "title-bar", "status-bar"];
  expect(nextRegion(present, null, 1)).toBe("title-bar");
  expect(nextRegion(present, "title-bar", 1)).toBe("main");
  expect(nextRegion(present, "title-bar", -1)).toBe("status-bar");
});

test("FR-2 projects: open, reorder, switch, close and find", async () => {
  const projects = createFakeProjects();
  for (const path of ["/p/croft", "/p/graft", "/p/camouflage"]) await projects.openFolder(path);
  let state = await projects.state();
  expect(state.open.map((p) => p.name)).toEqual(["croft", "graft", "camouflage"]);
  const last = state.open[2]?.id ?? "";
  expect(state.active).toBe(last);
  expect(nextProject(state.open, state.active, 1)).toBe(state.open[0]?.id);
  await projects.move(last, 0);
  await projects.close(last);
  state = await projects.state();
  expect(state.open.map((p) => p.name)).toEqual(["croft", "graft"]);
  expect(state.active).toBe(state.open[0]?.id);
  expect(state.recent.map((r) => r.name)).toEqual(["camouflage"]);
  expect(matchProjects(state.open, "GRA").map((p) => p.name)).toEqual(["graft"]);
});

test("FR-2 the compact theme sizes the bar's parts and follows the field's look (ADR-37)", () => {
  const components = compactTheme.dark?.components as Record<string, Record<string, string>>;
  expect(components.chip?.height).toBe("24px");
  expect(components.menu?.itemHeight).toBe("32px");
  expect(schemeFor("one-light")).toBe("light");
  expect(schemeFor(undefined)).toBe("dark");
});

test("NFR-8 F6 follows where the dock is on screen", () => {
  const present = ["title-bar", "dock", "side", "main", "status-bar"];
  const walk = (edge: "left" | "right" | "top" | "bottom") => {
    const seen = ["title-bar"];
    while (seen.length < present.length)
      seen.push(nextRegion(present, seen.at(-1) ?? null, 1, edge) ?? "");
    return seen;
  };
  expect(walk("left")).toEqual(present);
  expect(walk("top")).toEqual(present);
  expect(walk("right")).toEqual(["title-bar", "side", "main", "dock", "status-bar"]);
  expect(walk("bottom")).toEqual(["title-bar", "side", "main", "dock", "status-bar"]);
});
