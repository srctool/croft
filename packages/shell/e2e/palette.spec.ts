// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The command palette in a real browser, against the fake core (H12). */

import { expect, type Page, test } from "@playwright/test";

const palette = (page: Page) => page.locator("camo-command-palette");
const rows = (page: Page) => palette(page).getByRole("option");
const input = (page: Page) => palette(page).locator("input");
const chip = (page: Page, name: string) =>
  page.locator(`croft-project-chips .tab[data-name="${name}"]`);
const fieldButton = (page: Page) => page.locator("croft-field-menu camo-icon-button");

const open = async (page: Page, typed = "") => {
  await page.goto("/?platform=mac");
  await expect(page.locator("croft-file-tree").getByText("README.md")).toBeVisible();
  await page.keyboard.press("Meta+Shift+KeyP");
  await expect(input(page)).toBeFocused();
  if (typed) await page.keyboard.type(typed);
};

test("FR-10 no prefix finds files and reveals the chosen one in the tree", async ({ page }) => {
  await open(page, "main");
  await expect(rows(page).first()).toContainText("main.rs");
  await page.keyboard.press("Enter");
  await expect(palette(page).locator("dialog")).toBeHidden();
  await expect(page.locator('croft-file-tree li[aria-selected="true"]')).toContainText("main.rs");
});

test("FR-10 > lists commands under their source", async ({ page }) => {
  await open(page, ">");
  await expect(palette(page).getByText("Croft", { exact: true })).toBeVisible();
  await expect(rows(page).filter({ hasText: "Add Sprout…" })).toBeVisible();
  await expect(rows(page).filter({ hasText: "Install and Configure Sprouts…" })).toBeVisible();
  await page.keyboard.type("new field");
  await expect(rows(page).first()).toContainText("New Field…");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("heading", { name: "Set up a field" })).toBeVisible();
});

test("FR-10 @ switches project and # switches field", async ({ page }) => {
  await open(page, "@graf");
  await expect(rows(page)).toHaveCount(1);
  await page.keyboard.press("Enter");
  await expect(chip(page, "graft")).toHaveAttribute("aria-pressed", "true");
  await page.keyboard.press("Meta+Shift+KeyP");
  // The palette loads its lists before it opens: typing earlier loses the keys.
  await expect(input(page)).toBeFocused();
  await page.keyboard.type("#stream");
  await expect(rows(page).first()).toContainText("Streaming");
  await page.keyboard.press("Enter");
  await expect(fieldButton(page)).toHaveAttribute("label", "Field: Streaming");
});

test("FR-10 Install and Configure Sprouts opens the Sprouts page", async ({ page }) => {
  await open(page, ">install and configure");
  await expect(rows(page).first()).toContainText("Install and Configure Sprouts…");
  await page.keyboard.press("Enter");
  await expect(page.locator("croft-sprouts-page")).toBeVisible();
});

test("FR-10 Esc closes and returns focus", async ({ page }) => {
  await page.goto("/?platform=mac");
  await expect(page.locator("croft-file-tree").getByText("README.md")).toBeVisible();
  await fieldButton(page).focus();
  await page.keyboard.press("Meta+Shift+KeyP");
  await expect(input(page)).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(palette(page).locator("dialog")).toBeHidden();
  await expect(fieldButton(page)).toBeFocused();
});

test("FR-10 nothing matching says so", async ({ page }) => {
  await open(page, "zzzz");
  await expect(palette(page).getByText("No results")).toBeVisible();
});
