// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import type { SidecarState } from "../sidecars.ts";
import {
  dueJobs,
  SHOW_AFTER_MS,
  type SidecarItem,
  sidecarButton,
  sidecarStateText,
} from "./model.ts";

test("FR-8 a job shows only after it has run for a moment", () => {
  const jobs = [{ id: "a", title: "Index" }];
  expect(dueJobs(new Map([["a", 0]]), jobs, SHOW_AFTER_MS - 100)).toEqual({ show: [], wait: 100 });
  expect(dueJobs(new Map([["a", 0]]), jobs, SHOW_AFTER_MS).show).toEqual(jobs);
});

const item = (state: SidecarState, text: string | null = null): SidecarItem => ({
  sprout: "acme.farmhand",
  sprout_name: "Farmhand",
  part: "main",
  id: "helper",
  label: "Farmhand",
  command: null,
  text,
  running: state === "running",
  state,
});

test("FR-32 a sidecar item offers Stop while its helper runs or is coming back, and Start otherwise", () => {
  const rows: [SidecarState, "Start" | "Stop"][] = [
    ["running", "Stop"],
    ["restarting", "Stop"],
    ["sleeping", "Start"],
    ["crashed", "Start"],
    ["off", "Start"],
  ];
  for (const [state, label] of rows) expect(sidecarButton(item(state)), state).toBe(label);
});

test("FR-32 a sidecar item says in words where its helper stands", () => {
  const rows: [SidecarState, string][] = [
    ["running", "Running"],
    ["restarting", "Restarting"],
    ["sleeping", "Stopped"],
    ["crashed", "Stopped, it kept failing"],
    ["off", "Stopped"],
  ];
  for (const [state, words] of rows) expect(sidecarStateText(item(state)), state).toBe(words);
});
