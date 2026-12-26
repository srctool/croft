// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * A sprout's tile: its color art, or its one-color icon on the theme's accent, cut to the chosen
 * shape. SVG only ever reaches the page as an image or a mask, so nothing in it can run.
 * Put `tileStyles` in the component and size the tile with `--croft-tile-size`.
 */

import { css, html, nothing } from "lit";
import { styleMap } from "lit/directives/style-map.js";
import type { IconLook } from "../look.ts";
import { shapeMask } from "./shape.ts";

export interface TileItem {
  readonly name: string;
  readonly icon: string | null;
  readonly iconArt: string | null;
}

const dataUrl = (svg: string): string => `data:image/svg+xml,${encodeURIComponent(svg)}`;

/** What a tile is made of. Without a `mark` the initial stands in. */
export function tileFace(item: TileItem, look: IconLook) {
  return {
    art: look.style === "color" && item.iconArt ? dataUrl(item.iconArt) : null,
    mark: item.icon ? dataUrl(item.icon) : null,
    letter: item.name.charAt(0).toUpperCase(),
  };
}

export const tileStyles = css`
  .tile {
    display: grid;
    flex: none;
    width: var(--croft-tile-size, 32px);
    height: var(--croft-tile-size, 32px);
  }
  .tile:not([data-style="mono"]) {
    mask: var(--croft-tile-shape) center / 100% 100% no-repeat;
    -webkit-mask: var(--croft-tile-shape) center / 100% 100% no-repeat;
  }
  .tile > * {
    grid-area: 1 / 1;
    width: 100%;
    height: 100%;
    min-width: 0;
    min-height: 0;
  }
  .tile img {
    z-index: 1;
    object-fit: cover;
  }
  .tile img[hidden] {
    display: none;
  }
  .tile .face {
    display: grid;
    place-items: center;
    background: var(--camo-color-primary);
    color: #fff;
  }
  .tile:has(img:not([hidden])) .face {
    visibility: hidden;
  }
  .tile[data-style="mono"] .face {
    background: none;
    color: inherit;
  }
  .tile .glyph {
    width: 62%;
    height: 62%;
    background: currentColor;
    mask: center / contain no-repeat;
    -webkit-mask: center / contain no-repeat;
  }
  .tile[data-style="mono"] .glyph {
    width: 87.5%;
    height: 87.5%;
  }
  .tile .letter {
    font: 600 calc(var(--croft-tile-size, 32px) * 0.6) / 1 system-ui, sans-serif;
  }
`;

export function sproutTile(item: TileItem, look: IconLook) {
  const face = tileFace(item, look);
  const image = face.mark ? `url("${face.mark}")` : "";
  return html`<span
    class="tile"
    data-style=${look.style}
    data-shape=${look.shape}
    aria-hidden="true"
    style=${styleMap({ "--croft-tile-shape": shapeMask(look.shape) })}
  >
    ${
      face.art
        ? // An image drags itself, which would take the pointer from the picker's reorder.
          html`<img
            alt=""
            draggable="false"
            src=${face.art}
            @load=${(e: Event) => {
              (e.target as HTMLImageElement).hidden = false;
            }}
            @error=${(e: Event) => {
              (e.target as HTMLImageElement).hidden = true;
            }}
          />`
        : nothing
    }
    <span class="face"
      >${
        image
          ? html`<span class="glyph" style=${styleMap({ "mask-image": image, "-webkit-mask-image": image })}></span>`
          : html`<span class="letter">${face.letter}</span>`
      }</span
    >
  </span>`;
}
