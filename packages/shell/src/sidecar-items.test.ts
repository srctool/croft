// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import { createFakeSidecarItems } from "./fake-core/sidecar-items.ts";

test("FR-32 the fake lists one helper row, and Start and Stop change where it stands", async () => {
  const fake = createFakeSidecarItems();
  const [first] = await fake.list("main");
  expect(first).toMatchObject({ sprout: "acme.farmhand", running: false, state: "off" });

  await fake.start("main", "acme.farmhand");
  expect((await fake.list("main"))[0]).toMatchObject({ running: true, state: "running" });
  expect(fake.acted).toEqual([["start", "main", "acme.farmhand"]]);

  await fake.stop("main", "acme.farmhand");
  expect((await fake.list("main"))[0]).toMatchObject({ running: false, state: "off" });
  expect(fake.acted.at(-1)).toEqual(["stop", "main", "acme.farmhand"]);
});

test("FR-32 the text beside a row follows the setting it names", async () => {
  const fake = createFakeSidecarItems();
  expect((await fake.list("main"))[0]?.text).toBeNull();
  fake.setText("Synced 12 files");
  expect((await fake.list("main"))[0]?.text).toBe("Synced 12 files");
});

test("FR-32 pressing a row's command is recorded with its field", async () => {
  const fake = createFakeSidecarItems();
  await fake.run("main", "acme.farmhand.open");
  expect(fake.pressed).toEqual([["main", "acme.farmhand.open"]]);
});
