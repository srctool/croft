// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { describe, expect, it } from "vitest";
import { createFakeLooks } from "../fake-core/look.ts";
import { defaultLook, type IconLook, type IconStyle } from "../look.ts";
import { shapeMask } from "./shape.ts";
import { tileFace } from "./tile.ts";

const look = (style: IconStyle): IconLook => ({ shape: "squircle", style });
const full = { name: "tend", icon: "<svg id='i'/>", iconArt: "<svg id='a'/>" };
const url = (svg: string) => `data:image/svg+xml,${encodeURIComponent(svg)}`;

describe("tileFace", () => {
  it("FR-3 color shows the art, with the accent tile behind it in case it can't be drawn", () => {
    expect(tileFace(full, look("color"))).toEqual({
      art: url(full.iconArt),
      mark: url(full.icon),
      letter: "T",
    });
  });

  it("FR-3 tinted and one-color show the one-color icon, never the art", () => {
    for (const style of ["tinted", "mono"] as const) {
      expect(tileFace(full, look(style))).toEqual({ art: null, mark: url(full.icon), letter: "T" });
    }
  });

  it("FR-3 color without art is the same as tinted", () => {
    const item = { ...full, iconArt: null };
    expect(tileFace(item, look("color"))).toEqual(tileFace(item, look("tinted")));
  });

  it("FR-3 without an icon the initial stands in, in every style", () => {
    for (const style of ["color", "tinted", "mono"] as const) {
      const face = tileFace({ name: "bale", icon: null, iconArt: null }, look(style));
      expect(face).toEqual({ art: null, mark: null, letter: "B" });
    }
  });
});

describe("the icon look", () => {
  it("FR-11 the default is a color squircle", () => {
    expect(defaultLook).toEqual({ shape: "squircle", style: "color" });
  });

  it("FR-11 every shape is its own SVG mask", () => {
    const masks = (["squircle", "circle", "rounded"] as const).map(shapeMask);
    expect(new Set(masks).size).toBe(3);
    for (const mask of masks) expect(mask.startsWith('url("data:image/svg+xml,')).toBe(true);
  });

  it("FR-11 a change reaches every listener", async () => {
    const looks = createFakeLooks();
    const seen: IconLook[] = [];
    const other: IconLook[] = [];
    await looks.watch((l) => seen.push(l));
    await looks.watch((l) => other.push(l));
    await looks.set({ shape: "circle", style: "mono" });
    expect(await looks.get()).toEqual({ shape: "circle", style: "mono" });
    expect(seen).toEqual([{ shape: "circle", style: "mono" }]);
    expect(other).toEqual(seen);
  });
});
