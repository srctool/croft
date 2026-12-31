// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** What the companion rail draws for a companion (FR-67): a plain one-colour glyph, never an initial. */

import type { Companion } from "../companions.ts";

/** The generic panel glyph, for a companion with neither its own glyph nor a sprout icon. */
export const PANEL_GLYPH =
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zm10 2v12h6V6z"/></svg>';

export interface Glyph {
  readonly source: "own" | "sprout" | "generic";
  readonly svg: string;
}

/** Its own glyph, else the sprout's icon, else the panel glyph. */
export function glyphOf(companion: Pick<Companion, "glyph" | "icon">): Glyph {
  if (companion.glyph) return { source: "own", svg: companion.glyph };
  if (companion.icon) return { source: "sprout", svg: companion.icon };
  return { source: "generic", svg: PANEL_GLYPH };
}

/** The SVG as a CSS `url()` for a mask: it only ever reaches the page as an image. */
export const glyphUrl = (svg: string): string =>
  `url("data:image/svg+xml,${encodeURIComponent(svg)}")`;
