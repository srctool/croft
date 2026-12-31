// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import { glyphOf, PANEL_GLYPH } from "./glyph.ts";

test("FR-67 the rail uses the companion's glyph, then the sprout's icon, then a panel glyph", () => {
  expect(glyphOf({ glyph: "<svg id='own'/>", icon: "<svg id='sprout'/>" })).toEqual({
    source: "own",
    svg: "<svg id='own'/>",
  });
  expect(glyphOf({ glyph: null, icon: "<svg id='sprout'/>" }).source).toBe("sprout");
  expect(glyphOf({ glyph: null, icon: null })).toEqual({ source: "generic", svg: PANEL_GLYPH });
});
