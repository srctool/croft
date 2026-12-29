// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The header of every screen that replaces the main view (srctool/croft#302): Back at the top
 * left, naming the place it leads to, then the title and, for Settings, the page's trail. Back
 * is the `croft-page-back` event; the screen decides what it does. A flow adds Cancel (#303).
 */

import { css, html, LitElement, nothing } from "lit";
import { customElement, property } from "lit/decorators.js";
import { backLabel } from "./model.ts";

@customElement("croft-page-header")
export class CroftPageHeader extends LitElement {
  /** The place Back leads to ("Tend"); empty for a plain "Back". */
  @property() place = "";
  /** What the screen is called ("Settings"). */
  @property() heading = "";
  /** The part of it that is open ("Sprouts"): shown as `Settings › Sprouts`. */
  @property() trail = "";
  /** Hides Back (the first-run welcome has nowhere to go back to). */
  @property({ type: Boolean, attribute: "no-back" }) noBack = false;

  static override styles = css`
    :host {
      display: flex;
      align-items: center;
      gap: 12px;
      max-width: 640px;
    }
    h1 {
      margin: 0;
      font: var(--camo-font-title-large, 600 1.375rem/1.2 system-ui);
      flex: 1;
    }
    .sep {
      color: var(--camo-color-on-surface-variant);
    }
    ::slotted(*) {
      margin-inline-start: auto;
    }
  `;

  override render() {
    const label = backLabel(this.place);
    return html`${
      this.noBack
        ? nothing
        : html`<camo-button
            appearance="ghost"
            text=${`← ${label}`}
            aria-label=${label}
            data-page-back
            @click=${() => this.dispatchEvent(new CustomEvent("croft-page-back", { bubbles: true, composed: true }))}
          ></camo-button>`
    }
      <h1>
        ${this.heading}${
          this.trail
            ? html`<span class="sep" aria-hidden="true"> › </span><span>${this.trail}</span>`
            : nothing
        }
      </h1>
      <slot></slot>`;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    "croft-page-header": CroftPageHeader;
  }
}
