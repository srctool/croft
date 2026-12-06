// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The status bar, toasts and notification center in a real browser (H24). */

import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";

const bell = (page: Page) => page.locator("croft-notification-center camo-icon-button").first();
const toast = (page: Page) => page.locator("camo-snackbar");
const rows = (page: Page) => page.locator("croft-notification-center li");

const open = async (page: Page) => {
  await page.goto("/?platform=mac");
  await expect(page.locator("croft-status-bar footer")).toBeVisible();
};
const post = (page: Page, level: string, message: string) =>
  page.evaluate(
    ([l, m]) => {
      const fake = (window as unknown as { croftNotices: { post(l: string, m: string): void } })
        .croftNotices;
      fake.post(l as string, m as string);
    },
    [level, message],
  );

test("FR-8 the bar is 22 px and the memory item opens Settings › Memory", async ({ page }) => {
  await open(page);
  expect((await page.locator("croft-status-bar footer").boundingBox())?.height).toBe(22);
  await page.getByRole("button", { name: "0 live sprouts" }).click();
  await expect(page.getByText("Settings › Memory isn’t built yet.")).toBeVisible();
});

test("FR-8 sprouts' items sit left, jobs appear only after 300 ms", async ({ page }) => {
  await open(page);
  await page.locator("croft-status-bar").evaluate((el) => {
    Object.assign(el, {
      status: {
        items: [{ id: "branch", text: "main" }],
        liveSprouts: 2,
        memoryMb: 90,
        jobs: [{ id: "i", title: "Indexing" }],
        restarting: "tests",
      },
    });
  });
  const bar = page.locator("croft-status-bar");
  await expect(bar.getByText("Indexing")).toHaveCount(0);
  await expect(bar.getByText("Indexing")).toBeVisible();
  await expect(bar.getByText("Restarting tests…")).toBeVisible();
  const left = (await bar.getByText("main").boundingBox())?.x ?? 999;
  const right = (await bar.getByText("2 live sprouts · 90 MB").boundingBox())?.x ?? 0;
  expect(left).toBeLessThan(right);
});

test("FR-9 a notification shows a toast and stays in the center with a count", async ({ page }) => {
  await open(page);
  await post(page, "info", "An update is ready");
  await expect(toast(page)).toHaveAttribute("message", "An update is ready");
  const box = await toast(page).boundingBox();
  const view = page.viewportSize();
  if (!box || !view) throw new Error("no toast");
  expect(view.width - (box.x + box.width)).toBeLessThan(20);
  expect(box.y).toBeGreaterThan(view.height / 2);
  await expect(bell(page)).toHaveAttribute("label", "Notifications, 1 unread");
  await bell(page).click();
  await expect(rows(page)).toHaveText([/An update is ready/]);
  await expect(bell(page)).toHaveAttribute("label", "Notifications");
});

test("FR-9 dismissing a toast keeps it in the center", async ({ page }) => {
  await open(page);
  await post(page, "error", "The helper stopped");
  await toast(page).getByRole("button", { name: "Dismiss" }).click();
  await expect(toast(page)).toHaveCount(0);
  await expect(bell(page)).toHaveAttribute("label", "Notifications, 1 unread");
  await bell(page).click();
  await expect(rows(page)).toHaveCount(1);
  await page.locator('camo-icon-button[label="Dismiss notification"]').click();
  await expect(page.getByText("Nothing needs your attention.")).toBeVisible();
});

test("FR-9 Clear all empties the list", async ({ page }) => {
  await open(page);
  await post(page, "info", "one");
  await post(page, "info", "two");
  await bell(page).click();
  await expect(rows(page)).toHaveCount(2);
  await page.locator('camo-button[text="Clear all"]').click();
  await expect(rows(page)).toHaveCount(0);
});

test("NFR-8 F6 reaches the status bar, and axe finds nothing new", async ({ page }) => {
  await open(page);
  await page.keyboard.press("Shift+F6");
  await expect(page.locator("croft-status-bar footer")).toBeFocused();
  await post(page, "warning", "Disk is nearly full");
  await bell(page).click();
  const { violations } = await new AxeBuilder({ page })
    .include("croft-app")
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
    .analyze();
  // As in the title bar's test: axe can't read the roles Camouflage sets through ElementInternals.
  const found = violations.flatMap((v) =>
    v.nodes
      .filter((n) => !(v.id === "aria-allowed-attr" && n.html.startsWith("<camo-")))
      .map((n) => `${v.id}: ${n.target}`),
  );
  expect(found).toEqual([]);
});
