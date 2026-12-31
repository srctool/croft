// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** What the status bar shows: sprouts' items on the left, jobs and what is restarting on the right (FR-8). */

import type { SidecarState } from "../sidecars.ts";

export interface StatusItem {
  readonly id: string;
  readonly text: string;
  readonly tooltip?: string;
}

export interface Job {
  readonly id: string;
  readonly title: string;
  /** 0 to 1; left out when the length is unknown. */
  readonly fraction?: number;
  /** Its sprout said the user may cancel it. */
  readonly cancellable?: boolean;
}

/**
 * A sprout's helper process in the status bar (`contributes.statusItems`, `kind = "sidecar"`,
 * srctool/croft#217): its state, the text of the setting it names, and Start and Stop.
 */
export interface SidecarItem {
  readonly sprout: string;
  readonly sprout_name: string;
  readonly part: string;
  readonly id: string;
  readonly label: string;
  /** A declared command that pressing the label runs. */
  readonly command: string | null;
  /** The text of the setting the item names, when it has a value. */
  readonly text: string | null;
  readonly running: boolean;
  readonly state: SidecarState;
}

/** The one button a row offers: Stop while the helper runs or is coming back, Start otherwise. */
export function sidecarButton(item: SidecarItem): "Start" | "Stop" {
  return item.state === "running" || item.state === "restarting" ? "Stop" : "Start";
}

/** Where the helper stands, in words. */
export function sidecarStateText(item: SidecarItem): string {
  switch (item.state) {
    case "running":
      return "Running";
    case "restarting":
      return "Restarting";
    case "crashed":
      return "Stopped, it kept failing";
    default:
      return "Stopped";
  }
}

export interface StatusData {
  readonly items: readonly StatusItem[];
  /** The helpers sprouts show with Start and Stop. */
  readonly sidecars: readonly SidecarItem[];
  readonly jobs: readonly Job[];
  /** The name of a part that is restarting. */
  readonly restarting: string | null;
}

export const emptyStatus: StatusData = { items: [], sidecars: [], jobs: [], restarting: null };

/**
 * What the bar shows for the sprout in front (and the companion beside it): only their items,
 * their helpers, and the jobs; a helper of another sprout shows only when it stopped for good,
 * so a failure is never hidden. Item ids are `field\nsprout\nid`.
 */
export function statusFor(
  status: StatusData,
  field: string | undefined,
  sprouts: readonly (string | null | undefined)[],
): StatusData {
  const mine = (sprout: string): boolean => sprouts.includes(sprout);
  return {
    ...status,
    items: status.items.filter((item) => {
      const [itemField, sprout] = item.id.split("\n");
      return itemField === field && sprout !== undefined && mine(sprout);
    }),
    sidecars: status.sidecars.filter((s) => mine(s.sprout) || s.state === "crashed"),
  };
}

/** Work shorter than this shows nothing, so quick jobs don't flicker. */
export const SHOW_AFTER_MS = 300;

/** Which jobs have run long enough to show, and when the next one will. */
export function dueJobs(
  started: ReadonlyMap<string, number>,
  jobs: readonly Job[],
  now: number,
): { show: Job[]; wait: number | null } {
  const show: Job[] = [];
  let wait: number | null = null;
  for (const job of jobs) {
    const left = (started.get(job.id) ?? now) + SHOW_AFTER_MS - now;
    if (left <= 0) show.push(job);
    else wait = Math.min(wait ?? left, left);
  }
  return { show, wait };
}
