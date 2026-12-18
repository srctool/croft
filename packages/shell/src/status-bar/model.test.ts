// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import { dueJobs, SHOW_AFTER_MS } from "./model.ts";

test("FR-8 a job shows only after it has run for a moment", () => {
  const jobs = [{ id: "a", title: "Index" }];
  expect(dueJobs(new Map([["a", 0]]), jobs, SHOW_AFTER_MS - 100)).toEqual({ show: [], wait: 100 });
  expect(dueJobs(new Map([["a", 0]]), jobs, SHOW_AFTER_MS).show).toEqual(jobs);
});
