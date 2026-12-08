// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { html } from "lit";
import { styleMap } from "lit/directives/style-map.js";

/**
 * A sprout's icon, or its initial. The SVG is used as a mask, so it takes the theme's color and
 * nothing in it can run. Style it with the `.glyph` and `.letter` classes.
 */
export function sproutGlyph(name: string, icon: string | null) {
  if (!icon) {
    return html`<span class="letter" aria-hidden="true">${name.charAt(0).toUpperCase()}</span>`;
  }
  const image = `url("data:image/svg+xml,${encodeURIComponent(icon)}")`;
  return html`<span
    class="glyph"
    aria-hidden="true"
    style=${styleMap({ "mask-image": image, "-webkit-mask-image": image })}
  ></span>`;
}
