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

/**
 * Whether the floating sprout button is drawn: only when there is something to switch between.
 * With one sprout on there is nothing to pick; Add Sprout stays in Settings › Sprouts, the app
 * menu and the palette (srctool/croft#301).
 */
export function showsSproutButton(dockItems: number): boolean {
  return dockItems >= 2;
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

/** The tile nearest the pointer: where a dragged tile lands in the picker's grid. */
export function nearestIndex(
  centers: readonly { readonly x: number; readonly y: number }[],
  x: number,
  y: number,
): number {
  let best = 0;
  let distance = Number.POSITIVE_INFINITY;
  centers.forEach((c, i) => {
    const d = Math.hypot(c.x - x, c.y - y);
    if (d < distance) {
      best = i;
      distance = d;
    }
  });
  return best;
}

/** An arrow key in a grid of `count` tiles: 1 moves along a row, `columns` moves down. Wraps. */
export function gridStep(at: number, step: number, count: number, columns: number): number {
  if (Math.abs(step) === 1) return (at + step + count) % count;
  const next = at + step;
  if (next >= 0 && next < count) return next;
  // Past the last row: the same column at the top, and the other way round.
  const column = at % columns;
  if (step > 0) return column;
  const last = Math.floor((count - 1) / columns) * columns + column;
  return last < count ? last : last - columns;
}

/** Pixels a press moves before it is a drag and not a tap. */
export const DRAG_THRESHOLD = 5;

export function isDrag(dx: number, dy: number): boolean {
  return Math.hypot(dx, dy) >= DRAG_THRESHOLD;
}

interface Size {
  readonly width: number;
  readonly height: number;
}

/** A button's top left corner as fractions of the window, kept fully inside it. */
export function clampPosition(
  x: number,
  y: number,
  bar: Size,
  window: Size,
): { x: number; y: number } {
  const within = (value: number, size: number, room: number): number =>
    Math.max(0, Math.min(value, Math.max(0, 1 - size / room)));
  return { x: within(x, bar.width, window.width), y: within(y, bar.height, window.height) };
}

/**
 * Where a dropped button comes to rest: against the nearest edge, `margin` px in, at the same place
 * along it. Dropped near two edges, it lands in the corner.
 */
export function snap(
  x: number,
  y: number,
  bar: Size,
  window: Size,
  margin: number,
): { x: number; y: number } {
  const at = clampPosition(x, y, bar, window);
  const left = at.x * window.width;
  const top = at.y * window.height;
  const gaps = [
    ["left", left],
    ["right", window.width - bar.width - left],
    ["top", top],
    ["bottom", window.height - bar.height - top],
  ] as const;
  const near = (side: string): boolean =>
    (gaps.find(([s]) => s === side)?.[1] ?? Infinity) < bar.width;
  const nearest = gaps.reduce((best, gap) => (gap[1] < best[1] ? gap : best));
  const fraction = (px: number, room: number): number => px / room;
  const farX = 1 - (bar.width + margin) / window.width;
  const farY = 1 - (bar.height + margin) / window.height;
  let out = { ...at };
  // A corner: two edges are close, so both are used.
  const sides = new Set<string>([nearest[0]]);
  for (const [side] of gaps) if (near(side) && sidesAreAdjacent(nearest[0], side)) sides.add(side);
  if (sides.has("left")) out.x = fraction(margin, window.width);
  if (sides.has("right")) out.x = farX;
  if (sides.has("top")) out.y = fraction(margin, window.height);
  if (sides.has("bottom")) out.y = farY;
  out = clampPosition(out.x, out.y, bar, window);
  return out;
}

function sidesAreAdjacent(a: string, b: string): boolean {
  const horizontal = (side: string): boolean => side === "left" || side === "right";
  return horizontal(a) !== horizontal(b);
}

/** Which way the picker opens from a button at these window fractions: toward the room. */
export function pickerSide(x: number, y: number): { below: boolean; right: boolean } {
  return { below: y < 0.5, right: x >= 0.5 };
}

/** How far ahead of the release a throw is read, in ms: a flick carries the button on to a farther edge. */
export const THROW_MS = 140;

/** Where a button released at `x`, `y` (fractions) moving `vx`, `vy` px/ms is heading. */
export function project(
  x: number,
  y: number,
  vx: number,
  vy: number,
  bar: Size,
  window: Size,
): { x: number; y: number } {
  return clampPosition(
    x + (vx * THROW_MS) / window.width,
    y + (vy * THROW_MS) / window.height,
    bar,
    window,
  );
}
