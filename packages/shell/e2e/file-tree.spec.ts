// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The shared file tree and the project chips in a real browser, against the fake core. */

import { expect, type Page, test } from "@playwright/test";

const chip = (page: Page, name: string) =>
  page.locator(`croft-project-chips .tab[data-name="${name}"]`);
const tree = (page: Page) => page.locator("croft-file-tree");
const row = (page: Page, name: string) => tree(page).getByText(name, { exact: true });

const open = async (page: Page) => {
  await page.goto("/?platform=mac");
  await expect(row(page, "README.md")).toBeVisible();
};

test("FR-4 the tree shows the active project and loads folders as they open", async ({ page }) => {
  await open(page);
  await expect(tree(page).locator("h2")).toHaveText("croft");
  await expect(row(page, "main.rs")).toHaveCount(0);
  await row(page, "src").click();
  await page.keyboard.press("ArrowRight");
  await expect(row(page, "main.rs")).toBeVisible();
  await chip(page, "graft").click();
  await expect(tree(page).locator("h2")).toHaveText("graft");
  await expect(row(page, "main.rs")).toHaveCount(0);
});

test("FR-6 each project gets its open folders and selection back", async ({ page }) => {
  await open(page);
  await row(page, "src").click();
  await page.keyboard.press("ArrowRight");
  await row(page, "main.rs").click();
  await chip(page, "graft").click();
  await expect(tree(page).locator("h2")).toHaveText("graft");
  await chip(page, "croft").click();
  await expect(row(page, "main.rs")).toBeVisible();
  await expect(tree(page).locator('li[aria-selected="true"]')).toContainText("main.rs");
});

test("FR-4 a workbench can hide or replace the tree and the selection survives", async ({
  page,
}) => {
  await open(page);
  await row(page, "README.md").click();
  const mode = (value: string) =>
    tree(page).evaluate((el, m) => {
      el.setAttribute("mode", m);
    }, value);
  await mode("hide");
  await expect(tree(page)).toBeHidden();
  await mode("replace");
  await expect(row(page, "README.md")).toHaveCount(0);
  await mode("show");
  await expect(tree(page).locator('li[aria-selected="true"]')).toContainText("README.md");
});

test("FR-2 chips are reordered by dragging, and a drag doesn't switch projects", async ({
  page,
}) => {
  await open(page);
  const from = await chip(page, "camouflage").boundingBox();
  const to = await chip(page, "croft").boundingBox();
  if (!from || !to) throw new Error("no chips");
  await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
  await page.mouse.down();
  await page.mouse.move(to.x + to.width / 2, to.y + to.height / 2, { steps: 5 });
  await page.mouse.up();
  await expect(page.locator("croft-project-chips .tab").first()).toHaveAttribute(
    "data-name",
    "camouflage",
  );
  await expect(chip(page, "croft")).toHaveAttribute("aria-pressed", "true");
  await chip(page, "graft").click();
  await expect(chip(page, "graft")).toHaveAttribute("aria-pressed", "true");
});

test("FR-6 closing the last project removes the tree", async ({ page }) => {
  await open(page);
  for (let i = 0; i < 3; i++) {
    await page.keyboard.press("Meta+KeyP");
    await page.locator('croft-project-menu camo-list-item[headline="Close Project"]').click();
  }
  await expect(tree(page)).toHaveCount(0);
  await expect(page.getByText("No project open.")).toBeVisible();
});

test("NFR-8 F6 reaches the file tree between the dock and the workbench", async ({ page }) => {
  await open(page);
  await page.keyboard.press("F6");
  await page.keyboard.press("F6");
  await expect(page.locator('croft-dock button[aria-label="Graft"]')).toBeFocused();
  await page.keyboard.press("F6");
  await expect(tree(page)).toBeFocused();
  await page.keyboard.press("F6");
  await expect(page.locator("main")).toBeFocused();
});

const width = async (page: Page) => (await tree(page).boundingBox())?.width ?? 0;
const divider = (page: Page) => page.locator('camo-pane[label="Resize file tree"] .divider');

test("FR-4 file rows carry an icon for their type", async ({ page }) => {
  await open(page);
  // `camo-tree` draws a node's icon itself, so compare the drawings of two file types and a folder.
  await row(page, "src").click();
  await page.keyboard.press("ArrowRight");
  await expect(row(page, "main.rs")).toBeVisible();
  const art = (name: string) =>
    tree(page)
      .locator("li", { hasText: name })
      .last()
      .evaluate((li) =>
        [...li.querySelectorAll("svg path")].map((p) => p.getAttribute("d")).join(),
      );
  const [markdown, rust, folder] = [
    await art("README.md"),
    await art("main.rs"),
    await art("docs"),
  ];
  expect(markdown).not.toBe("");
  expect(new Set([markdown, rust, folder]).size).toBe(3);
});

test("FR-4 the file tree's width is dragged, within limits, and kept", async ({ page }) => {
  await open(page);
  expect(Math.abs((await width(page)) - 240)).toBeLessThan(3);
  const drag = async (x: number) => {
    const box = await divider(page).boundingBox();
    if (!box) throw new Error("no divider");
    await page.mouse.move(box.x + box.width / 2, box.y + 100);
    await page.mouse.down();
    // `x` is the width wanted; the tree starts after the dock.
    const left = (await tree(page).boundingBox())?.x ?? 0;
    await page.mouse.move(left + x, box.y + 100, { steps: 5 });
    await page.mouse.up();
  };
  await drag(340);
  expect(Math.abs((await width(page)) - 340)).toBeLessThan(6);
  await drag(20);
  expect(Math.abs((await width(page)) - 160)).toBeLessThan(3);
  await drag(900);
  expect(Math.abs((await width(page)) - 480)).toBeLessThan(3);
  // Switching projects keeps the width.
  await chip(page, "graft").click();
  await expect(tree(page).locator("h2")).toHaveText("graft");
  expect(Math.abs((await width(page)) - 480)).toBeLessThan(3);
});

test("NFR-8 the divider moves with the arrow keys", async ({ page }) => {
  await open(page);
  const before = await width(page);
  await divider(page).focus();
  await page.keyboard.press("ArrowRight");
  expect(await width(page)).toBeGreaterThan(before);
});

test("FR-4 a hidden tree leaves the whole width to the workbench", async ({ page }) => {
  await open(page);
  await tree(page).evaluate((el) => el.setAttribute("mode", "hide"));
  await expect(divider(page)).toBeHidden();
  const main = async () => (await page.locator("main").boundingBox())?.width;
  // Everything beside the 52 px dock and the three 6 px gaps around them.
  await expect.poll(main).toBe((page.viewportSize()?.width ?? 0) - 52 - 18);
  await tree(page).evaluate((el) => el.setAttribute("mode", "show"));
  await expect.poll(async () => Math.abs((await width(page)) - 240)).toBeLessThan(3);
});
