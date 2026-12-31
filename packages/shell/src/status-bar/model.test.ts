// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import type { SidecarState } from "../sidecars.ts";
import {
  dueJobs,
  emptyStatus,
  SHOW_AFTER_MS,
  type SidecarItem,
  sidecarButton,
  sidecarStateText,
  statusFor,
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

test("FR-63 the bar shows only the items of the sprout in front and its companion's", () => {
  const status = {
    ...emptyStatus,
    items: [
      { id: "f\nacme.graft\nbranch", text: "main" },
      { id: "f\nacme.tend\nrepo", text: "tend" },
      { id: "f\nacme.farm\nlast", text: "farm" },
      { id: "g\nacme.graft\nbranch", text: "other field" },
    ],
    jobs: [{ id: "j", title: "Index" }],
  };
  const shown = (sprouts: string[]) => statusFor(status, "f", sprouts).items.map((i) => i.text);
  expect(shown(["acme.graft"])).toEqual(["main"]);
  expect(shown(["acme.graft", "acme.farm"])).toEqual(["main", "farm"]);
  expect(shown([])).toEqual([]);
  // Jobs always show.
  expect(statusFor(status, "f", ["acme.graft"]).jobs).toEqual(status.jobs);
});

test("FR-63 a helper of another sprout shows only when it stopped for good", () => {
  const status = { ...emptyStatus, sidecars: [item("running"), item("crashed"), item("off")] };
  expect(statusFor(status, "f", ["acme.graft"]).sidecars.map((s) => s.state)).toEqual(["crashed"]);
  expect(statusFor(status, "f", ["acme.farmhand"]).sidecars).toHaveLength(3);
});
