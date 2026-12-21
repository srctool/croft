// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import { createFakeLogin } from "./fake-core/login.ts";

test("FR-32 Start Croft at login is off until the user turns it on, and reads back what was set", async () => {
  const login = createFakeLogin();
  expect(await login.state()).toEqual({ on: false, supported: true });
  await login.setStartAtLogin(true);
  expect((await login.state()).on).toBe(true);
  await login.setStartAtLogin(false);
  expect((await login.state()).on).toBe(false);
  expect(login.asked).toEqual([true, false]);
});

test("FR-32 a computer without a login item offers no choice and refuses one", async () => {
  const login = createFakeLogin({ supported: false });
  expect(await login.state()).toEqual({ on: false, supported: false });
  await expect(login.setStartAtLogin(true)).rejects.toMatchObject({
    code: "croft-host-login-unsupported",
  });
  expect((await login.state()).on).toBe(false);
});
