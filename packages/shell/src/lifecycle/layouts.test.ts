// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import { arrange, type Layout } from "./layouts.ts";

const views = [
  { id: "folders", area: "side" as const },
  { id: "gallery", area: "main" as const },
  { id: "viewer", area: "main" as const },
];
const grid: Layout = { id: "grid", title: "Grid", views: ["side:folders", "main:gallery"] };
const carousel: Layout = { id: "carousel", title: "Carousel", views: ["main:viewer"] };

test("FR-5 a layout shows the views it lists in the areas it names and hides the rest", () => {
  const { show, hide } = arrange(views, grid);
  expect(show.map(({ view, area }) => `${area}:${view.id}`)).toEqual([
    "side:folders",
    "main:gallery",
  ]);
  expect(hide.map((v) => v.id)).toEqual(["viewer"]);
});

test("FR-5 switching layouts moves a view to the area the new layout names", () => {
  const wide: Layout = { id: "wide", title: "Wide", views: ["main:folders", "bottom:viewer"] };
  const { show, hide } = arrange(views, wide);
  expect(show.map(({ view, area }) => `${area}:${view.id}`)).toEqual([
    "main:folders",
    "bottom:viewer",
  ]);
  expect(hide.map((v) => v.id)).toEqual(["gallery"]);
  expect(arrange(views, carousel).show).toHaveLength(1);
});

test("FR-5 no layout leaves every view where its manifest put it", () => {
  const { show, hide } = arrange(views, undefined);
  expect(show.map(({ view, area }) => `${area}:${view.id}`)).toEqual([
    "side:folders",
    "main:gallery",
    "main:viewer",
  ]);
  expect(hide).toEqual([]);
});

test("FR-5 an entry that isn't area:view is ignored", () => {
  const odd: Layout = { id: "odd", title: "Odd", views: ["bogus", "left:folders", "main:gallery"] };
  expect(arrange(views, odd).show.map(({ view }) => view.id)).toEqual(["gallery"]);
});
