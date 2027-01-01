// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** A sprout's tool window shows only its view, none of Croft's own chrome (FR-68). */

import { expect, test } from "@playwright/test";

test("FR-68 a tool window has no title bar, dock, tabs, companions or bars", async ({ page }) => {
  await page.goto("/?tool=tool-1");
  await expect(page.locator("croft-app .window")).toBeVisible();
  await expect(page.locator("croft-stage")).toBeAttached();
  for (const chrome of [
    "croft-title-bar",
    "croft-dock",
    "croft-sprout-tabs",
    "croft-companion-rail",
    "croft-status-bar",
    "croft-switcher-bar",
  ]) {
    await expect(page.locator(chrome)).toHaveCount(0);
  }
});
