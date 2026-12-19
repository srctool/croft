// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The workbench as rounded, resizable panels (UI Specification, Panels), against the fake core. */

import { expect, type Locator, type Page, test } from "@playwright/test";
import { fab, pickSprout } from "./picker.ts";

const instance = (page: Page, sprout: string) =>
  page.locator(`croft-stage .instance[data-sprout="acme.${sprout}"]`);
const area = (page: Page, name: "side" | "main" | "bottom") =>
  instance(page, "graft").locator(`.${name}`);
const side = (page: Page) =>
  instance(page, "graft").getByRole("separator", { name: "Resize side view" });
const bottom = (page: Page) =>
  instance(page, "graft").getByRole("separator", { name: "Resize bottom view" });
const box = async (of: Locator) => {
  const found = await of.boundingBox();
  if (!found) throw new Error("not drawn");
  return found;
};
const css = (of: Locator, property: string) =>
  of.evaluate((el, p) => getComputedStyle(el).getPropertyValue(p), property);

const open = async (page: Page, query = "&areas") => {
  await page.goto(`/?platform=mac${query}`);
  await pickSprout(page, "Graft");
  await expect(area(page, "main").locator("iframe")).toBeVisible();
  // The "Opening…" note lies over the dividers until every view has started.
  await expect(instance(page, "graft").locator(".note")).toHaveCount(0);
};

const drag = async (page: Page, handle: Locator, x: number, y: number) => {
  const from = await box(handle);
  await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
  await page.mouse.down();
  await page.mouse.move(x, y, { steps: 8 });
  await page.mouse.up();
};

test("FR-5 the panels have round corners and a gap between them", async ({ page }) => {
  await open(page);
  for (const panel of [
    area(page, "side"),
    area(page, "main"),
    area(page, "bottom"),
    page.locator("croft-file-tree"),
  ]) {
    expect(await css(panel, "border-top-left-radius")).toBe("10px");
  }
  const [left, main, low] = [
    await box(area(page, "side")),
    await box(area(page, "main")),
    await box(area(page, "bottom")),
  ];
  expect(Math.round(main.x - (left.x + left.width))).toBe(6);
  expect(Math.round(low.y - (main.y + main.height))).toBe(6);
  const tree = await box(page.locator("croft-file-tree"));
  expect(Math.round(tree.x)).toBe(6);
});

test("FR-5 an area with no view takes no space and has no divider", async ({ page }) => {
  await open(page, "");
  await expect(side(page)).toHaveCount(0);
  await expect(bottom(page)).toHaveCount(0);
  await expect(area(page, "side")).toBeHidden();
});

test("FR-5 the side view's width is dragged, within limits", async ({ page }) => {
  await open(page);
  const width = async () => Math.round((await box(area(page, "side"))).width);
  expect(await width()).toBe(240);
  const at = await box(area(page, "side"));
  const y = at.y + 100;
  await drag(page, side(page), at.x + 340, y);
  expect(Math.abs((await width()) - 340)).toBeLessThan(6);
  await drag(page, side(page), at.x + 10, y);
  expect(await width()).toBe(160);
  await drag(page, side(page), at.x + 900, y);
  expect(await width()).toBe(640);
});

test("FR-5 the bottom view's height is dragged, within limits", async ({ page }) => {
  await open(page);
  const height = async () => Math.round((await box(area(page, "bottom"))).height);
  expect(await height()).toBe(200);
  const at = await box(area(page, "bottom"));
  const [x, foot] = [at.x + 100, at.y + at.height];
  await drag(page, bottom(page), x, foot - 300);
  expect(Math.abs((await height()) - 300)).toBeLessThan(6);
  await drag(page, bottom(page), x, foot);
  expect(await height()).toBe(120);
  await drag(page, bottom(page), x, 0);
  expect(await height()).toBe(480);
});

test("NFR-8 the panel dividers move with the arrow keys and say their value", async ({ page }) => {
  await open(page);
  await expect(side(page)).toHaveAttribute("aria-orientation", "vertical");
  await expect(side(page)).toHaveAttribute("aria-valuenow", "240");
  await expect(side(page)).toHaveAttribute("aria-valuemin", "160");
  await expect(side(page)).toHaveAttribute("aria-valuemax", "640");
  await side(page).focus();
  await page.keyboard.press("ArrowRight");
  await expect(side(page)).toHaveAttribute("aria-valuenow", "256");
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowLeft");
  await expect(side(page)).toHaveAttribute("aria-valuenow", "224");
  expect(Math.round((await box(area(page, "side"))).width)).toBe(224);
  await expect(bottom(page)).toHaveAttribute("aria-orientation", "horizontal");
  await bottom(page).focus();
  await page.keyboard.press("ArrowUp");
  await expect(bottom(page)).toHaveAttribute("aria-valuenow", "216");
  await page.keyboard.press("ArrowDown");
  await expect(bottom(page)).toHaveAttribute("aria-valuenow", "200");
});

test("FR-5 every sprout shares the sizes", async ({ page }) => {
  await open(page);
  await side(page).focus();
  await page.keyboard.press("ArrowRight");
  await pickSprout(page, "Pollen");
  const other = instance(page, "pollen").locator(".side");
  await expect(other.locator("iframe")).toBeVisible();
  expect(Math.round((await box(other)).width)).toBe(256);
});

test("FR-5 the settings pages are two panels", async ({ page }) => {
  await open(page, "");
  await fab(page).focus();
  await page.keyboard.press("Meta+Comma");
  const nav = page.locator("croft-settings nav");
  const section = page.locator("croft-settings section");
  expect(await css(nav, "border-top-left-radius")).toBe("10px");
  expect(await css(section, "border-top-left-radius")).toBe("10px");
  const [a, b] = [await box(nav), await box(section)];
  expect(Math.round(b.x - (a.x + a.width))).toBe(6);
});

test("FR-4 the file tree is dragged across a sprout's view", async ({ page }) => {
  await open(page);
  const tree = page.locator("croft-file-tree");
  const at = await box(tree);
  const handle = page.locator('camo-pane[label="Resize file tree"] .divider');
  await drag(page, handle, at.x + 400, at.y + 100);
  expect(Math.abs((await box(tree)).width - 400)).toBeLessThan(6);
});

test("FR-4 a view closes and opens its sprout's side area through workbench.setSide", async ({
  page,
}) => {
  await open(page);
  const frameOf = page.frameLocator('croft-stage .instance[data-sprout="acme.graft"] .side iframe');
  const call = (open: boolean) =>
    frameOf
      .locator("body")
      .evaluate(
        (_body, on) =>
          (window as unknown as { ask: (m: string, p: unknown) => Promise<unknown> }).ask(
            "workbench.setSide",
            { open: on },
          ),
        open,
      );
  const before = await box(area(page, "main"));
  expect(await call(false)).toMatchObject({ result: { open: false } });
  await expect(area(page, "side")).toBeHidden();
  await expect(side(page)).toBeHidden();
  expect((await box(area(page, "main"))).width).toBeGreaterThan(before.width + 200);
  expect(await call(true)).toMatchObject({ result: { open: true } });
  await expect(area(page, "side")).toBeVisible();
  expect(Math.round((await box(area(page, "main"))).width)).toBe(Math.round(before.width));
});

test("FR-4 setSide without a side view is not available", async ({ page }) => {
  await open(page, "");
  const reply = await page
    .frameLocator('croft-stage .instance[data-sprout="acme.graft"] .main iframe')
    .locator("body")
    .evaluate(() =>
      (window as unknown as { ask: (m: string, p: unknown) => Promise<unknown> }).ask(
        "workbench.setSide",
        { open: true },
      ),
    );
  expect(reply).toMatchObject({ error: { code: -32004 } });
});

test("FR-4 a view reads the side area's width and hears when it changes", async ({ page }) => {
  await open(page);
  const frame = page.frameLocator('croft-stage .instance[data-sprout="acme.graft"] .side iframe');
  const view = frame.locator("body");
  type Win = {
    ask: (m: string, p?: unknown) => Promise<{ result?: { open: boolean; width: number } }>;
    sideEvents: Array<{ open: boolean; width: number }>;
  };
  const read = () => view.evaluate(() => (window as unknown as Win).ask("workbench.side"));
  const heard = () => view.evaluate(() => (window as unknown as Win).sideEvents);
  const start = (await box(area(page, "side"))).width;
  const first = await read();
  expect(first.result?.open).toBe(true);
  expect(first.result?.width).toBe(Math.round(start));
  // Arrow keys move the divider; the view is told each time.
  await side(page).focus();
  await page.keyboard.press("ArrowRight");
  await expect.poll(async () => (await heard()).length).toBeGreaterThan(0);
  const moved = (await read()).result?.width ?? 0;
  expect(moved).toBeGreaterThan(Math.round(start));
  expect((await heard()).at(-1)).toEqual({ open: true, width: moved });
  // Closing tells it too, and the width is what it gets back.
  await view.evaluate(() => (window as unknown as Win).ask("workbench.setSide", { open: false }));
  await expect.poll(async () => (await heard()).at(-1)?.open).toBe(false);
  expect((await heard()).at(-1)?.width).toBe(moved);
});
