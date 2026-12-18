// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The sprout dock in a real browser, against the fake core (H8, H9). */

import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";

const dock = (page: Page) => page.locator("croft-dock");
const bar = (page: Page) => page.getByRole("navigation", { name: "Sprout dock" });
const tools = (page: Page) => page.getByRole("toolbar", { name: "Sprouts" });
const icon = (page: Page, name: string) => tools(page).getByRole("button", { name, exact: true });
const names = (page: Page) =>
  tools(page)
    .locator("button[data-id]")
    .evaluateAll((all) => all.map((b) => b.getAttribute("aria-label")));
const entry = (page: Page, text: string) =>
  page.locator(`croft-dock camo-menu-item[text="${text}"]:visible`);
const heading = (page: Page, name: string) => page.getByRole("heading", { name });
const fieldButton = (page: Page) => page.locator("croft-field-menu camo-icon-button");
const switchField = async (page: Page, name: string) => {
  await fieldButton(page).click();
  await page.locator(`camo-menu-item[text="${name}"]`).click();
  await expect(fieldButton(page)).toHaveAttribute("label", `Field: ${name}`);
};

const dockButton = (page: Page) => page.locator("croft-status-bar .dock-button button");
const option = (page: Page, text: string) =>
  page.locator(`croft-status-bar camo-menu-item[text="${text}"]`);
const choose = async (page: Page, text: string) => {
  await dockButton(page).click({ button: "right" });
  await option(page, text).click();
};

const open = async (page: Page) => {
  await page.goto("/?platform=mac");
  await expect(icon(page, "Graft")).toBeVisible();
};

const menu = async (page: Page, sprout: string, text: string) => {
  await icon(page, sprout).click({ button: "right" });
  await entry(page, text).click();
};

test("FR-3 one 40 by 30 icon per sprout; tapping one focuses its workbench", async ({ page }) => {
  await open(page);
  expect(await names(page)).toEqual(["Graft", "Pollen", "Tend"]);
  const box = await icon(page, "Graft").boundingBox();
  expect([box?.width, box?.height]).toEqual([40, 30]);
  await icon(page, "Pollen").click();
  await expect(heading(page, "Pollen")).toBeVisible();
  await expect(icon(page, "Pollen")).toHaveAttribute("aria-pressed", "true");
  await expect(icon(page, "Graft")).toHaveAttribute("aria-pressed", "false");
});

test("FR-3 sprouts are reached from the keyboard", async ({ page }) => {
  await open(page);
  await page.keyboard.press("Meta+Digit2");
  await expect(heading(page, "Pollen")).toBeVisible();
  await page.keyboard.press("Meta+Alt+BracketRight");
  await expect(heading(page, "Tend")).toBeVisible();
  await page.keyboard.press("Meta+Alt+BracketRight");
  await expect(heading(page, "Graft")).toBeVisible();
  await page.keyboard.press("Meta+Alt+BracketLeft");
  await expect(heading(page, "Tend")).toBeVisible();
  await page.keyboard.press("Meta+Alt+Semicolon");
  await expect(heading(page, "Graft")).toBeVisible();
});

test("NFR-8 the dock is one tab stop with arrow keys", async ({ page }) => {
  await open(page);
  await icon(page, "Graft").focus();
  await page.keyboard.press("ArrowDown");
  await expect(icon(page, "Pollen")).toBeFocused();
  await expect(icon(page, "Pollen")).toHaveAttribute("tabindex", "0");
  await expect(icon(page, "Graft")).toHaveAttribute("tabindex", "-1");
  await page.keyboard.press("End");
  await expect(icon(page, "Add Sprout")).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(icon(page, "Graft")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(heading(page, "Graft")).toBeVisible();
});

test("FR-3 reorder persists per field", async ({ page }) => {
  await open(page);
  await icon(page, "Graft").focus();
  await page.keyboard.press("Alt+ArrowDown");
  await expect.poll(() => names(page)).toEqual(["Pollen", "Graft", "Tend"]);
  await expect(icon(page, "Graft")).toBeFocused();

  // Dragging does the same, and doesn't focus the sprout dragged.
  const from = await icon(page, "Tend").boundingBox();
  const to = await icon(page, "Pollen").boundingBox();
  if (!from || !to) throw new Error("no icons");
  await page.mouse.move(from.x + 20, from.y + 15);
  await page.mouse.down();
  await page.mouse.move(to.x + 20, to.y + 4, { steps: 8 });
  await page.mouse.up();
  await expect.poll(() => names(page)).toEqual(["Tend", "Pollen", "Graft"]);
  await expect(heading(page, "Tend")).toHaveCount(0);

  await switchField(page, "Streaming");
  await expect(dock(page)).toHaveCount(0);
  await switchField(page, "Software");
  await expect.poll(() => names(page)).toEqual(["Tend", "Pollen", "Graft"]);
});

test("FR-3 the dock works pinned and floating", async ({ page }) => {
  await open(page);
  expect((await bar(page).boundingBox())?.x).toBe(6); // the panel gap
  await icon(page, "Graft").click({ button: "right" });
  await expect(entry(page, "Auto-hide")).toHaveAttribute("disabled", "");
  await expect(entry(page, "Check for updates")).toHaveAttribute("disabled", "");
  await entry(page, "Float dock").click();
  const grip = page.getByRole("button", { name: "Move dock (arrow keys)" });
  await expect(grip).toBeVisible();
  const start = await bar(page).boundingBox();
  const hold = await grip.boundingBox();
  if (!start || !hold) throw new Error("no bar");
  await page.mouse.move(hold.x + 10, hold.y + 5);
  await page.mouse.down();
  await page.mouse.move(hold.x + 310, hold.y + 55, { steps: 8 });
  await page.mouse.up();
  const moved = await bar(page).boundingBox();
  expect(moved?.x).toBeGreaterThan(start.x + 250);
  await grip.focus();
  await page.keyboard.press("ArrowRight");
  await expect.poll(async () => (await bar(page).boundingBox())?.x).toBeGreaterThan(moved?.x ?? 0);
  await icon(page, "Tend").click();
  await expect(heading(page, "Tend")).toBeVisible();
  await menu(page, "Graft", "Pin dock");
  await expect(grip).toHaveCount(0);
  expect((await bar(page).boundingBox())?.x).toBe(6); // the panel gap
});

test("FR-3 auto-hide hides after 2 s and returns on edge hover or mod+shift+D", async ({
  page,
}) => {
  await page.clock.install();
  await open(page);
  await menu(page, "Graft", "Float dock");
  await menu(page, "Graft", "Auto-hide");
  // Neither the pointer nor the keyboard is on it.
  await page.mouse.move(600, 400);
  await page.locator("main").click();
  await page.clock.fastForward(1500);
  await expect(bar(page)).not.toHaveAttribute("data-hidden", "");
  await page.clock.fastForward(600);
  await expect(bar(page)).toHaveAttribute("data-hidden", "");

  await page.mouse.move(2, 300);
  await expect(bar(page)).not.toHaveAttribute("data-hidden", "");
  await page.mouse.move(600, 400);
  await page.clock.fastForward(2100);
  await expect(bar(page)).toHaveAttribute("data-hidden", "");

  await page.keyboard.press("Meta+Shift+KeyD");
  await expect(bar(page)).not.toHaveAttribute("data-hidden", "");
  await expect(icon(page, "Graft")).toBeFocused();
  await page.clock.fastForward(5000);
  await expect(bar(page)).not.toHaveAttribute("data-hidden", "");
});

test("FR-3 badges come from sprouts and say so", async ({ page }) => {
  await open(page);
  const badges = (id: string, badge: object) =>
    page.evaluate(
      ([i, b]) =>
        (window as unknown as { croftBadges: { set(i: string, b: object): void } }).croftBadges.set(
          i as string,
          b as object,
        ),
      [id, badge] as const,
    );
  await badges("acme.graft", { count: 3 });
  await expect(dock(page).locator('camo-badge[count="3"]')).toBeVisible();
  await badges("acme.tend", { dot: true });
  await expect(dock(page).locator("camo-badge")).toHaveCount(2);
  await badges("acme.graft", {});
  await expect(dock(page).locator("camo-badge")).toHaveCount(1);
});

test("FR-3 the menu disables in this field and uninstalls after asking", async ({ page }) => {
  await open(page);
  await menu(page, "Pollen", "Disable in this field");
  await expect.poll(() => names(page)).toEqual(["Graft", "Tend"]);

  await menu(page, "Tend", "Uninstall…");
  await expect(page.getByText("Uninstall Tend?")).toBeVisible();
  await page.locator('camo-button[text="Cancel"]').click();
  await expect.poll(() => names(page)).toEqual(["Graft", "Tend"]);
  // The menu still works after a dialog (WebKit once left it marked open).
  await menu(page, "Tend", "Uninstall…");
  await page.locator('camo-button[text="Uninstall"]').click();
  await expect.poll(() => names(page)).toEqual(["Graft"]);

  await menu(page, "Graft", "Show in Sprouts");
  await expect(page.locator("croft-settings")).toBeVisible();
});

test("FR-3 the dock ends with Add Sprout, which installs into the dock", async ({ page }) => {
  await open(page);
  await icon(page, "Add Sprout").click();
  await page.locator('camo-button[text="Install"]').click();
  await expect.poll(() => names(page)).toEqual(["Graft", "Pollen", "Tend", "Notes"]);
});

test("NFR-8 the dock passes axe", async ({ page }) => {
  await open(page);
  await icon(page, "Graft").click();
  const results = await new AxeBuilder({ page }).include(["croft-app", "croft-dock"]).analyze();
  expect(results.violations).toEqual([]);
});

test("FR-3 the rail is icons only until expanded, then shows names too", async ({ page }) => {
  await open(page);
  await expect(icon(page, "Graft").getByText("Graft")).toHaveCount(0);
  expect(await bar(page).evaluate((el) => getComputedStyle(el).borderTopLeftRadius)).toBe("10px");

  await dockButton(page).click();
  await expect(dockButton(page)).toHaveAttribute("aria-expanded", "true");
  await expect(icon(page, "Graft").getByText("Graft")).toBeVisible();
  await expect(bar(page).getByText("Add Sprout")).toBeVisible();
  expect((await bar(page).boundingBox())?.width).toBe(180);
  expect((await bar(page).locator("hr").boundingBox())?.width).toBe(168);
  const button = await dockButton(page).boundingBox();
  // At the bottom left, in the status bar.
  const status = await page.locator("croft-status-bar").boundingBox();
  expect(button?.x).toBe(0);
  expect(button?.y ?? 0).toBeGreaterThanOrEqual(status?.y ?? Infinity);
  await expect(page.locator("croft-title-bar .dock-button")).toHaveCount(0);

  await dockButton(page).click();
  await expect(icon(page, "Graft").getByText("Graft")).toHaveCount(0);
  expect((await bar(page).boundingBox())?.width).toBe(52);
});

test("FR-3 a right click on the dock button offers its options and ticks what's in use", async ({
  page,
}) => {
  await open(page);
  await dockButton(page).click({ button: "right" });
  await expect(option(page, "Collapsed")).toHaveAttribute("checked", "");
  await expect(option(page, "Docked")).toHaveAttribute("checked", "");
  await option(page, "Floating").click();
  await expect(dock(page)).toHaveAttribute("floating", "");
  await choose(page, "Docked");
  await expect(dock(page)).not.toHaveAttribute("floating", "");
});

test("FR-3 each field keeps its rail expanded or collapsed", async ({ page }) => {
  await open(page);
  await choose(page, "Expanded");
  await switchField(page, "Streaming");
  await switchField(page, "Software");
  await expect(icon(page, "Graft").getByText("Graft")).toBeVisible();
});
