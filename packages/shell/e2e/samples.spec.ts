// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The sample sprouts' own views in sandboxed frames (Roadmap › L1 samples), served under the
 * policy `sprout://` uses. Needs `pnpm build` once, for the view SDK the samples carry.
 */

import { readFileSync } from "node:fs";
import { extname, join } from "node:path";
import { expect, type Page, test } from "@playwright/test";

const root = join(import.meta.dirname, "../../..");
// Read from the core, so the test can't drift from what the app sends.
const csp = /pub const CSP: &str = "([\s\S]*?)";/
  .exec(readFileSync(join(root, "crates/croft-core/src/serve.rs"), "utf8"))?.[1]
  ?.replace(/\\\n\s*/g, "");

const types: Record<string, string> = {
  ".html": "text/html",
  ".js": "text/javascript",
  ".css": "text/css",
};

const icon = (page: Page, name: string) =>
  page.getByRole("toolbar", { name: "Sprouts" }).getByRole("button", { name, exact: true });
const view = (page: Page, sprout: string, id = 0) =>
  page.frameLocator(
    `croft-stage .instance[data-sprout="srctool.sample-${sprout}"] iframe >> nth=${id}`,
  );
const instance = (page: Page, sprout: string) =>
  page.locator(`croft-stage .instance[data-sprout="srctool.sample-${sprout}"]`);

const open = async (page: Page, budget?: number) => {
  expect(csp, "the policy was found in serve.rs").toContain("default-src 'none'");
  // A frame with an opaque origin needs the CORS header for its module scripts.
  await page.route("**/sprouts/**", async (route) => {
    const path = decodeURIComponent(new URL(route.request().url()).pathname);
    await route.fulfill({
      body: readFileSync(join(root, path)),
      contentType: types[extname(path)] ?? "application/octet-stream",
      headers: {
        "Access-Control-Allow-Origin": "*",
        "Content-Security-Policy": csp ?? "",
      },
    });
  });
  await page.goto("/?platform=mac&samples");
  await expect(icon(page, "Notes")).toBeVisible();
  if (budget !== undefined) {
    await page.evaluate((mb) => {
      (window as unknown as { croftLifecycle: { budget: number } }).croftLifecycle.budget = mb;
    }, budget);
  }
};

const notes = async (page: Page) => {
  await icon(page, "Notes").click();
  // The list is filled once the view has started and read the project.
  await expect(view(page, "notes").getByRole("button", { name: "welcome.md" })).toBeVisible();
};

const clock = async (page: Page) => {
  await icon(page, "Clock").click();
  await expect(view(page, "clock").getByRole("heading", { name: "Clock" })).toBeVisible();
};

test("Roadmap-L1 two samples have two dock icons", async ({ page }) => {
  await open(page);
  await expect(icon(page, "Notes")).toBeVisible();
  await expect(icon(page, "Clock")).toBeVisible();
});

test("Roadmap-L1 Notes saves in the project, and the preview part shows the note", async ({
  page,
}) => {
  await open(page);
  await notes(page);
  const list = view(page, "notes");
  await list.getByRole("button", { name: "welcome.md" }).click();
  await expect(view(page, "notes", 1).getByText("# Welcome")).toBeVisible();
  await list.getByLabel("Name of the new note").fill("shopping");
  await list.getByRole("button", { name: "New note" }).click();
  await expect(list.getByRole("button", { name: "shopping.md" })).toBeVisible();
  await list.getByLabel("Note text").fill("milk");
  await expect(view(page, "notes", 1).getByText("milk")).toBeVisible();
  await list.getByRole("button", { name: "Save" }).click();
  await expect(list.getByText("Saved", { exact: true })).toBeVisible();
});

test("Roadmap-L1 each sample keeps its state across focus switches", async ({ page }) => {
  await open(page);
  await clock(page);
  await view(page, "clock").getByRole("button", { name: "Lap" }).click();
  await notes(page);
  await view(page, "notes").getByRole("button", { name: "welcome.md" }).click();
  await view(page, "notes").getByLabel("Note text").fill("half a thought");
  await clock(page);
  await expect(view(page, "clock").getByRole("listitem")).toHaveCount(1);
  await notes(page);
  await expect(view(page, "notes").getByLabel("Note text")).toHaveValue("half a thought");
});

test("Roadmap-L1 a frozen sample comes back with what it held", async ({ page }) => {
  await open(page, 50);
  await notes(page);
  await view(page, "notes").getByRole("button", { name: "welcome.md" }).click();
  await view(page, "notes").getByLabel("Note text").fill("unsaved words");
  await clock(page);
  await expect(instance(page, "notes")).toHaveCount(0);
  await view(page, "clock").getByRole("button", { name: "Lap" }).click();
  await notes(page);
  await expect(view(page, "notes").getByLabel("Note text")).toHaveValue("unsaved words");
  await expect(instance(page, "clock")).toHaveCount(0);
  await clock(page);
  await expect(view(page, "clock").getByRole("listitem")).toHaveCount(1);
});

test("Roadmap-L1 the floating dock switches between the samples", async ({ page }) => {
  await open(page);
  await icon(page, "Notes").click({ button: "right" });
  await page.locator('croft-dock camo-menu-item[text="Float dock"]:visible').click();
  await clock(page);
  await notes(page);
});

test("FR-12 a crashed helper shows the recovery panel, and what it publishes reaches the view", async ({
  page,
}) => {
  await open(page);
  await clock(page);
  type Fake = {
    set(status: object): void;
    publish(event: object): void;
    acted: [string, string, string][];
  };
  const field = await page
    .locator("croft-stage")
    .evaluate(
      (stage) =>
        (stage as unknown as { mounted: Map<string, { sprout: string; field: string }> }).mounted
          .values()
          .find((m) => m.sprout === "srctool.sample-clock")?.field,
    );
  const set = (state: string) =>
    page.evaluate(
      (status) => (window as unknown as { croftSidecars: Fake }).croftSidecars.set(status),
      { field, sprout: "srctool.sample-clock", state, attempt: null, retryInMs: null },
    );

  await set("crashed");
  const panel = instance(page, "clock").getByRole("alert");
  await expect(panel).toContainText("clock's helper keeps stopping");
  for (const name of ["Restart", "Show log", "Turn the part off"]) {
    await expect(panel.getByRole("button", { name })).toBeVisible();
  }
  await panel.getByRole("button", { name: "Restart" }).click();
  expect(
    await page.evaluate(() => (window as unknown as { croftSidecars: Fake }).croftSidecars.acted),
  ).toEqual([["restart", field, "srctool.sample-clock"]]);
  await set("running");
  await expect(panel).toBeHidden();

  await page.evaluate(
    (event) => (window as unknown as { croftSidecars: Fake }).croftSidecars.publish(event),
    {
      field,
      sprout: "srctool.sample-clock",
      topic: "srctool.sample-clock.tick",
      payload: { epochMs: 0 },
    },
  );
  await expect(view(page, "clock").locator("#helper")).toHaveText(/\d{1,2}[:.]\d{2}/);
});
