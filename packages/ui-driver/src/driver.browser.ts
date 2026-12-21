// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The driver against the real shell in a real browser. Needs a Chromium (CI installs one) or
 * `PLAYWRIGHT_CHANNEL=chrome`; run with `pnpm --filter @srctool/ui-driver test:browser`.
 */

import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { UiDriver } from "./driver.js";
import { UiError } from "./target.js";

let driver: UiDriver;

before(async () => {
  driver = await UiDriver.launch();
  await driver.open();
});
after(async () => {
  await driver.close();
});

const fab = { selector: "croft-sprout-button .fab" };

test("FR-26 the shell renders and the snapshot is a text tree", async () => {
  await driver.wait(fab);
  assert.match(await driver.snapshot(), /\S/);
});

test("FR-26 a click opens the picker and a role target finds it", async () => {
  await driver.click(fab);
  await driver.wait({ role: "menu", name: "Sprouts" });
});

test("FR-26 a screenshot is a PNG", async () => {
  const png = await driver.screenshot();
  assert.deepEqual([...png.subarray(0, 4)], [0x89, 0x50, 0x4e, 0x47]);
  const part = await driver.screenshot({ role: "menu", name: "Sprouts" });
  assert.ok(part.length > 0 && part.length < png.length);
});

test("FR-26 a missing element is an error that names the target, not a hang", async () => {
  await assert.rejects(
    () => driver.wait({ selector: "#nothing-here" }, "visible", 300),
    (error: unknown) => error instanceof UiError && error.message.includes("#nothing-here"),
  );
});
