// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** H6: what dropping here would do, while something is dragged over the window. */

import { css, html, LitElement, nothing } from "lit";
import { customElement, property } from "lit/decorators.js";

@customElement("croft-drop-overlay")
export class CroftDropOverlay extends LitElement {
  static override styles = css`
    div {
      position: fixed;
      inset: 8px;
      z-index: 10;
      display: grid;
      place-content: center;
      border: 2px dashed var(--camo-color-primary);
      border-radius: 12px;
      pointer-events: none;
      text-align: center;
      background: color-mix(in srgb, var(--camo-color-surface) 88%, transparent);
      color: var(--camo-color-on-surface);
    }
    strong {
      font-size: 17px;
    }
  `;

  @property() label = "";

  override render() {
    return this.label ? html`<div role="status"><strong>${this.label}</strong></div>` : nothing;
  }
}
