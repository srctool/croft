// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** First start, the welcome tab and installing by drop, against the fake core (H1–H7). */

import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";

const button = (page: Page, text: string) => page.locator(`camo-button[text="${text}"]`);
const heading = (page: Page, name: string) => page.getByRole("heading", { name });
const option = (page: Page, headline: string) =>
  page.locator(`camo-list-item[headline="${headline}"]`);
const chips = (page: Page) => page.locator("croft-project-chips .tab");
const fieldButton = (page: Page) => page.locator("croft-field-menu camo-icon-button");

const first = async (page: Page) => {
  await page.goto("/?platform=mac&first");
  await expect(heading(page, "Welcome to Croft")).toBeVisible();
};
type Drag = { type: string; paths?: string[]; y?: number };
const drag = (page: Page, event: Drag) =>
  page.evaluate((e) => (window as unknown as { croftDrag(e: unknown): void }).croftDrag(e), event);
const pick = (page: Page, paths: string[]) =>
  page.evaluate((p) => {
    (window as unknown as { croftInstaller: { nextPick: string[] } }).croftInstaller.nextPick = p;
  }, paths);

test("FR-1 first start shows only onboarding", async ({ page }) => {
  await first(page);
  await expect(fieldButton(page)).toHaveCount(0);
  await expect(chips(page)).toHaveCount(0);
  await expect(page.getByText("Sprouts are plugins")).toBeVisible();
});

test("FR-1 Create your own field with three dropped sprouts installs all three", async ({
  page,
}) => {
  await first(page);
  await button(page, "Get started").click();
  await option(page, "Create your own field").click();
  await expect(page.getByRole("textbox", { name: "Name" })).toBeFocused();
  await page.keyboard.type("Software");
  await button(page, "Next").click();
  await expect(heading(page, "Add sprouts")).toBeVisible();
  const files = ["/d/notes.sprout", "/d/clock.sprout", "/d/board.sprout"];
  await drag(page, { type: "drop", paths: files, y: 300 });
  await expect(page.getByRole("listitem").filter({ hasText: "about 50 MB" })).toHaveCount(3);
  await button(page, "Review").click();
  const permissions = page.getByRole("list", { name: "Permissions" }).getByRole("listitem");
  await expect(permissions).toHaveText(["Read files in your project", "Connect to: example.com"]);
  // FR-21: turning a part off removes its permissions from the list.
  await page.getByRole("checkbox", { name: "Sync" }).uncheck();
  await expect(permissions).toHaveText(["Read files in your project"]);
  await expect(page.getByRole("checkbox", { name: /Main/ })).toBeDisabled();
  await button(page, "Next").click();
  await button(page, "Next").click();
  await button(page, "Install").click();
  await expect(heading(page, "Open a project")).toBeVisible();
  await expect(page.getByText("Installed: Notes, Clock, Board.")).toBeVisible();
  await button(page, "Skip").click();
  await expect(fieldButton(page)).toHaveAttribute("label", "Field: Software");
  // Every sprout needs a project and none is open: Croft asks for a folder (FR-62).
  await expect(page.getByText(/Open a folder to use (Notes|Clock|Board)\./)).toBeVisible();
});

test("FR-64 the first-setup window ends once the sprouts are in, with no project step", async ({
  page,
}) => {
  await page.goto("/?platform=mac&first&setup");
  await expect(heading(page, "Welcome to Croft")).toBeVisible();
  await button(page, "Get started").click();
  await option(page, "Create your own field").click();
  await page.keyboard.type("Software");
  await button(page, "Next").click();
  await drag(page, { type: "drop", paths: ["/d/notes.sprout"], y: 300 });
  await expect(page.getByRole("listitem").filter({ hasText: "about 50 MB" })).toHaveCount(1);
  await button(page, "Review").click();
  await button(page, "Install").click();
  // The project is opened in the main window, not here.
  await expect(heading(page, "Open a project")).toHaveCount(0);
  await expect(fieldButton(page)).toHaveAttribute("label", "Field: Software");
});

test("FR-21 Dev folder… picks a sprout folder and lists it as a dev sprout (L2-21)", async ({
  page,
}) => {
  await first(page);
  await button(page, "Get started").click();
  await option(page, "Create your own field").click();
  await page.keyboard.type("Software");
  await button(page, "Next").click();
  await expect(heading(page, "Add sprouts")).toBeVisible();
  await page.evaluate(() => {
    (window as unknown as { croftInstaller: { nextFolder: string[] } }).croftInstaller.nextFolder =
      ["/work/notes-dev"];
  });
  await button(page, "Dev folder…").click();
  const added = page.getByRole("list", { name: "Added sprouts" }).getByRole("listitem");
  await expect(added).toHaveCount(1);
  await expect(added).toContainText("Notes");
  await expect(added).toContainText("Dev");
});

test("FR-1 Blank ends at once with an empty field that offers a first sprout", async ({ page }) => {
  await first(page);
  await button(page, "Get started").click();
  await option(page, "Blank").click();
  await expect(fieldButton(page)).toHaveAttribute("label", "Field: My field");
  await expect(button(page, "Add your first sprout")).toBeVisible();
  await expect(chips(page)).toHaveCount(0);
});

test("FR-1 every step but install goes back, and going back leaves no field", async ({ page }) => {
  await first(page);
  await button(page, "Get started").click();
  await page.locator("camo-button[data-page-back]").click();
  await button(page, "Get started").click();
  await option(page, "Create your own field").click();
  await page.keyboard.type("Draft");
  await button(page, "Next").click();
  await page.locator("camo-button[data-page-back]").click();
  await expect(heading(page, "Create your own field")).toBeVisible();
  await expect(page.getByRole("textbox", { name: "Name" })).toHaveValue("Draft");
  await page.locator("camo-button[data-page-back]").click();
  await expect(heading(page, "Set up a field")).toBeVisible();
  await expect(fieldButton(page)).toHaveCount(0);
});

test("FR-1 a dropped .croft-field goes to its sprouts and waits for their files", async ({
  page,
}) => {
  await first(page);
  await drag(page, { type: "drop", paths: ["/d/streaming.croft-field"], y: 300 });
  await expect(page.getByText("“Streaming kit” lists these sprouts.")).toBeVisible();
  await expect(page.getByText("Waiting for its file")).toBeVisible();
  await drag(page, { type: "drop", paths: ["/d/notes.sprout"], y: 300 });
  await expect(page.getByText("Waiting for its file")).toHaveCount(0);
  await button(page, "Review").click();
  // The kit's chosen parts, not the sprout's defaults.
  await expect(page.getByRole("checkbox", { name: "Sync" })).not.toBeChecked();
  await button(page, "Install").click();
  await button(page, "Skip").click();
  await expect(fieldButton(page)).toHaveAttribute("label", "Field: Streaming kit");
});

test("FR-1 a file that isn't a sprout says so", async ({ page }) => {
  await first(page);
  await drag(page, { type: "drop", paths: ["/d/notes.txt"], y: 300 });
  await expect(page.getByRole("alert")).toHaveText("This isn’t a Croft sprout or field.");
});

test("FR-1 an unsigned sprout needs a yes; a broken one is refused", async ({ page }) => {
  await page.goto("/?platform=mac&empty");
  await expect(button(page, "Add your first sprout")).toBeVisible();
  await drag(page, { type: "drop", paths: ["/d/broken.sprout"], y: 300 });
  await expect(page.getByRole("alert")).toHaveText("The signature doesn't match the file.");
  await drag(page, { type: "drop", paths: ["/d/unsigned.sprout"], y: 300 });
  await expect(button(page, "Install")).toHaveAttribute("disabled", "");
  await page.getByRole("checkbox", { name: "Install anyway (unsigned)" }).check();
  await button(page, "Install").click();
  await expect(page.getByText("Sprouts in this field")).toHaveCount(0);
  await expect(chips(page).first()).toBeVisible();
});

test("FR-1 the switcher appears once the field has a sprout", async ({ page }) => {
  await page.goto("/?platform=mac&empty");
  await expect(button(page, "Add your first sprout")).toBeVisible();
  await expect(chips(page)).toHaveCount(0);
  await pick(page, ["/d/notes.sprout"]);
  await button(page, "Add your first sprout").click();
  await button(page, "Install").click();
  await expect(chips(page).first()).toBeVisible();
});

test("H6 dragging names what a drop would do", async ({ page }) => {
  await page.goto("/?platform=mac");
  await expect(chips(page).first()).toBeVisible();
  const overlay = page.locator("croft-drop-overlay").getByRole("status");
  await drag(page, { type: "enter", paths: ["/d/notes.sprout"] });
  await expect(overlay).toHaveText("Install sprout");
  await drag(page, { type: "leave" });
  await expect(overlay).toHaveCount(0);
  await drag(page, { type: "enter", paths: ["/d/kit.croft-field"] });
  await expect(overlay).toHaveText("Set up a field from this file");
});

test("NFR-8 first start by keyboard, and axe finds nothing", async ({ page }) => {
  await first(page);
  const check = async () => {
    const { violations } = await new AxeBuilder({ page })
      .include("croft-app")
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
      .analyze();
    // As in the title bar's test: axe can't read the roles Camouflage sets through ElementInternals.
    const found = violations.flatMap((v) =>
      v.nodes
        .filter((n) => !(v.id === "aria-allowed-attr" && n.html.startsWith("<camo-")))
        .filter((n) => !(v.id === "color-contrast" && n.html.includes("disabled")))
        .map((n) => `${v.id}: ${n.target}`),
    );
    expect(found).toEqual([]);
  };
  await check();
  await button(page, "Get started").focus();
  await page.keyboard.press("Enter");
  await option(page, "Create your own field").focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("textbox", { name: "Name" })).toBeFocused();
  await page.keyboard.type("Keys");
  await page.keyboard.press("Enter");
  await expect(heading(page, "Add sprouts")).toBeVisible();
  await check();
});

test("#303 the flow's Back names the screen before and Esc steps back too", async ({ page }) => {
  await first(page);
  await button(page, "Get started").click();
  await expect(page.locator("camo-button[data-page-back]")).toHaveAttribute(
    "aria-label",
    "Back to Welcome",
  );
  await page.keyboard.press("Escape");
  await expect(heading(page, "Welcome to Croft")).toBeVisible();
  await expect(button(page, "Get started")).toBeVisible();
});
