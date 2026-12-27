// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The floating sprout button and its picker in a real browser, against the fake core (L2-18). */

import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";
import { fab, icon, openPicker, picker, pickSprout } from "./picker.ts";

const names = (page: Page) =>
  picker(page)
    .locator("button[data-id]")
    .evaluateAll((all) => all.map((b) => b.querySelector(".name")?.textContent));
const heading = (page: Page, name: string) => page.getByRole("heading", { name });
const entry = (page: Page, text: string) =>
  page.locator(`croft-sprout-button camo-menu-item[text="${text}"]:visible`);
const fieldButton = (page: Page) => page.locator("croft-field-menu camo-icon-button");
const switchField = async (page: Page, name: string) => {
  await fieldButton(page).click();
  await page.locator(`camo-menu-item[text="${name}"]`).click();
  await expect(fieldButton(page)).toHaveAttribute("label", `Field: ${name}`);
};
const box = async (page: Page) => {
  const at = await fab(page).boundingBox();
  if (!at) throw new Error("no button");
  return at;
};
/** A tile's box once it has stopped moving: the picker animates when it opens and reorders. */
const settled = async (locator: ReturnType<typeof icon>) => {
  let last = await locator.boundingBox();
  for (let tries = 0; tries < 20; tries++) {
    await locator.page().waitForTimeout(100);
    const now = await locator.boundingBox();
    if (now && last && now.x === last.x && now.y === last.y) return now;
    last = now;
  }
  return last;
};
const drag = async (page: Page, to: { x: number; y: number }, steps = 8) => {
  const at = await box(page);
  await page.mouse.move(at.x + 22, at.y + 22);
  await page.mouse.down();
  await page.mouse.move(to.x, to.y, { steps });
  // Held still before letting go: a drop, not a throw.
  await page.waitForTimeout(120);
  await page.mouse.up();
};

const open = async (page: Page) => {
  await page.goto("/?platform=mac");
  await expect(fab(page)).toBeVisible();
};

test("FR-3 there is no sprout rail", async ({ page }) => {
  await open(page);
  await expect(page.locator("croft-dock")).toHaveCount(0);
});

test("FR-3 a tap opens the picker with the profile's sprouts, and choosing one focuses it", async ({
  page,
}) => {
  await open(page);
  await expect(picker(page)).toBeHidden();
  await fab(page).click();
  expect(await names(page)).toEqual(["Graft", "Pollen", "Tend"]);
  await icon(page, "Pollen").click();
  await expect(heading(page, "Pollen")).toBeVisible();
  await expect(picker(page)).toBeHidden();
  await openPicker(page);
  await expect(icon(page, "Pollen")).toHaveAttribute("aria-current", "true");
  await expect(icon(page, "Graft")).toHaveAttribute("aria-current", "false");
});

test("FR-3 a press that moves under 5 px is a tap and doesn't move the button", async ({
  page,
}) => {
  await open(page);
  const before = await box(page);
  await page.mouse.move(before.x + 22, before.y + 22);
  await page.mouse.down();
  await page.mouse.move(before.x + 25, before.y + 24);
  await page.mouse.up();
  await expect(picker(page)).toBeVisible();
  const after = await box(page);
  expect([after.x, after.y]).toEqual([before.x, before.y]);
});

test("FR-3 a drag moves the button and it snaps to the nearest edge, keeping its place along it", async ({
  page,
}) => {
  await open(page);
  const view = page.viewportSize();
  if (!view) throw new Error("no viewport");
  await drag(page, { x: 120, y: view.height / 2 });
  await expect(picker(page)).toBeHidden();
  await expect.poll(async () => (await box(page)).x).toBe(8);
  expect(Math.abs((await box(page)).y + 22 - view.height / 2)).toBeLessThan(30);

  // Near the top right, it falls into the corner.
  await drag(page, { x: view.width - 40, y: 30 });
  await expect.poll(async () => (await box(page)).x).toBe(view.width - 44 - 8);
  expect((await box(page)).y).toBe(8);

  // A tap after a drag opens the picker; the drag itself did not.
  await fab(page).click();
  await expect(picker(page)).toBeVisible();
});

test("FR-3 the place is kept per field", async ({ page }) => {
  await open(page);
  const view = page.viewportSize();
  if (!view) throw new Error("no viewport");
  await drag(page, { x: 100, y: 200 });
  await expect.poll(async () => (await box(page)).x).toBe(8);
  const placed = await box(page);
  await switchField(page, "Streaming");
  await switchField(page, "Software");
  const back = await box(page);
  expect([back.x, back.y]).toEqual([placed.x, placed.y]);
});

test("FR-3 the picker opens toward the room beside the button and stays in the window", async ({
  page,
}) => {
  await open(page);
  const view = page.viewportSize();
  if (!view) throw new Error("no viewport");
  await fab(page).click();
  const list = await picker(page).boundingBox();
  if (!list) throw new Error("no picker");
  expect(list.x).toBeGreaterThanOrEqual(0);
  expect(list.x + list.width).toBeLessThanOrEqual(view.width);
  expect(list.y).toBeGreaterThanOrEqual(0);
  expect(list.y + list.height).toBeLessThanOrEqual(view.height);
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

test("FR-3 mod+shift+D opens the picker on the focused sprout, Escape closes it", async ({
  page,
}) => {
  await open(page);
  await pickSprout(page, "Pollen");
  await page.keyboard.press("Meta+Shift+KeyD");
  await expect(picker(page)).toBeVisible();
  await expect(icon(page, "Pollen")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(picker(page)).toBeHidden();
  await expect(fab(page)).toBeFocused();
  // The same shortcut closes it again.
  await page.keyboard.press("Meta+Shift+KeyD");
  await expect(picker(page)).toBeVisible();
  await page.keyboard.press("Meta+Shift+KeyD");
  await expect(picker(page)).toBeHidden();
});

test("NFR-8 the picker is one tab stop with arrow keys across the grid", async ({ page }) => {
  await open(page);
  await fab(page).focus();
  await page.keyboard.press("ArrowDown");
  await expect(picker(page)).toBeVisible();
  await expect(icon(page, "Graft")).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(icon(page, "Pollen")).toBeFocused();
  await expect(icon(page, "Pollen")).toHaveAttribute("tabindex", "0");
  await expect(icon(page, "Graft")).toHaveAttribute("tabindex", "-1");
  await page.keyboard.press("ArrowLeft");
  // Three to a row: Add Sprout starts the second row, under Graft.
  await page.keyboard.press("ArrowDown");
  await expect(icon(page, "Add Sprout")).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(icon(page, "Graft")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(heading(page, "Graft")).toBeVisible();
});

test("FR-3 reorder persists per field", async ({ page }) => {
  await open(page);
  await openPicker(page);
  await icon(page, "Graft").focus();
  await page.keyboard.press("Alt+ArrowRight");
  await expect.poll(() => names(page)).toEqual(["Pollen", "Graft", "Tend"]);
  await expect(icon(page, "Graft")).toBeFocused();

  // Dragging does the same, and doesn't focus the sprout dragged.
  const from = await settled(icon(page, "Tend"));
  const to = await settled(icon(page, "Pollen"));
  if (!from || !to) throw new Error("no entries");
  await page.mouse.move(from.x + 42, from.y + 42);
  await page.mouse.down();
  await page.mouse.move(to.x + 42, to.y + 42, { steps: 8 });
  await page.mouse.up();
  await expect.poll(() => names(page)).toEqual(["Tend", "Pollen", "Graft"]);
  await expect(heading(page, "Tend")).toHaveCount(0);

  await page.keyboard.press("Escape");
  await switchField(page, "Streaming");
  await expect(fab(page)).toHaveCount(0);
  await switchField(page, "Software");
  await openPicker(page);
  await expect.poll(() => names(page)).toEqual(["Tend", "Pollen", "Graft"]);
});

test("FR-3 badges come from sprouts and say so", async ({ page }) => {
  await open(page);
  await openPicker(page);
  const badges = (id: string, badge: object) =>
    page.evaluate(
      ([i, b]) =>
        (window as unknown as { croftBadges: { set(i: string, b: object): void } }).croftBadges.set(
          i as string,
          b as object,
        ),
      [id, badge] as const,
    );
  const count = page.locator("croft-sprout-button camo-badge");
  await badges("acme.graft", { count: 3 });
  await expect(page.locator('croft-sprout-button camo-badge[count="3"]')).toBeVisible();
  await badges("acme.tend", { dot: true });
  await expect(count).toHaveCount(2);
  await badges("acme.graft", {});
  await expect(count).toHaveCount(1);
});

test("FR-3 the menu disables in this field and uninstalls after asking", async ({ page }) => {
  await open(page);
  const menu = async (sprout: string, text: string) => {
    await openPicker(page);
    await icon(page, sprout).click({ button: "right" });
    await entry(page, text).click();
  };
  await menu("Pollen", "Disable in this field");
  await openPicker(page);
  await expect.poll(() => names(page)).toEqual(["Graft", "Tend"]);

  await menu("Tend", "Uninstall…");
  await expect(page.getByText("Uninstall Tend?")).toBeVisible();
  await page.locator('camo-button[text="Cancel"]').click();
  await openPicker(page);
  await expect.poll(() => names(page)).toEqual(["Graft", "Tend"]);
  // The menu still works after a dialog (WebKit once left it marked open).
  await menu("Tend", "Uninstall…");
  await page.locator('camo-button[text="Uninstall"]').click();
  // One sprout is left: there is nothing to switch to, so the button goes away (#301).
  await expect(fab(page)).toBeHidden();
});

test("FR-3 the menu's Show in Sprouts opens Settings › Sprouts", async ({ page }) => {
  await open(page);
  await openPicker(page);
  await icon(page, "Graft").click({ button: "right" });
  await entry(page, "Show in Sprouts").click();
  await expect(page.locator("croft-settings")).toBeVisible();
});

test("FR-3 the button is hidden while one sprout is on, and shows at two (#301)", async ({
  page,
}) => {
  await open(page);
  await expect(fab(page)).toBeVisible();
  const menu = async (sprout: string, text: string) => {
    await openPicker(page);
    await icon(page, sprout).click({ button: "right" });
    await entry(page, text).click();
  };
  await menu("Pollen", "Disable in this field");
  await menu("Tend", "Disable in this field");
  await expect(fab(page)).toBeHidden();
});

test("FR-3 the picker ends with Add Sprout, which installs the sprout", async ({ page }) => {
  await open(page);
  await openPicker(page);
  await icon(page, "Add Sprout").click();
  await page.locator('camo-button[text="Install"]').click();
  await openPicker(page);
  await expect.poll(() => names(page)).toEqual(["Graft", "Pollen", "Tend", "Notes"]);
});

test("FR-3 the button fades when idle and a click outside closes the picker", async ({ page }) => {
  await open(page);
  expect(await fab(page).evaluate((el) => getComputedStyle(el).opacity)).toBe("0.45");
  await fab(page).hover();
  await expect.poll(() => fab(page).evaluate((el) => getComputedStyle(el).opacity)).toBe("1");
  await fab(page).click();
  await expect(picker(page)).toBeVisible();
  await page.locator("croft-title-bar").click({ position: { x: 300, y: 5 } });
  await expect(picker(page)).toBeHidden();
});

test("NFR-8 the button and picker pass axe", async ({ page }) => {
  await open(page);
  await openPicker(page);
  // Axe reads colors, which are mid-fade while the panel pops in.
  await picker(page).evaluate((el) => Promise.all(el.getAnimations().map((a) => a.finished)));
  const { violations } = await new AxeBuilder({ page }).include("croft-app").analyze();
  // As elsewhere: axe can't read the roles Camouflage sets through ElementInternals.
  const found = violations.flatMap((v) =>
    v.nodes
      .filter((n) => !(v.id === "aria-allowed-attr" && n.html.startsWith("<camo-")))
      .map((n) => `${v.id}: ${n.target}`),
  );
  expect(found).toEqual([]);
});

test("FR-8 the live sprout count is in Settings › About", async ({ page }) => {
  await open(page);
  await pickSprout(page, "Graft");
  await page.keyboard.press("Meta+Comma");
  await page.locator("croft-settings").getByRole("button", { name: "About" }).click();
  await expect(page.locator("croft-settings").getByText(/\d+ live sprouts?\./)).toBeVisible();
});

test("FR-3 the button hides while the picker is open and returns when it closes", async ({
  page,
}) => {
  await open(page);
  await fab(page).click();
  await expect(picker(page)).toBeVisible();
  await expect(fab(page)).toBeHidden();
  // A touch outside the panel closes it.
  await page.locator("main").click({ position: { x: 20, y: 20 } });
  await expect(picker(page)).toBeHidden();
  await expect(fab(page)).toBeVisible();
  // So does choosing a sprout.
  await fab(page).click();
  await expect(fab(page)).toBeHidden();
  await icon(page, "Graft").click();
  await expect(picker(page)).toBeHidden();
  await expect(fab(page)).toBeVisible();
});
