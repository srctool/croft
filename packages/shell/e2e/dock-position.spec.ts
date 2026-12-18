// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The dock at any edge of the window (FR-3, #136), against the fake core. */

import { expect, type Locator, type Page, test } from "@playwright/test";

const bar = (page: Page) => page.getByRole("navigation", { name: "Sprout dock" });
const tools = (page: Page) => page.getByRole("toolbar", { name: "Sprouts" });
const icon = (page: Page, name: string) => tools(page).getByRole("button", { name, exact: true });
const dockButton = (page: Page) => page.locator("croft-status-bar .dock-button button");
const box = async (of: Locator) => {
  const found = await of.boundingBox();
  if (!found) throw new Error("not drawn");
  return found;
};

const open = async (page: Page) => {
  await page.goto("/?platform=mac&areas");
  await icon(page, "Graft").click();
  const stage = page.locator('croft-stage .instance[data-sprout="acme.graft"]');
  await expect(stage.locator(".note")).toHaveCount(0);
};

const settings = async (page: Page) => {
  await icon(page, "Graft").focus();
  await page.keyboard.press("Meta+Comma");
  await expect(page.locator("croft-settings")).toBeVisible();
};
const choose = async (page: Page, edge: string) => {
  await dockButton(page).click({ button: "right" });
  await page.locator(`croft-status-bar camo-menu-item[text="${edge}"]`).click();
};

/** The dock, what's beside it and the window. */
const frame = async (page: Page) => {
  const [dock, work, title, status] = [
    await box(bar(page)),
    await box(page.locator("camo-split-pane")),
    await box(page.locator("croft-title-bar")),
    await box(page.locator("croft-status-bar")),
  ];
  return { dock, work, title, status, width: page.viewportSize()?.width ?? 0 };
};

test("FR-3 the dock docks at the right", async ({ page }) => {
  await open(page);
  await choose(page, "Right");
  const { dock, work, width } = await frame(page);
  expect(Math.round(dock.x + dock.width)).toBe(width - 6);
  expect(Math.round(dock.x - (work.x + work.width))).toBe(6);
  expect(dock.width).toBe(52);
});

test("FR-3 the dock docks at the top, under the title bar, as a row", async ({ page }) => {
  await open(page);
  await choose(page, "Top");
  const { dock, work, title, width } = await frame(page);
  expect(Math.round(dock.y - (title.y + title.height))).toBe(6);
  expect(Math.round(work.y - (dock.y + dock.height))).toBe(6);
  expect([dock.height, Math.round(dock.width)]).toEqual([40, width - 12]);
  const [a, b] = [await box(icon(page, "Graft")), await box(icon(page, "Pollen"))];
  expect([a.y, b.x > a.x]).toEqual([b.y, true]);
  await expect(tools(page)).toHaveAttribute("aria-orientation", "horizontal");
});

test("FR-3 the dock docks at the bottom, above the status bar", async ({ page }) => {
  await open(page);
  await choose(page, "Bottom");
  const { dock, work, status } = await frame(page);
  expect(Math.round(status.y - (dock.y + dock.height))).toBe(6);
  expect(Math.round(dock.y - (work.y + work.height))).toBe(6);
});

test("FR-3 a row of icons shows names when expanded and takes arrow keys", async ({ page }) => {
  await open(page);
  await choose(page, "Bottom");
  await dockButton(page).click();
  await expect(icon(page, "Graft").getByText("Graft")).toBeVisible();
  expect((await box(bar(page))).height).toBe(40);
  await icon(page, "Graft").focus();
  await page.keyboard.press("ArrowRight");
  await expect(icon(page, "Pollen")).toBeFocused();
  await page.keyboard.press("ArrowLeft");
  await expect(icon(page, "Graft")).toBeFocused();
  await page.keyboard.press("Alt+ArrowRight");
  await expect(tools(page).getByRole("button").first()).toHaveAttribute("aria-label", "Pollen");
});

test("FR-3 icons are dragged along a row", async ({ page }) => {
  await open(page);
  await choose(page, "Top");
  const [from, to] = [await box(icon(page, "Tend")), await box(icon(page, "Graft"))];
  await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
  await page.mouse.down();
  await page.mouse.move(to.x + 2, to.y + to.height / 2, { steps: 8 });
  await page.mouse.up();
  await expect(tools(page).getByRole("button").first()).toHaveAttribute("aria-label", "Tend");
});

test("FR-3 moving the dock keeps the sprout's views running", async ({ page }) => {
  await open(page);
  const note = page
    .frameLocator('croft-stage .instance[data-sprout="acme.graft"] .main iframe')
    .getByLabel("Note");
  await note.fill("still here");
  for (const edge of ["Right", "Top", "Bottom", "Floating", "Left"]) await choose(page, edge);
  await expect(note).toHaveValue("still here");
});

test("FR-3 a floating dock stays upright whatever edge it left", async ({ page }) => {
  await open(page);
  await choose(page, "Top");
  await choose(page, "Floating");
  const dock = await box(bar(page));
  expect(dock.width).toBe(52);
  expect(dock.height).toBeGreaterThan(dock.width);
});

test("FR-3 Settings > Look places the dock", async ({ page }) => {
  await open(page);
  await settings(page);
  const radio = (name: string) =>
    page
      .locator("croft-settings fieldset", { hasText: "Sprout dock" })
      .getByRole("radio", { name, exact: true });
  await expect(radio("Left")).toBeChecked();
  await radio("Right").check();
  await expect
    .poll(async () => {
      const dock = await box(bar(page));
      return Math.round(dock.x + dock.width);
    })
    .toBe((page.viewportSize()?.width ?? 0) - 6);
  await radio("Floating").check();
  await expect(page.locator("croft-dock")).toHaveAttribute("floating", "");
  await choose(page, "Top");
  await expect(radio("Top")).toBeChecked();
});
