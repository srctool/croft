// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import { MODE_CHOICES, showsProjects } from "./field-mode.ts";

test("FR-7 a general field shows no project UI; project and unknown modes do", () => {
  expect(showsProjects("project")).toBe(true);
  expect(showsProjects("general")).toBe(false);
  // A field without the key, or a mode a newer Croft added, is a project field.
  expect(showsProjects(undefined)).toBe(true);
  expect(showsProjects("remote")).toBe(true);
  expect(MODE_CHOICES.map((c) => c.id)).toEqual(["project", "general"]);
});
