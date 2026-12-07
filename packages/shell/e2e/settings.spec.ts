// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The Settings tab in a real browser, against the fake core (H19–H21). */

import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";

const settings = (page: Page) => page.locator("croft-settings");
const treeRow = (page: Page) => page.locator("croft-file-tree li").last();
const nav = (page: Page, name: string) => settings(page).getByRole("button", { name, exact: true });

const open = async (page: Page) => {
  await page.goto("/?platform=mac");
  await expect(page.locator("croft-file-tree").getByText("README.md")).toBeVisible();
  await page.keyboard.press("Meta+Comma");
  await expect(settings(page).getByRole("heading", { name: "Look" })).toBeVisible();
};
const height = async (page: Page) => (await treeRow(page).boundingBox())?.height ?? 0;
const background = (page: Page) =>
  page.locator("croft-app .window").evaluate((el) => getComputedStyle(el).backgroundColor);

test("FR-11 changing density and theme applies at once", async ({ page }) => {
  await open(page);
  expect(Math.round(await height(page))).toBe(24);
  await settings(page).getByRole("radio", { name: "Comfortable" }).check();
  await expect.poll(() => height(page)).toBeGreaterThan(40);
  await settings(page).getByRole("radio", { name: "Compact" }).check();
  await expect.poll(async () => Math.round(await height(page))).toBe(24);
  const dark = await background(page);
  await settings(page).getByRole("radio", { name: "One Light" }).check();
  await expect.poll(() => background(page)).not.toBe(dark);
});

test("FR-11 comfortable chips fit in the title bar", async ({ page }) => {
  await open(page);
  await settings(page).getByRole("radio", { name: "Comfortable" }).check();
  const chip = page.locator('camo-chip[label="graft"]');
  await expect.poll(async () => (await chip.boundingBox())?.height).toBeGreaterThan(28);
  const row = await page.locator("croft-project-chips nav").boundingBox();
  const box = await chip.boundingBox();
  if (!row || !box) throw new Error("no chips");
  expect(box.y).toBeGreaterThanOrEqual(row.y);
  expect(box.y + box.height).toBeLessThanOrEqual(row.y + row.height);
});

test("FR-11 Storage shows numbers and its buttons clear them", async ({ page }) => {
  await open(page);
  await nav(page, "Storage").click();
  await expect(settings(page).getByRole("cell", { name: "Graft 0.2.0" })).toBeVisible();
  await expect(settings(page).getByText("120 MB")).toBeVisible();
  await settings(page).locator('camo-button[aria-label="Clear the tool cache"]').click();
  await expect(settings(page).getByText("120 MB")).toHaveCount(0);
});

test("FR-11 Memory shows numbers and keeps the budget", async ({ page }) => {
  await open(page);
  await nav(page, "Memory").click();
  await expect(settings(page).getByRole("cell", { name: "84 MB" })).toBeVisible();
  const budget = settings(page).getByRole("spinbutton");
  await expect(budget).toHaveValue("600");
  await budget.fill("800");
  await budget.press("Tab");
  await nav(page, "Look").click();
  await nav(page, "Memory").click();
  await expect(settings(page).getByRole("spinbutton")).toHaveValue("800");
});

test("FR-11 unbuilt pages say so, and Close returns to the workbench", async ({ page }) => {
  await open(page);
  await nav(page, "Agents").click();
  await expect(settings(page).getByText("Agents connect once Croft")).toBeVisible();
  await settings(page).locator('camo-button[text="Close"]').click();
  await expect(settings(page)).toHaveCount(0);
  await expect(page.getByText("No sprout focused.")).toBeVisible();
});

for (const name of ["Look", "Storage", "Memory"]) {
  test(`NFR-8 axe finds nothing in Settings › ${name}`, async ({ page }) => {
    await open(page);
    await nav(page, name).click();
    await expect(settings(page).getByRole("heading", { name })).toBeVisible();
    const { violations } = await new AxeBuilder({ page })
      .include("croft-app")
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
      .analyze();
    // As in the title bar's test: axe can't read the roles Camouflage sets through ElementInternals,
    // and disabled controls are exempt from contrast.
    const found = violations.flatMap((v) =>
      v.nodes
        .filter((n) => !(v.id === "aria-allowed-attr" && n.html.startsWith("<camo-")))
        .filter((n) => !(v.id === "color-contrast" && n.html.includes("disabled")))
        .map((n) => `${v.id}: ${n.target}`),
    );
    expect(found).toEqual([]);
  });
}
