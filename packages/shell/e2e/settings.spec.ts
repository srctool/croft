// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The Settings tab in a real browser, against the fake core (H19–H21). */

import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";

const settings = (page: Page) => page.locator("croft-settings");
const chipRow = (page: Page) => page.locator("croft-project-chips .tab").first();
const nav = (page: Page, name: string) => settings(page).getByRole("button", { name, exact: true });

const open = async (page: Page) => {
  await page.goto("/?platform=mac");
  await expect(chipRow(page)).toBeVisible();
  await page.keyboard.press("Meta+Comma");
  await expect(settings(page).getByRole("heading", { name: "Look" })).toBeVisible();
};
const height = async (page: Page) => (await chipRow(page).boundingBox())?.height ?? 0;
const background = (page: Page) =>
  page.locator("croft-app .window").evaluate((el) => getComputedStyle(el).backgroundColor);

test("FR-11 changing density and theme applies at once", async ({ page }) => {
  await open(page);
  const compact = Math.round(await height(page));
  await settings(page).getByRole("radio", { name: "Comfortable" }).check();
  await expect.poll(() => height(page)).toBeGreaterThan(compact);
  await settings(page).getByRole("radio", { name: "Compact" }).check();
  await expect.poll(async () => Math.round(await height(page))).toBe(compact);
  const dark = await background(page);
  await settings(page).getByRole("radio", { name: "One Light" }).check();
  await expect.poll(() => background(page)).not.toBe(dark);
});

test("FR-11 comfortable chips fit in the title bar", async ({ page }) => {
  await open(page);
  await settings(page).getByRole("radio", { name: "Comfortable" }).check();
  const chip = page.locator('croft-project-chips .tab[data-name="graft"]');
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

test("FR-11 unbuilt pages say so, and Back returns to the workbench", async ({ page }) => {
  await open(page);
  await nav(page, "Updates").click();
  await expect(
    settings(page).getByText("Updates are checked once releases of Croft exist."),
  ).toBeVisible();
  await settings(page).locator("camo-button[data-page-back]").click();
  await expect(settings(page)).toHaveCount(0);
  // A field always shows a sprout once it is open again (FR-62).
  await expect(page.getByText("No sprout focused.")).toHaveCount(0);
});

test("US-6 Permissions shows what a sprout may do, trusts a folder and revokes", async ({
  page,
}) => {
  await open(page);
  await nav(page, "Permissions").click();
  await expect(settings(page).getByRole("list", { name: "Pollen may" })).toContainText(
    "Read files in your project",
  );
  await settings(page).locator('camo-button[text="Trust this folder"]').click();
  await expect(settings(page).getByText("is trusted.")).toBeVisible();
  await settings(page)
    .locator('camo-button[aria-label="Revoke Connect to api.example.com for Pollen"]')
    .click();
  await expect(settings(page).getByText("You always allow")).toHaveCount(0);
});

test("FR-42 a sprout's question is asked over the window and answered", async ({ page }) => {
  await open(page);
  const prompt = page.locator("croft-permission-prompt");
  await page.evaluate(() => {
    const fake = (window as unknown as { croftPermissions: { ask(ask: object): void } })
      .croftPermissions;
    const ask = { sprout: "Pollen", permission: "network", once_only: false };
    fake.ask({ ...ask, id: 1, subject: "a.example" });
    fake.ask({ ...ask, id: 2, subject: "b.example", once_only: true });
  });
  await expect(prompt.getByText("Pollen wants to connect to a.example.")).toBeVisible();
  await prompt.locator('camo-button[text="Always for this project"]').click();
  // The next one, which can't be kept.
  await expect(prompt.getByText("asks every time")).toBeVisible();
  await expect(prompt.locator('camo-button[text="Always for this project"]')).toHaveCount(0);
  await prompt.locator('camo-button[text="Don’t allow"]').click();
  await expect(prompt).toHaveCount(0);
  const answers = await page.evaluate(
    () =>
      (window as unknown as { croftPermissions: { answers: unknown } }).croftPermissions.answers,
  );
  expect(answers).toEqual([
    [1, "always"],
    [2, "no"],
  ]);
});

for (const name of ["Look", "Permissions", "Storage", "Memory"]) {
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

test("#302 Settings names the sprout Back returns to, and Esc leaves it too", async ({ page }) => {
  await open(page);
  await expect(settings(page).locator("camo-button[data-page-back]")).toBeVisible();
  await expect(settings(page).getByRole("heading", { name: /Settings/ })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(settings(page)).toHaveCount(0);
});

test("FR-65 the Settings window shows only the page asked for, with no bars or sprouts", async ({
  page,
}) => {
  await page.goto("/?platform=mac&settings=keymap");
  await expect(settings(page).getByRole("heading", { name: "Keymap" })).toBeVisible();
  await expect(page.locator("croft-title-bar")).toHaveCount(0);
  await expect(page.locator("croft-stage")).toHaveCount(0);
});

test("FR-65 searching Settings narrows the pages and Enter opens the first", async ({ page }) => {
  await open(page);
  const search = settings(page).getByRole("searchbox", { name: "Search settings" });
  await search.fill("keyboard");
  await expect(nav(page, "Look")).toHaveCount(0);
  await search.press("Enter");
  await expect(settings(page).getByRole("heading", { name: "Keymap" })).toBeVisible();
  await search.fill("zzz");
  await expect(settings(page).getByText("No page matches.")).toBeVisible();
});

test("FR-66 choosing the Bar switcher replaces the round button with a bar of the sprouts", async ({
  page,
}) => {
  await page.goto("/?platform=mac&samples");
  await expect(page.locator("croft-sprout-button")).toHaveCount(1);
  await page.keyboard.press("Meta+Comma");
  await nav(page, "General").click();
  await settings(page).getByRole("radio", { name: /^Bar/ }).check();
  await page.keyboard.press("Escape");
  await expect(page.locator("croft-sprout-button")).toHaveCount(0);
  // The bar floats over a sprout, so one is brought to the front first.
  await page.keyboard.press("Meta+1");
  const bar = page.locator("croft-switcher-bar");
  await expect(bar).toHaveCount(1);
  // Hidden until asked for, then shown by the shortcut and back to hidden after a moment.
  await expect(bar).not.toHaveAttribute("data-shown", "");
  await page.keyboard.press("Meta+Shift+D");
  await expect(bar).toHaveAttribute("data-shown", "");
});
