// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import { fakeCore } from "./index.ts";

test("NFR-9 the fake core answers the same typed commands as the app", async () => {
  expect((await fakeCore.appInfo()).name).toBe("Croft");
  await expect(fakeCore.shellReady()).resolves.toBeUndefined();
});
