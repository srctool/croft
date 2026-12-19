// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * NFR-3: switching focus, restoring a frozen sprout and switching project, timed in the shell
 * with the sample sprouts' real sandboxed frames. Runs only when `CROFT_PERF` is set (the
 * nightly `perf` workflow and `pnpm perf`), because it asserts timings.
 *
 * The core is the in-memory fake, so what is timed is the shell, the frames and the bridge in
 * the engine of each OS (Chromium, WebKit); the Rust core's share is small and is not in these
 * numbers (see `plans/L1-18-budgets.md`). Each timing starts at the pointer-down event of the
 * click, so input handling is included, and ends at the first frame after the view is shown.
 */

import { appendFileSync, readFileSync } from "node:fs";
import { extname, join } from "node:path";
import { expect, type Page, test } from "@playwright/test";
import { fab, icon, openPicker, pickSprout } from "./picker.ts";

const root = join(import.meta.dirname, "../../..");
const csp = /pub const CSP: &str = "([\s\S]*?)";/
  .exec(readFileSync(join(root, "crates/croft-core/src/serve.rs"), "utf8"))?.[1]
  ?.replace(/\\\n\s*/g, "");
const types: Record<string, string> = {
  ".html": "text/html",
  ".js": "text/javascript",
  ".css": "text/css",
};

/** The budgets of Requirements NFR-3, in ms; the run fails 10% over (Development › CI). */
const BUDGET = { focus: 100, restore: 500, project: 300 };
const TOLERANCE = 1.1;
const ROUNDS = 9;

test.skip(!process.env.CROFT_PERF, "timings are measured with CROFT_PERF=1 (pnpm perf)");

const chip = (page: Page, name: string) =>
  page.locator(`croft-project-chips .tab[data-name="${name}"]`);

async function open(page: Page, budget?: number) {
  expect(csp, "the policy was found in serve.rs").toContain("default-src 'none'");
  await page.route("**/sprouts/**", async (route) => {
    const path = decodeURIComponent(new URL(route.request().url()).pathname);
    await route.fulfill({
      body: readFileSync(join(root, path)),
      contentType: types[extname(path)] ?? "application/octet-stream",
      headers: { "Access-Control-Allow-Origin": "*", "Content-Security-Policy": csp ?? "" },
    });
  });
  await page.goto("/?platform=mac&samples");
  await expect(fab(page)).toBeVisible();
  if (budget !== undefined) {
    await page.evaluate((mb) => {
      (window as unknown as { croftLifecycle: { budget: number } }).croftLifecycle.budget = mb;
    }, budget);
  }
}

/**
 * Arms a timer that starts at the next pointer-down and resolves, in ms, when `done` holds at a
 * frame boundary. `done` is source text run in the page.
 */
async function arm(page: Page, done: string): Promise<void> {
  await page.evaluate((source) => {
    const finished = new Function(`return (${source})`)() as () => boolean;
    (window as unknown as { croftTiming: Promise<number> }).croftTiming = new Promise((resolve) => {
      const down = (event: Event) => {
        document.removeEventListener("pointerdown", down, true);
        const start = event.timeStamp;
        const tick = () => {
          if (finished()) requestAnimationFrame(() => resolve(performance.now() - start));
          else requestAnimationFrame(tick);
        };
        tick();
      };
      document.addEventListener("pointerdown", down, true);
    });
  }, done);
}

const timing = (page: Page) =>
  page.evaluate(() => (window as unknown as { croftTiming: Promise<number> }).croftTiming);

/** True once the sprout's box is shown and its views have started; searches shadow roots. */
const shown = (sprout: string) => `() => {
  const find = (root) => {
    const hit = root.querySelector('.instance[data-sprout="${sprout}"]');
    if (hit) return hit;
    for (const el of root.querySelectorAll("*")) {
      const found = el.shadowRoot && find(el.shadowRoot);
      if (found) return found;
    }
    return null;
  };
  const box = find(document);
  return !!box && !box.hidden && !box.querySelector(".note");
}`;

function median(values: number[]): number {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.floor(sorted.length / 2)] ?? Number.NaN;
}

const browserName = (name: string) => `shell in ${name === "webkit" ? "WebKit" : "Chromium"}`;

function record(name: string, browser: string, values: number[], budget: number) {
  const round = (v: number) => Math.round(v * 10) / 10;
  const result = {
    name,
    where: browserName(browser),
    unit: "ms",
    budget,
    value: round(median(values)),
    max: round(Math.max(...values)),
    samples: values.map(round),
  };
  console.log(`perf ${JSON.stringify(result)}`);
  if (process.env.CROFT_PERF_OUT)
    appendFileSync(process.env.CROFT_PERF_OUT, `${JSON.stringify(result)}\n`);
  return result;
}

test("NFR-3 switching focus to a live sprout takes under 100 ms", async ({ page, browserName }) => {
  await open(page);
  await pickSprout(page, "Notes");
  await expect(page.locator("croft-stage")).toBeVisible();
  await pickSprout(page, "Clock");
  await page.waitForFunction(`(${shown("srctool.sample-clock")})()`);
  const values: number[] = [];
  for (let i = 0; i < ROUNDS; i++) {
    const target = i % 2 === 0 ? "Notes" : "Clock";
    // The timer starts at the tile's press, not at the button's: opening the panel isn't switching.
    await openPicker(page);
    await arm(page, shown(`srctool.sample-${target.toLowerCase()}`));
    await icon(page, target).click();
    values.push(await timing(page));
  }
  const result = record("NFR-3 focus", browserName, values, BUDGET.focus);
  expect(result.value).toBeLessThan(BUDGET.focus * TOLERANCE);
});

test("NFR-3 restoring a frozen sprout takes under 500 ms", async ({ page, browserName }) => {
  // A budget of 50 MB lets one sprout be live: opening the other freezes the first.
  await open(page, 50);
  const values: number[] = [];
  await pickSprout(page, "Notes");
  await page.waitForFunction(`(${shown("srctool.sample-notes")})()`);
  for (let i = 0; i < ROUNDS; i++) {
    const target = i % 2 === 0 ? "Clock" : "Notes";
    const other = target === "Clock" ? "notes" : "clock";
    // The timer starts at the tile's press, not at the button's: opening the panel isn't switching.
    await openPicker(page);
    await arm(page, shown(`srctool.sample-${target.toLowerCase()}`));
    await icon(page, target).click();
    const ms = await timing(page);
    // The first Clock opens fresh; every later one restores from a frozen state.
    if (i > 0) values.push(ms);
    await expect(
      page.locator(`croft-stage .instance[data-sprout="srctool.sample-${other}"]`),
    ).toHaveCount(0);
  }
  const result = record("NFR-3 restore", browserName, values, BUDGET.restore);
  expect(result.value).toBeLessThan(BUDGET.restore * TOLERANCE);
});

test("NFR-3 switching project takes under 300 ms", async ({ page, browserName }) => {
  await open(page);
  const values: number[] = [];
  for (let i = 0; i < ROUNDS; i++) {
    const target = i % 2 === 0 ? "graft" : "croft";
    const before = await page.evaluate(
      () => performance.getEntriesByName("croft:project-restored").length,
    );
    await arm(
      page,
      `() => performance.getEntriesByName("croft:project-restored").length > ${before}`,
    );
    await chip(page, target).click();
    values.push(await timing(page));
  }
  const result = record("NFR-3 project", browserName, values, BUDGET.project);
  expect(result.value).toBeLessThan(BUDGET.project * TOLERANCE);
});
