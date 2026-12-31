// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** Settings › Appearance and the icon tiles, in a real browser against the fake core. */

import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";
import { fab, icon, openPicker, picker, pickSprout } from "./picker.ts";

const settings = (page: Page) => page.locator("croft-settings");
const tile = (page: Page, name: string) => icon(page, name).locator(".tile");
const accent = (page: Page) =>
  page.locator("croft-app .window").evaluate((el) => {
    const probe = document.createElement("span");
    probe.style.color = "var(--camo-color-primary)";
    el.append(probe);
    const color = getComputedStyle(probe).color;
    probe.remove();
    return color;
  });
const face = (page: Page, name: string) =>
  tile(page, name)
    .locator(".face")
    .evaluate((el) => getComputedStyle(el).backgroundColor);

const open = async (page: Page) => {
  await page.goto("/?platform=mac");
  await expect(fab(page)).toBeVisible();
};
const openSettings = async (page: Page, name: string) => {
  await page.keyboard.press("Meta+Comma");
  await settings(page).getByRole("button", { name, exact: true }).click();
  await expect(settings(page).getByRole("heading", { name, level: 1 })).toBeVisible();
};

test("FR-3 a sprout with art shows it, and one without shows the accent tile", async ({ page }) => {
  await open(page);
  await openPicker(page);
  const art = tile(page, "Graft").locator("img");
  await expect(art).toHaveAttribute("src", /^data:image\/svg\+xml,/);
  await expect(tile(page, "Graft").locator("svg")).toHaveCount(0);
  await expect(tile(page, "Pollen").locator("img")).toHaveCount(0);
  expect(await face(page, "Pollen")).toBe(await accent(page));
});

test("FR-3 art that can't be drawn falls back to the tile", async ({ page }) => {
  await open(page);
  await openPicker(page);
  const art = tile(page, "Graft").locator("img");
  await art.evaluate((img: HTMLImageElement) => {
    img.src = "data:image/svg+xml,not-an-svg";
  });
  await expect(art).toBeHidden();
  await expect(tile(page, "Graft").locator(".face")).toBeVisible();
});

test("FR-11 choosing a style and a shape changes the tiles at once", async ({ page }) => {
  await open(page);
  await openSettings(page, "Appearance");
  await settings(page).getByRole("radio", { name: "Tinted" }).check();
  await settings(page).getByRole("radio", { name: "Circle" }).check();
  await openPicker(page);
  await expect(tile(page, "Graft")).toHaveAttribute("data-style", "tinted");
  await expect(tile(page, "Graft")).toHaveAttribute("data-shape", "circle");
  await expect(tile(page, "Graft").locator("img")).toHaveCount(0);
});

test("FR-11 the tinted tile takes the field's theme and accent", async ({ page }) => {
  await open(page);
  await openSettings(page, "Look");
  await settings(page).getByRole("radio", { name: "One Light" }).check();
  await settings(page).getByRole("radio", { name: "Green" }).check();
  await openPicker(page);
  await expect.poll(async () => (await face(page, "Pollen")) === (await accent(page))).toBe(true);
});

test("FR-3 a sprout with art is reordered by dragging its picture, and then still opens", async ({
  page,
}) => {
  await open(page);
  await openPicker(page);
  const names = () => picker(page).getByRole("menuitem").allInnerTexts();
  const before = await names();
  // `hover` waits for the picker to finish opening; boxes read before that are still moving.
  await tile(page, "Graft").hover();
  const to = await icon(page, "Tend").boundingBox();
  if (!to) throw new Error("no entry");
  await page.mouse.down();
  await page.mouse.move(to.x + to.width / 2, to.y + to.height / 2, { steps: 40 });
  await page.mouse.up();
  await expect.poll(names).not.toEqual(before);
  await expect(icon(page, "Graft")).not.toHaveAttribute("data-dragging", /.*/);
  await pickSprout(page, "Graft");
});

test("FR-3 the floating button shows the focused sprout's tile", async ({ page }) => {
  await open(page);
  // A field opens on a sprout, so the button already shows a tile (FR-62).
  await expect(fab(page).locator(".tile")).toHaveCount(1);
  await pickSprout(page, "Graft");
  await expect(fab(page).locator(".tile img")).toHaveCount(1);
  await expect(fab(page).locator("camo-icon")).toHaveCount(0);
});

test("NFR-8 axe finds nothing in Settings › Appearance", async ({ page }) => {
  await open(page);
  await openSettings(page, "Appearance");
  const { violations } = await new AxeBuilder({ page })
    .include("croft-app")
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
    .analyze();
  const found = violations.flatMap((v) =>
    v.nodes
      .filter((n) => !(v.id === "aria-allowed-attr" && n.html.startsWith("<camo-")))
      .filter((n) => !(v.id === "color-contrast" && n.html.includes("disabled")))
      .map((n) => `${v.id}: ${n.target}`),
  );
  expect(found).toEqual([]);
});
