// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The tile shapes, as SVG masks in a 0 0 100 100 box. `scripts/app-icons.py` uses the same ones. */

import type { IconShape } from "../look.ts";

const SHAPES: Record<IconShape, string> = {
  squircle: '<path d="M50 0C10 0 0 10 0 50S10 100 50 100 100 90 100 50 90 0 50 0Z"/>',
  circle: '<circle cx="50" cy="50" r="50"/>',
  rounded: '<rect width="100" height="100" rx="22.6"/>',
};

export function shapeMask(shape: IconShape): string {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">${SHAPES[shape]}</svg>`;
  return `url("data:image/svg+xml,${encodeURIComponent(svg)}")`;
}
