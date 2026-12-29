// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The title bar in a real browser, against the fake core (H10, H11, H13). */

import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";

const chip = (page: Page, name: string) =>
  page.locator(`croft-project-chips .tab[data-name="${name}"]`);
const item = (page: Page, text: string) => page.locator(`camo-menu-item[text="${text}"]`);
const fieldButton = (page: Page) => page.locator("croft-field-menu camo-icon-button");
// Camouflage sets roles through ElementInternals, which `getByRole` doesn't read.
const iconButton = (page: Page, label: string) =>
  page.locator(`camo-icon-button[label="${label}"]`);
const button = (page: Page, text: string) => page.locator(`camo-button[text="${text}"]`);

const open = async (page: Page, query = "?platform=mac") => {
  await page.goto(`/${query}`);
  await expect(chip(page, "croft")).toBeVisible();
};

test("FR-2 the bar is 36 px with 28 px tabs, the active one joined to the content", async ({
  page,
}) => {
  await open(page);
  expect((await page.locator("croft-title-bar header").boundingBox())?.height).toBe(36);
  await expect(chip(page, "croft")).toHaveAttribute("aria-pressed", "true");
  expect((await chip(page, "croft").boundingBox())?.height).toBe(28);
  const color = (selector: string, pseudo?: string) =>
    page
      .locator(selector)
      .first()
      .evaluate((el, p) => getComputedStyle(el, p).backgroundColor, pseudo);
  expect(await color("croft-project-chips .chip[data-active]")).toBe(
    await color("croft-title-bar header", "::after"),
  );
  await chip(page, "graft").click();
  await expect(chip(page, "graft")).toHaveAttribute("aria-pressed", "true");
  await expect(chip(page, "croft")).toHaveAttribute("aria-pressed", "false");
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
  await expect(chip(page, "graft")).toHaveAttribute("aria-pressed", "true");
  await page.keyboard.press("Control+Tab");
  await expect(chip(page, "camouflage")).toHaveAttribute("aria-pressed", "true");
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
  await expect(fieldButton(page)).toHaveAttribute("label", "Field: Streaming");
});

test("FR-7 create a field, then delete it", async ({ page }) => {
  await open(page);
  await fieldButton(page).click();
  await item(page, "New Field…").click();
  await page.locator('camo-list-item[headline="Create your own field"]').click();
  await expect(page.getByRole("textbox", { name: "Name" })).toBeFocused();
  await page.keyboard.type("Music");
  await button(page, "Next").click();
  await button(page, "Skip, add sprouts later").click();
  await expect(fieldButton(page)).toHaveAttribute("label", "Field: Music");
  await fieldButton(page).click();
  await item(page, "Delete…").click();
  await button(page, "Delete").click();
  await expect(fieldButton(page)).not.toHaveAttribute("label", "Field: Music");
});

test("FR-7 the field menu still opens after a dialog", async ({ page }) => {
  await open(page);
  // From the menu itself, and from a shortcut pressed while the menu is open.
  for (const openDialog of [
    () => item(page, "Edit…").click(),
    () => page.keyboard.press("Meta+Shift+KeyN"),
  ]) {
    await fieldButton(page).click();
    await openDialog();
    await button(page, "Cancel").click();
    await fieldButton(page).click();
    await expect(item(page, "Edit…")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(item(page, "Edit…")).toBeHidden();
  }
});

test("FR-2 Windows and Linux get window buttons, macOS doesn't", async ({ page }) => {
  await open(page, "?platform=linux");
  await expect(iconButton(page, "Close window")).toBeVisible();
  await open(page);
  await expect(iconButton(page, "Close window")).toHaveCount(0);
});

test("FR-2 in full screen macOS keeps its own buttons, and the bar takes their space", async ({
  page,
}) => {
  const left = async () =>
    (await page.locator("croft-project-chips .chip").first().boundingBox())?.x ?? 0;
  await open(page);
  expect(await left()).toBeGreaterThanOrEqual(80);
  await open(page, "?platform=mac&fullscreen");
  await expect.poll(left).toBeLessThan(10);
  await expect(iconButton(page, "Close window")).toHaveCount(0);
});

test("NFR-8 F6 moves between the title bar and the next region", async ({ page }) => {
  await open(page);
  await page.keyboard.press("F6");
  await expect(fieldButton(page)).toBeFocused();
  await page.keyboard.press("F6");
  await expect(page.locator('[data-region="main"]')).toBeFocused();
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
    "button Field: Software hasPopup=menu",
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

test("FR-2 the field switcher is an icon, and its menu carries the names", async ({ page }) => {
  await open(page);
  await expect(fieldButton(page)).toHaveAttribute("label", "Field: Software");
  await expect(page.locator("croft-field-menu [slot=anchor]")).toHaveText("");
  const box = await fieldButton(page).boundingBox();
  expect(box?.width).toBe(box?.height);
  // Software is blue: a filled circle in One Dark's blue.
  const avatar = page.locator("croft-field-menu .avatar");
  await expect(avatar).toHaveCSS("background-color", "rgb(97, 175, 239)");
  await expect(avatar).toHaveCSS("border-radius", "50%");
  // The icon is cut out of the circle in the surface color, not the button's grey.
  await expect(avatar.locator("camo-icon")).toHaveAttribute("tint", "var(--camo-color-surface)");
  await fieldButton(page).click();
  await expect(item(page, "Streaming")).toBeVisible();
});

test("FR-2 the field switcher sits at the right, beside notifications", async ({ page }) => {
  await open(page);
  const bell = await page.locator("croft-notification-center").boundingBox();
  const field = await fieldButton(page).boundingBox();
  expect(field?.x).toBeGreaterThanOrEqual((bell?.x ?? 0) + (bell?.width ?? 0));
  await fieldButton(page).click();
  const menu = await item(page, "Edit…").boundingBox();
  expect((menu?.x ?? 0) + (menu?.width ?? 0)).toBeLessThanOrEqual(page.viewportSize()?.width ?? 0);
});

test("FR-7 a general field shows no project tabs, and Edit… says what each kind means", async ({
  page,
}) => {
  await open(page);
  await fieldButton(page).click();
  await item(page, "Edit…").click();
  const general = page.locator('input[aria-label="General field"]');
  await expect(page.locator('input[aria-label="Project field"]')).toBeChecked();
  await expect(
    page.getByText("Each sprout opens the folders it needs", { exact: false }),
  ).toBeVisible();
  await general.check();
  await button(page, "Save").click();
  // No tabs for open folders, and the welcome says where folders open instead.
  await expect(chip(page, "croft")).toHaveCount(0);
  // Back to a project field: the tabs return.
  await fieldButton(page).click();
  await item(page, "Edit…").click();
  await expect(general).toBeChecked();
  await page.locator('input[aria-label="Project field"]').check();
  await button(page, "Save").click();
  await expect(chip(page, "croft")).toBeVisible();
});

test("FR-7 the kind choice in Edit field is readable: each choice has room and none overlaps", async ({
  page,
}) => {
  await open(page);
  await fieldButton(page).click();
  await item(page, "Edit…").click();
  const boxes = await page.locator("[data-field-mode] label").evaluateAll((labels) =>
    labels.map((l) => {
      const r = l.getBoundingClientRect();
      return { w: r.width, top: r.top, bottom: r.bottom };
    }),
  );
  expect(boxes).toHaveLength(2);
  for (const box of boxes) expect(box.w).toBeGreaterThan(150);
  // One under the other, not on top of each other.
  expect(boxes[1]?.top ?? 0).toBeGreaterThanOrEqual((boxes[0]?.bottom ?? 0) - 1);
  const hint = await page.getByText("Projects already open stay").boundingBox();
  expect((hint?.y ?? 0) + 1).toBeGreaterThanOrEqual(boxes[1]?.bottom ?? 0);
  await page.screenshot({ path: "test-results/edit-field-mode.png" });
});

test("FR-7 a general field offers each sprout that can open there as a button", async ({
  page,
}) => {
  await open(page);
  await fieldButton(page).click();
  await item(page, "Edit…").click();
  await page.locator('input[aria-label="General field"]').check();
  await button(page, "Save").click();
  await expect(chip(page, "croft")).toHaveCount(0);
  await expect(page.getByText("Open a folder in a sprout.")).toBeVisible();
  const sprout = page.locator('.welcome camo-button[text="Graft"]');
  await expect(sprout).toBeVisible();
  await sprout.click();
  await expect(page.getByText("Open a folder in a sprout.")).toHaveCount(0);
});
