// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The installer dialog, Configure parts and Settings › Sprouts (H14–H16), on the fake core. */

import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";
import { fab, icon, openPicker, pickSprout } from "./picker.ts";

const button = (page: Page, text: string) => page.locator(`camo-button[text="${text}"]:visible`);
const views = (page: Page, sprout: string) =>
  page.locator(`croft-stage .instance[data-sprout="acme.${sprout}"] iframe`);
const onSwitch = (page: Page, name: string) =>
  page.getByRole("switch", { name: `${name} on in this field` });
const part = (page: Page, name: string) => page.getByRole("checkbox", { name: new RegExp(name) });
const permissions = (page: Page) => page.getByRole("list", { name: "Permissions" });

const open = async (page: Page) => {
  await page.goto("/?platform=mac");
  await expect(fab(page)).toBeVisible();
};

const sproutsPage = async (page: Page) => {
  await openPicker(page);
  await icon(page, "Graft").click({ button: "right" });
  await page.locator('croft-sprout-button camo-menu-item[text="Show in Sprouts"]:visible').click();
  await expect(page.getByRole("list", { name: "Sprouts in this field" })).toBeVisible();
};

const configure = async (page: Page, sprout: string) => {
  await openPicker(page);
  await icon(page, sprout).click({ button: "right" });
  await page.locator('croft-sprout-button camo-menu-item[text="Configure parts…"]:visible').click();
  await expect(part(page, "Sync")).toBeVisible();
};

/** Installs by dropping a file, which opens the installer. */
const drop = async (page: Page, path: string) => {
  await page.evaluate((p) => {
    const send = (window as unknown as { croftDrag: (d: unknown) => void }).croftDrag;
    send({ type: "drop", paths: [p], y: 200 });
  }, path);
};

test("H15 a dropped sprout opens the installer as a dialog over the workbench", async ({
  page,
}) => {
  await open(page);
  await pickSprout(page, "Graft");
  await expect(views(page, "graft")).toHaveCount(1);
  await drop(page, "/downloads/notes.sprout");
  await expect(page.getByRole("heading", { name: /Notes 1\.0\.0/ })).toBeVisible();
  await expect(page.getByText(/By acme/)).toBeVisible();
  await expect(page.getByText("Uses about 50 MB while open.")).toBeVisible();
  // The workbench stays underneath.
  await expect(views(page, "graft")).toHaveCount(1);
  await button(page, "Install").click();
  await openPicker(page);
  await expect(icon(page, "Notes")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("heading", { name: /Notes 1\.0\.0/ })).toBeHidden();
});

test("FR-21 the permission list follows the chosen parts", async ({ page }) => {
  await open(page);
  await drop(page, "/downloads/notes.sprout");
  await expect(permissions(page)).toContainText("Connect to: example.com");
  await part(page, "Sync").uncheck();
  await expect(permissions(page)).not.toContainText("example.com");
  await expect(page.getByText("Uses about 40 MB while open.")).toBeVisible();
});

test("H15 a broken signature is refused, saying why", async ({ page }) => {
  await open(page);
  await drop(page, "/downloads/broken.sprout");
  await expect(page.getByRole("alert")).toContainText("signature doesn't match");
  await expect(button(page, "Install")).toHaveCount(0);
});

test("NFR-8 installing works from the keyboard", async ({ page, browserName }) => {
  // Safari moves through every control with Option held.
  const next = browserName === "webkit" ? "Alt+Tab" : "Tab";
  await open(page);
  await drop(page, "/downloads/unsigned-notes.sprout");
  const agree = page.getByRole("checkbox", { name: "Install anyway (unsigned)" });
  await expect(agree).toBeVisible();
  const reach = async (target: ReturnType<Page["locator"]>) => {
    for (let i = 0; i < 12; i++) {
      if (await target.evaluate((el) => el.matches(":focus, :focus-within"))) return;
      await page.keyboard.press(next);
    }
    throw new Error("not reachable with Tab");
  };
  await reach(agree);
  await page.keyboard.press("Space");
  await reach(button(page, "Install"));
  await page.keyboard.press("Enter");
  await openPicker(page);
  await expect(icon(page, "Unsigned-notes")).toBeVisible();
});

test("FR-23 turning a part off in Configure parts removes its views without reinstalling", async ({
  page,
}) => {
  await open(page);
  // Open before its parts are ever changed, as after a start.
  await pickSprout(page, "Graft");
  await expect(views(page, "graft")).toHaveCount(1);
  await configure(page, "Graft");
  await expect(permissions(page)).not.toContainText("example.com");
  await part(page, "Sync").check();
  await expect(permissions(page)).toContainText("Connect to: example.com New");
  await button(page, "Apply").click();
  await expect(views(page, "graft")).toHaveCount(2);
  await configure(page, "Graft");
  await part(page, "Sync").uncheck();
  await button(page, "Apply").click();
  await expect(views(page, "graft")).toHaveCount(1);
});

test("FR-23 Cancel in Configure parts changes nothing", async ({ page }) => {
  await open(page);
  await configure(page, "Graft");
  await part(page, "Sync").check();
  await button(page, "Cancel").click();
  await configure(page, "Graft");
  await expect(part(page, "Sync")).not.toBeChecked();
});

test("FR-23 the Sprouts page turns a sprout off, and on again after showing what it may do", async ({
  page,
}) => {
  await open(page);
  await pickSprout(page, "Graft");
  await sproutsPage(page);
  // The floating button rests over the page's right edge: move it up out of the way.
  await fab(page).focus();
  for (let i = 0; i < 20; i++) await page.keyboard.press("Alt+ArrowUp");
  const here = page.getByRole("list", { name: "Sprouts in this field" });
  await expect(here.getByRole("listitem").filter({ hasText: "Graft" })).toContainText(
    "Running, about 50 MB",
  );
  await onSwitch(page, "Graft").click();
  await openPicker(page);
  await expect(icon(page, "Graft")).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect(page.getByRole("list", { name: "Sprouts not on in this field" })).toContainText(
    "Graft",
  );
  await expect(views(page, "graft")).toHaveCount(0);
  await onSwitch(page, "Graft").click();
  await expect(permissions(page)).toContainText("Read files in your project New");
  await button(page, "Turn on").click();
  await expect(fab(page)).toBeVisible();
  await expect(onSwitch(page, "Graft")).toBeChecked();
});

test("FR-23 the Sprouts page uninstalls a sprout after asking, and Cancel changes nothing", async ({
  page,
}) => {
  await open(page);
  await sproutsPage(page);
  const row = page.locator('croft-sprouts-page li[data-id="acme.tend"]');
  await row.locator('camo-button[aria-label="Uninstall Tend"]').click();
  await expect(page.getByText("Uninstall Tend?")).toBeVisible();
  await expect(page.getByText("project files are not touched")).toBeVisible();
  await page.locator('camo-button[text="Cancel"]').click();
  await expect(row).toBeVisible();
  await row.locator('camo-button[aria-label="Uninstall Tend"]').click();
  // Every row has an Uninstall button too, so the confirm button is the dialog's own.
  await page.locator('camo-dialog camo-button[slot="confirm"]').click();
  await expect(row).toHaveCount(0);
});

test("H14 an empty field offers to add a sprout", async ({ page }) => {
  await page.goto("/?platform=mac&empty");
  await page.keyboard.press("Meta+Comma");
  await page.locator("croft-settings").getByRole("button", { name: "Sprouts" }).click();
  await expect(page.getByText("No sprouts in this field.")).toBeVisible();
  await button(page, "Add").click();
  await expect(page.getByRole("heading", { name: /Notes 1\.0\.0/ })).toBeVisible();
});

test("NFR-8 the Sprouts page and the dialog pass an accessibility check", async ({ page }) => {
  await open(page);
  await sproutsPage(page);
  const onPage = await new AxeBuilder({ page })
    .include(["croft-app", "croft-sprouts-page"])
    .analyze();
  expect(onPage.violations).toEqual([]);
  await configure(page, "Graft");
  const dialog = await new AxeBuilder({ page }).include(["croft-app", "croft-configure"]).analyze();
  expect(dialog.violations).toEqual([]);
});
