// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Double Shift (FR-71): two presses of Shift in a row, the way search-everywhere is opened in some
 * tools. A press counts only if Shift is pressed and let go on its own, so typing a capital letter
 * or using Shift with the mouse never adds up to one.
 */

/** The longest time between the first Shift being let go and the second being pressed. */
export const DOUBLE_SHIFT_MS = 400;

export interface DoubleShift {
  /** A key went down; `true` when this is the second press of a double Shift. */
  down(event: { key: string; repeat: boolean }, now: number): boolean;
  /** A key came up. */
  up(event: { key: string }, now: number): void;
  /** The window lost focus or a mouse button was used: what was counted is forgotten. */
  reset(): void;
}

export function createDoubleShift(): DoubleShift {
  /** When the last lone Shift was let go, or `null`. */
  let lastUp: number | null = null;
  /** Shift is down and nothing else has been pressed since. */
  let clean = false;
  return {
    down(event, now) {
      if (event.key !== "Shift") {
        clean = false;
        lastUp = null;
        return false;
      }
      if (event.repeat) {
        // Holding Shift is not pressing it again.
        clean = false;
        lastUp = null;
        return false;
      }
      if (lastUp !== null && now - lastUp <= DOUBLE_SHIFT_MS) {
        // The second press is spent: letting it go must not start the next double.
        lastUp = null;
        clean = false;
        return true;
      }
      clean = true;
      return false;
    },
    up(event, now) {
      if (event.key === "Shift" && clean) {
        lastUp = now;
      } else if (event.key !== "Shift") {
        lastUp = null;
      }
      clean = false;
    },
    reset() {
      lastUp = null;
      clean = false;
    },
  };
}
