// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import { createFakeInstaller } from "../fake-core/install.ts";
import type { Review } from "../install.ts";
import {
  choiceFor,
  defaultParts,
  flowBack,
  locked,
  memoryMb,
  question,
  resolveParts,
} from "./model.ts";

const sample = () => createFakeInstaller().inspect("/d/notes.sprout");

test("FR-21 required parts stay on, needs come along, unsupported ones stay off", async () => {
  const review: Review = {
    ...(await sample()),
    parts: (await sample()).parts.concat({
      id: "extra",
      title: "Extra",
      required: false,
      default: false,
      needs: ["sync"],
      supported: true,
      permissions: [],
      memory_mb: null,
    }),
  };
  expect(resolveParts(review, [])).toEqual(["main"]);
  expect(resolveParts(review, ["extra"])).toEqual(["main", "sync", "extra"]);
  expect(locked(review, ["main", "sync", "extra"], "sync")).toBe(true);
  expect(locked(review, ["main", "sync"], "sync")).toBe(false);
  expect(defaultParts(review)).toEqual(["main", "sync"]);
  expect(memoryMb(review, ["main", "sync"])).toBe(50);
  const off = { ...review, parts: review.parts.map((p) => ({ ...p, supported: false })) };
  expect(resolveParts(off, ["main"])).toEqual([]);
});

test("FR-1 only unsigned, a changed key or an older version need a yes", async () => {
  const review = await sample();
  expect(question(review)).toBeNull();
  expect(choiceFor(review, ["main"], false)).toMatchObject({ new_key: true, unsigned: false });
  expect(question({ ...review, trust: "unsigned" })).toBe("Install anyway (unsigned)");
  expect(question({ ...review, trust: "changed" })).toContain("signing key changed");
  expect(question({ ...review, change: "downgrade", from: "2.0.0" })).toContain("2.0.0");
  expect(choiceFor({ ...review, trust: "unsigned" }, [], false).unsigned).toBe(false);
  // An update that adds access to every file on the computer asks once more, on its own.
  const wide = { ...review, change: "update" as const, from: "1.0.0", adds_computer: true };
  expect(question(wide)).toBe("Allow this update to reach every file on this computer");
  expect(choiceFor(wide, ["main"], false).computer).toBe(false);
  expect(choiceFor(wide, ["main"], true).computer).toBe(true);
  expect(choiceFor(review, ["main"], true).computer).toBe(false);
  expect(choiceFor({ ...review, trust: "changed" }, [], true).key_change).toBe(true);
});

test("#303 Back in the new-field flow goes one step back and leaves from the first screen", () => {
  expect(flowBack("welcome", "first", false)).toBeNull();
  expect(flowBack("field", "first", false)).toBe("welcome");
  expect(flowBack("field", "new", false)).toBe("leave");
  expect(flowBack("custom", "new", false)).toBe("field");
  expect(flowBack("sprouts", "new", false)).toBe("custom");
  expect(flowBack("sprouts", "new", true)).toBe("field");
  expect(flowBack("sprouts", "first", true)).toBe("welcome");
  expect(flowBack("sprouts", "install", false)).toBe("leave");
  expect(flowBack("review", "new", false)).toBe("sprouts");
  expect(flowBack("installing", "new", false)).toBeNull();
  expect(flowBack("project", "new", false)).toBeNull();
});
