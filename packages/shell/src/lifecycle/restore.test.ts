// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import { createFakeLifecycle } from "../fake-core/lifecycle.ts";
import { restoredSprout } from "./restore.ts";

const dock = [{ id: "acme.graft" }, { id: "acme.tend" }];

test("FR-6 the remembered sprout comes back only while the field still has it", () => {
  expect(restoredSprout("acme.tend", dock)).toBe("acme.tend");
  expect(restoredSprout("acme.gone", dock)).toBeNull();
  expect(restoredSprout(null, dock)).toBeNull();
});

test("FR-6 a field with no project open remembers its sprout apart from its projects", async () => {
  const lifecycle = createFakeLifecycle();
  expect(await lifecycle.remembered("software", null)).toBeNull();
  await lifecycle.focus("software", null, "acme.tend");
  await lifecycle.focus("software", "aaaa", "acme.graft");
  expect(await lifecycle.remembered("software", null)).toBe("acme.tend");
  expect(await lifecycle.remembered("software", "aaaa")).toBe("acme.graft");
  expect(await lifecycle.remembered("streaming", null)).toBeNull();
});
