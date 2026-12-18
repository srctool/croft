// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The dividers between a sprout's panels: dragged, or moved with the arrow keys (NFR-8). */

export type StageArea = "side" | "bottom";

/** Each area's size before it's dragged, and its limits (px). The core refuses what's outside. */
export const STAGE_LIMITS = {
  side: { size: 240, min: 160, max: 640, label: "Resize side view" },
  bottom: { size: 200, min: 120, max: 480, label: "Resize bottom view" },
} as const;

const STEP = 16;

export function clampStageSize(area: StageArea, size: number): number {
  const { min, max } = STAGE_LIMITS[area];
  return Math.round(Math.min(max, Math.max(min, size)));
}

export interface DividerHost {
  size(area: StageArea): number;
  /** While dragging: draw it, don't keep it yet. */
  resize(area: StageArea, size: number): void;
  /** The drag or key press is over: keep it. */
  keep(area: StageArea): void;
}

/**
 * The area it sizes is before it (side) or after it (bottom). The pointer is captured, so the
 * sprout's frames don't take it mid drag.
 */
export function createDivider(area: StageArea, host: DividerHost): HTMLDivElement {
  const limits = STAGE_LIMITS[area];
  const side = area === "side";
  const bar = document.createElement("div");
  bar.className = `divider ${area}-divider`;
  bar.tabIndex = 0;
  bar.setAttribute("role", "separator");
  bar.setAttribute("aria-orientation", side ? "vertical" : "horizontal");
  bar.setAttribute("aria-label", limits.label);
  bar.setAttribute("aria-valuemin", String(limits.min));
  bar.setAttribute("aria-valuemax", String(limits.max));
  bar.setAttribute("aria-valuenow", String(host.size(area)));
  // The far edge of the area being sized, taken when the drag starts.
  let edge = 0;
  bar.addEventListener("pointerdown", (event) => {
    if (event.button !== 0) return;
    const sized = side ? bar.previousElementSibling : bar.nextElementSibling;
    const box = sized?.getBoundingClientRect();
    if (!box) return;
    edge = side ? box.left : box.bottom;
    event.preventDefault();
    bar.setPointerCapture(event.pointerId);
    bar.dataset.dragging = "";
  });
  bar.addEventListener("pointermove", (event) => {
    if (!bar.hasPointerCapture(event.pointerId)) return;
    // Half the divider sits between the pointer and the area's edge.
    const half = (side ? bar.offsetWidth : bar.offsetHeight) / 2;
    host.resize(area, (side ? event.clientX - edge : edge - event.clientY) - half);
  });
  bar.addEventListener("lostpointercapture", () => {
    delete bar.dataset.dragging;
    host.keep(area);
  });
  bar.addEventListener("keydown", (event) => {
    const [less, more] = side ? ["ArrowLeft", "ArrowRight"] : ["ArrowDown", "ArrowUp"];
    if (event.key !== less && event.key !== more) return;
    event.preventDefault();
    host.resize(area, host.size(area) + (event.key === more ? STEP : -STEP));
    host.keep(area);
  });
  return bar;
}
