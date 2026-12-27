// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import { createFakePermissions } from "../fake-core/permissions.ts";
import { question } from "../permissions.ts";

const ask = { id: 1, sprout: "Pollen", once_only: false };

test("FR-42 a prompt names the sprout and what it wants", () => {
  expect(question({ ...ask, permission: "network", subject: "a.example" })).toBe(
    "Pollen wants to connect to a.example.",
  );
  expect(question({ ...ask, permission: "process", subject: "cargo" })).toBe(
    "Pollen wants to run cargo.",
  );
  expect(question({ ...ask, permission: "fs.copy", subject: "/work/b/docs/a.md" })).toBe(
    "Pollen wants to copy a file to /work/b/docs/a.md.",
  );
  expect(question({ ...ask, permission: "system.open", subject: "clip.mp4" })).toBe(
    "Pollen wants to open clip.mp4 in its default app.",
  );
});

test("US-6 the fake host trusts a folder and takes a grant back", async () => {
  const permissions = createFakePermissions();
  expect((await permissions.page("software", "p")).trusted).toBe(false);
  await permissions.trust("p", true);
  expect((await permissions.page("software", "p")).trusted).toBe(true);
  const [grant] = (await permissions.page("software", "p")).sprouts[0]?.grants ?? [];
  if (!grant) throw new Error("no grant");
  await permissions.revoke(grant);
  expect((await permissions.page("software", "p")).sprouts[0]?.grants).toEqual([]);
});
