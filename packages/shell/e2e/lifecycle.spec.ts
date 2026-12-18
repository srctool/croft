// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** Focus, freeze and restore with real sandboxed frames, against the fake core (FR-5, FR-27). */

import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";
import { fab, icon, openPicker, pickSprout } from "./picker.ts";

const frame = (page: Page, sprout: string) =>
  page.frameLocator(`croft-stage .instance[data-sprout="acme.${sprout}"] iframe`);
const note = (page: Page, sprout: string) => frame(page, sprout).getByLabel("Note");
const instance = (page: Page, sprout: string) =>
  page.locator(`croft-stage .instance[data-sprout="acme.${sprout}"]`);

const open = async (page: Page, budget?: number) => {
  await page.goto("/?platform=mac");
  await expect(fab(page)).toBeVisible();
  if (budget !== undefined) {
    await page.evaluate((mb) => {
      (window as unknown as { croftLifecycle: { budget: number } }).croftLifecycle.budget = mb;
    }, budget);
  }
};

/** Focuses a sprout and waits until its view has started. */
const focus = async (page: Page, name: string) => {
  await pickSprout(page, name);
  const view = frame(page, name.toLowerCase());
  await expect(view.locator("#started")).toHaveText("yes");
  await expect(view.locator("#visible")).toHaveText("yes");
};

test("FR-25 a view is a sandboxed frame without same-origin access", async ({ page }) => {
  await open(page);
  await focus(page, "Graft");
  await expect(page.locator("croft-stage iframe")).toHaveAttribute("sandbox", "allow-scripts");
});

test("FR-5 switching between two sprouts keeps each one's state", async ({ page }) => {
  await open(page);
  await focus(page, "Graft");
  await note(page, "graft").fill("from graft");
  await focus(page, "Pollen");
  await note(page, "pollen").fill("from pollen");
  await expect(frame(page, "graft").locator("#visible")).toHaveText("no");
  await expect(instance(page, "graft")).toBeHidden();
  await focus(page, "Graft");
  await expect(note(page, "graft")).toHaveValue("from graft");
  await focus(page, "Pollen");
  await expect(note(page, "pollen")).toHaveValue("from pollen");
  await expect(page.locator("croft-stage iframe")).toHaveCount(2);
});

test("FR-5 a frozen sprout restores its state", async ({ page }) => {
  await open(page, 50);
  await focus(page, "Graft");
  await note(page, "graft").fill("remember me");
  await focus(page, "Pollen");
  await expect(instance(page, "graft")).toHaveCount(0);
  await focus(page, "Graft");
  await expect(note(page, "graft")).toHaveValue("remember me");
  await expect(instance(page, "pollen")).toHaveCount(0);
});

test("FR-27 a sprout without the hooks stays live over budget", async ({ page }) => {
  await open(page, 50);
  await focus(page, "Tend");
  await note(page, "tend").fill("unsaved");
  await focus(page, "Graft");
  await focus(page, "Tend");
  await expect(note(page, "tend")).toHaveValue("unsaved");
});

test("FR-5 each project keeps its sprout and what was in it", async ({ page }) => {
  const chip = (name: string) => page.locator(`croft-project-chips .tab[data-name="${name}"]`);
  await open(page);
  await focus(page, "Graft");
  await note(page, "graft").fill("croft's");
  await chip("graft").click();
  await expect(note(page, "graft")).toHaveValue("");
  await note(page, "graft").fill("graft's");
  await focus(page, "Pollen");
  await chip("croft").click();
  await openPicker(page);
  await expect(icon(page, "Graft")).toHaveAttribute("aria-current", "true");
  await page.keyboard.press("Escape");
  await expect(note(page, "graft")).toHaveValue("croft's");
  await chip("graft").click();
  await openPicker(page);
  await expect(icon(page, "Pollen")).toHaveAttribute("aria-current", "true");
  await page.keyboard.press("Escape");
  await focus(page, "Graft");
  await expect(note(page, "graft")).toHaveValue("graft's");
});

test("FR-5 views survive Settings, and a workbench can hide the file tree", async ({ page }) => {
  await open(page);
  await focus(page, "Graft");
  await note(page, "graft").fill("still here");
  await expect(page.locator("croft-file-tree")).toBeVisible();
  // Keys typed in a view stay in its frame, so the shell's shortcuts are pressed from outside.
  await fab(page).focus();
  await page.keyboard.press("Meta+Comma");
  await expect(page.locator("croft-settings")).toBeVisible();
  await expect(instance(page, "graft")).toBeHidden();
  await pickSprout(page, "Graft");
  await expect(note(page, "graft")).toHaveValue("still here");
  await focus(page, "Pollen");
  await expect(page.locator("croft-file-tree")).toBeHidden();
  await focus(page, "Graft");
  await expect(page.locator("croft-file-tree")).toBeVisible();
});

test("FR-27 the Memory page lists what runs and freezes on request", async ({ page }) => {
  await open(page);
  await focus(page, "Tend");
  await focus(page, "Graft");
  await focus(page, "Pollen");
  await fab(page).focus();
  await page.keyboard.press("Meta+Comma");
  await page.locator("croft-settings").getByRole("button", { name: "Memory" }).click();
  const table = page.getByRole("table", { name: "Sprouts running" });
  const row = (name: string) => table.getByRole("row").filter({ hasText: name });
  await expect(row("Graft")).toContainText("Live");
  await row("Graft").locator('camo-button[text="Freeze"]').click();
  await expect(row("Graft")).toContainText("Frozen");
  await expect(instance(page, "graft")).toHaveCount(0);
  await row("Tend").locator('camo-button[text="Freeze"]').click();
  // Freezing found no hooks, so it stays.
  await expect(row("Tend")).toContainText("Always live");
  await expect(instance(page, "tend")).toHaveCount(1);
});

test("FR-5 the focused workbench passes an accessibility check", async ({ page }) => {
  await open(page);
  await focus(page, "Graft");
  const found = await new AxeBuilder({ page }).include(["croft-app", "croft-stage"]).analyze();
  expect(found.violations).toEqual([]);
});
