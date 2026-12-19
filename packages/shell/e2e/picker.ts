// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The sprout button and its picker, shared by the specs that reach a sprout through them. */

import { expect, type Page } from "@playwright/test";

export const fab = (page: Page) => page.locator("croft-sprout-button .fab");
export const picker = (page: Page) => page.getByRole("menu", { name: "Sprouts" });
/** One entry of the picker; only there while the picker is open. */
export const icon = (page: Page, name: string) =>
  picker(page).getByRole("menuitem", { name, exact: true });

export async function openPicker(page: Page): Promise<void> {
  if (!(await picker(page).isVisible())) await fab(page).click();
  await expect(picker(page)).toBeVisible();
}

/** Opens the picker and chooses the sprout, which closes it. */
export async function pickSprout(page: Page, name: string): Promise<void> {
  await openPicker(page);
  await icon(page, name).click();
  await expect(picker(page)).toBeHidden();
}
