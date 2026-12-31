// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** When the floating sprout bar shows (FR-66): it hides when idle and comes back on request. */

export interface BarWants {
  /** The pointer is on the bar, or on the thin strip at the bottom edge. */
  readonly pointer: boolean;
  /** A key is on the bar. */
  readonly focus: boolean;
  /** `mod+shift+D` brought it up and nothing has been done since. */
  readonly summoned: boolean;
  /** A sprout is full screen: nothing of Croft's shows over it. */
  readonly fullScreen: boolean;
}

export function barShown(w: BarWants): boolean {
  if (w.fullScreen) return false;
  return w.pointer || w.focus || w.summoned;
}

/** How long a bar summoned by key, or left by the pointer, stays before it hides (ms). */
export const IDLE_MS = 1800;

/** The sprout `step` away from `from` among the bar's buttons, wrapping at the ends. */
export function barNeighbour(
  ids: readonly string[],
  from: string | null,
  step: 1 | -1,
): string | null {
  if (ids.length === 0) return null;
  const at = from === null ? -1 : ids.indexOf(from);
  if (at < 0) return ids[step === 1 ? 0 : ids.length - 1] ?? null;
  return ids[(at + step + ids.length) % ids.length] ?? null;
}
