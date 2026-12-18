// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The dock's decisions as plain functions, so they're tested without a browser. */

/** How long a floating dock with auto-hide stays after the pointer and focus leave it. */
export const HIDE_AFTER_MS = 2000;

export function moveItem<T>(list: readonly T[], from: number, to: number): T[] {
  const out = [...list];
  const [item] = out.splice(from, 1);
  if (item === undefined) return [...list];
  out.splice(Math.max(0, Math.min(to, out.length)), 0, item);
  return out;
}

/** The sprout `step` places on from the focused one, around the ends. */
export function neighbour(
  ids: readonly string[],
  current: string | null,
  step: 1 | -1,
): string | null {
  if (ids.length === 0) return null;
  const at = current === null ? -1 : ids.indexOf(current);
  if (at < 0) return (step === 1 ? ids[0] : ids.at(-1)) ?? null;
  return ids[(at + step + ids.length) % ids.length] ?? null;
}

/** Where a dragged item lands: after every item whose middle is before the pointer. */
export function dropIndex(middles: readonly number[], y: number, from: number): number {
  return middles.filter((middle, i) => i !== from && middle < y).length;
}

/** The window edge a floating dock returns from: the nearer one. */
export function edgeFor(x: number): "left" | "right" {
  return x < 0.5 ? "left" : "right";
}

/** A bar's top left corner as fractions of the window, kept fully inside it. */
export function clampPosition(
  x: number,
  y: number,
  bar: { readonly width: number; readonly height: number },
  window: { readonly width: number; readonly height: number },
): { x: number; y: number } {
  const within = (value: number, size: number, room: number): number =>
    Math.max(0, Math.min(value, Math.max(0, 1 - size / room)));
  return { x: within(x, bar.width, window.width), y: within(y, bar.height, window.height) };
}

export type Hold = "pointer" | "focus" | "drag" | "menu";

/**
 * When a floating dock with auto-hide is out of sight: it hides 2 s after the last thing holding
 * it open lets go, and comes back on anything that holds it or on `reveal`.
 */
export class AutoHide {
  hidden = false;
  private enabled = false;
  private readonly holds = new Set<Hold>();
  private timer: ReturnType<typeof setTimeout> | undefined;

  constructor(
    private readonly changed: (hidden: boolean) => void,
    private readonly delay = HIDE_AFTER_MS,
  ) {}

  setEnabled(enabled: boolean): void {
    if (enabled === this.enabled) return;
    this.enabled = enabled;
    if (!enabled) this.show();
    this.wait();
  }

  hold(reason: Hold, on: boolean): void {
    if (on) {
      this.holds.add(reason);
      this.show();
      this.cancel();
    } else if (this.holds.delete(reason)) {
      this.wait();
    }
  }

  reveal(): void {
    this.show();
    this.wait();
  }

  dispose(): void {
    this.cancel();
  }

  private wait(): void {
    this.cancel();
    if (!this.enabled || this.hidden || this.holds.size > 0) return;
    this.timer = setTimeout(() => this.set(true), this.delay);
  }

  private show(): void {
    this.set(false);
  }

  private set(hidden: boolean): void {
    if (hidden === this.hidden) return;
    this.hidden = hidden;
    this.changed(hidden);
  }

  private cancel(): void {
    clearTimeout(this.timer);
    this.timer = undefined;
  }
}
