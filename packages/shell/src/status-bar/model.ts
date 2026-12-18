// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** What the status bar shows: sprouts' items on the left, the host's on the right (FR-8). */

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

export interface StatusData {
  readonly items: readonly StatusItem[];
  readonly liveSprouts: number;
  /** `null` until `lifecycle` measures it (L1-12). */
  readonly memoryMb: number | null;
  readonly jobs: readonly Job[];
  /** The name of a part that is restarting (L2). */
  readonly restarting: string | null;
}

export const emptyStatus: StatusData = {
  items: [],
  liveSprouts: 0,
  memoryMb: null,
  jobs: [],
  restarting: null,
};

export function memoryLabel(status: StatusData): string {
  const n = status.liveSprouts;
  const sprouts = `${n} live ${n === 1 ? "sprout" : "sprouts"}`;
  return status.memoryMb === null ? sprouts : `${sprouts} · ${Math.round(status.memoryMb)} MB`;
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
