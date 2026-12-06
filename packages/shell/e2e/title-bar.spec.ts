// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The title bar in a real browser, against the fake core (H10, H11, H13). */

import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";

const chip = (page: Page, name: string) => page.locator(`camo-chip[label="${name}"]`);
const item = (page: Page, text: string) => page.locator(`camo-menu-item[text="${text}"]`);
const fieldButton = (page: Page) => page.locator("croft-field-menu camo-button");
// Camouflage sets roles through ElementInternals, which `getByRole` doesn't read.
const iconButton = (page: Page, label: string) =>
  page.locator(`camo-icon-button[label="${label}"]`);
const button = (page: Page, text: string) => page.locator(`camo-button[text="${text}"]`);

const open = async (page: Page, query = "?platform=mac") => {
  await page.goto(`/${query}`);
  await expect(chip(page, "croft")).toBeVisible();
};

test("FR-2 the bar is 36 px with 24 px chips, the active one highlighted", async ({ page }) => {
  await open(page);
  expect((await page.locator("croft-title-bar header").boundingBox())?.height).toBe(36);
  await expect(chip(page, "croft")).toHaveAttribute("selected", "");
  await chip(page, "graft").click();
  await expect(chip(page, "graft")).toHaveAttribute("selected", "");
  await expect(chip(page, "croft")).not.toHaveAttribute("selected", "");
  await expect(chip(page, "camouflage").locator(".dot")).toHaveAttribute("data-status", "error");
});

test("FR-2 chips overflow into the ▾ menu when they don't fit", async ({ page }) => {
  await open(page);
  await expect(chip(page, "camouflage")).toBeVisible();
  await page.setViewportSize({ width: 380, height: 500 });
  await expect(chip(page, "camouflage")).toBeHidden();
  await expect(chip(page, "croft")).toBeVisible();
  await iconButton(page, "Project menu").click();
  await page.locator('croft-project-menu camo-list-item[headline="camouflage"]').click();
  // The project picked from the menu becomes active, so its chip takes a place on the bar.
  await expect(chip(page, "camouflage")).toBeVisible();
});

test("FR-2 mod+P switches projects, ctrl+tab goes to the next", async ({ page }) => {
  await open(page);
  await page.keyboard.press("Meta+KeyP");
  await page.keyboard.type("graf");
  await page.keyboard.press("Enter");
  await expect(chip(page, "graft")).toHaveAttribute("selected", "");
  await page.keyboard.press("Control+Tab");
  await expect(chip(page, "camouflage")).toHaveAttribute("selected", "");
});

test("FR-7 the field menu lists every action and marks fields open elsewhere", async ({ page }) => {
  await open(page);
  await fieldButton(page).click();
  for (const text of [
    "Software",
    "Streaming",
    "New Field…",
    "New Window with Field…",
    "Duplicate",
    "Edit…",
    "Export…",
    "Import a .croft-field…",
    "Delete…",
  ]) {
    await expect(item(page, text)).toBeVisible();
  }
  await expect(item(page, "Streaming")).toHaveAttribute("trailing-text", "Open in another window");
  await item(page, "Streaming").click();
  await expect(fieldButton(page)).toHaveAttribute("text", "Streaming");
});

test("FR-7 create a field, then delete it", async ({ page }) => {
  await open(page);
  await fieldButton(page).click();
  await item(page, "New Field…").click();
  await expect(page.getByRole("textbox", { name: "Name" })).toBeFocused();
  await page.keyboard.type("Music");
  await button(page, "Create").click();
  await expect(fieldButton(page)).toHaveAttribute("text", "Music");
  await fieldButton(page).click();
  await item(page, "Delete…").click();
  await button(page, "Delete").click();
  await expect(fieldButton(page)).not.toHaveAttribute("text", "Music");
});

test("FR-7 the field menu still opens after a dialog", async ({ page }) => {
  await open(page);
  // From the menu itself, and from a shortcut pressed while the menu is open.
  for (const openDialog of [
    () => item(page, "New Field…").click(),
    () => page.keyboard.press("Meta+Alt+KeyN"),
  ]) {
    await fieldButton(page).click();
    await openDialog();
    await button(page, "Cancel").click();
    await fieldButton(page).click();
    await expect(item(page, "New Field…")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(item(page, "New Field…")).toBeHidden();
  }
});

test("FR-2 Windows and Linux get window buttons, macOS doesn't", async ({ page }) => {
  await open(page, "?platform=linux");
  await expect(iconButton(page, "Close window")).toBeVisible();
  await open(page);
  await expect(iconButton(page, "Close window")).toHaveCount(0);
});

test("FR-2 in full screen macOS gets buttons where the traffic lights were", async ({ page }) => {
  await open(page);
  const left = async () => (await fieldButton(page).boundingBox())?.x ?? 0;
  const windowed = await left();
  expect(windowed).toBeGreaterThanOrEqual(80);
  await expect(iconButton(page, "Exit full screen")).toHaveCount(0);
  await open(page, "?platform=mac&fullscreen");
  await expect(iconButton(page, "Close window")).toBeVisible();
  await expect(iconButton(page, "Minimize")).toHaveAttribute("disabled", "");
  expect((await iconButton(page, "Close window").boundingBox())?.x).toBeLessThan(10);
  await iconButton(page, "Exit full screen").click();
  await expect(iconButton(page, "Close window")).toHaveCount(0);
  expect(await left()).toBe(windowed);
});

test("NFR-8 F6 moves between the title bar and the next region", async ({ page }) => {
  await open(page);
  await page.keyboard.press("F6");
  await expect(fieldButton(page)).toBeFocused();
  await page.keyboard.press("F6");
  await expect(page.locator("croft-file-tree")).toBeFocused();
});

/**
 * axe can't see ElementInternals either, so it misjudges three things the browser gets right (the
 * accessibility-tree test below checks them): ARIA states on a Camouflage button, the menu's items,
 * and disabled menu items, which WCAG exempts from contrast.
 */
function unreadByAxe(rule: string, html: string): boolean {
  if (rule === "aria-allowed-attr") return html.startsWith("<camo-button");
  if (rule === "aria-required-children") return html.includes('class="menu');
  return rule === "color-contrast" && /Export…|Import a \.croft-field…|Not yet/.test(html);
}

test("NFR-8 screen readers get the roles, names and states", async ({ page, browserName }) => {
  test.skip(browserName !== "chromium", "the accessibility tree is read over Chrome's protocol");
  await open(page);
  await fieldButton(page).click();
  const cdp = await page.context().newCDPSession(page);
  const { nodes } = await cdp.send("Accessibility.getFullAXTree");
  const tree = nodes
    .filter((n) => !n.ignored)
    .map((n) => {
      const states = (n.properties ?? [])
        .filter((p) => ["hasPopup", "disabled", "pressed"].includes(p.name))
        .map((p) => ` ${p.name}=${p.value.value}`);
      return `${n.role?.value} ${n.name?.value ?? ""}${states.join("")}`;
    });
  for (const line of [
    "navigation Projects",
    "button Software hasPopup=menu",
    "button croft pressed=true",
    "button graft, has changes pressed=false",
    "menuitemcheckbox Software",
    "menuitem New Field…",
    "menuitem Export… disabled=true",
  ]) {
    expect(tree).toContain(line);
  }
});

for (const [name, steps] of [
  ["the bar", async () => {}],
  ["the field menu", async (page: Page) => fieldButton(page).click()],
  ["the project menu", async (page: Page) => page.keyboard.press("Meta+KeyP")],
] as const) {
  test(`NFR-8 axe finds nothing in ${name}`, async ({ page }) => {
    await open(page);
    await steps(page);
    const { violations } = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
      .analyze();
    const found = violations.flatMap((v) =>
      v.nodes.filter((n) => !unreadByAxe(v.id, n.html)).map((n) => `${v.id}: ${n.target}`),
    );
    expect(found).toEqual([]);
  });
}
