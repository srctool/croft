// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import { BadgeStore } from "../badges.ts";
import { createFakeNotices } from "../fake-core/notices.ts";
import type { Notice } from "../notices.ts";

test("FR-9 a notification is toasted and listed; a sprout's info is only listed", async () => {
  const notices = createFakeNotices();
  const toasts: string[] = [];
  await notices.watch((toast: Notice | null) => {
    if (toast) toasts.push(`${toast.message}:${toast.loudness}`);
  });
  await notices.post("error", "boom");
  await notices.fromSprout("graft", "info", "fetched");
  await notices.fromSprout("graft", "warning", "diverged");
  expect(toasts).toEqual(["boom:sticky", "diverged:toast"]);
  expect((await notices.list()).map((n) => n.message)).toEqual(["diverged", "fetched", "boom"]);
});

test("FR-9 badges follow ui.badge: a count or a dot, and nothing clears it", () => {
  const badges = new BadgeStore();
  let changes = 0;
  const stop = badges.subscribe(() => changes++);
  badges.set("graft", { count: 3 });
  expect(badges.get("graft")).toEqual({ count: 3 });
  badges.set("graft", { count: 0 });
  expect(badges.get("graft")).toBeUndefined();
  badges.set("graft", { dot: true });
  badges.set("graft", {});
  expect(badges.get("graft")).toBeUndefined();
  stop();
  badges.set("graft", { dot: true });
  expect(changes).toBe(4);
});
