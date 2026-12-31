// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The sprout switcher as a bar (FR-66): a row of the dock's sprout icons that floats over the
 * bottom of the sprout like the Mac's Dock and hides when idle. The sprout keeps its full height;
 * a thin strip of Croft's own at the bottom edge brings the bar back, because a sprout's frame may
 * keep the pointer events from Croft. The bar is drawn in Camouflage's Cupertino skin in Liquid
 * Glass inside its own nested provider; the rest of Croft stays Material.
 */

import "@srctool/camouflage-skin-cupertino/register";
import { createCupertinoSkin } from "@srctool/camouflage-skin-cupertino";
import { css, html, LitElement, nothing } from "lit";
import { customElement, property, state } from "lit/decorators.js";
import type { BadgeStore } from "../badges.ts";
import type { DockItem } from "../dock.ts";
import { sproutTile, tileStyles } from "../icons/tile.ts";
import { defaultLook, type IconLook } from "../look.ts";
import { barShown, IDLE_MS } from "./model.ts";

const glass = createCupertinoSkin({ surface: "liquid-glass" });

@customElement("croft-switcher-bar")
export class CroftSwitcherBar extends LitElement {
  static override styles = [
    tileStyles,
    css`
      :host {
        position: absolute;
        inset: auto 0 0 0;
        z-index: 15;
        display: block;
        height: 0;
        pointer-events: none;
      }
      /* Croft's own strip above the sprout's frame: it takes the pointer while the bar is away. */
      .edge {
        position: absolute;
        inset: auto 0 0 0;
        height: 8px;
        pointer-events: auto;
      }
      :host([data-shown]) .edge {
        pointer-events: none;
      }
      .rise {
        position: absolute;
        inset: auto 0 12px 0;
        display: flex;
        justify-content: center;
        pointer-events: none;
        transition:
          transform 160ms ease,
          opacity 160ms ease;
        transform: translateY(calc(100% + 24px));
        opacity: 0;
      }
      :host([data-shown]) .rise {
        transform: none;
        opacity: 1;
      }
      @media (prefers-reduced-motion: reduce) {
        .rise {
          transform: none;
          transition: opacity 120ms linear;
        }
      }
      camo-toolbar {
        pointer-events: auto;
      }
      :host(:not([data-shown])) camo-toolbar {
        pointer-events: none;
      }
      camo-icon-button {
        position: relative;
      }
      .mark {
        position: absolute;
        left: 50%;
        bottom: 1px;
        width: 14px;
        height: 3px;
        border-radius: 2px;
        transform: translateX(-50%);
        background: var(--camo-color-primary);
      }
    `,
  ];

  @property({ attribute: false }) items: readonly DockItem[] = [];
  @property({ attribute: false }) focused: string | null = null;
  @property({ attribute: false }) badges!: BadgeStore;
  @property({ attribute: false }) look: IconLook = defaultLook;
  /** A sprout is full screen: the bar stays away. */
  @property({ type: Boolean }) fullScreen = false;

  @state() private pointer = false;
  @state() private hasFocus = false;
  @state() private summoned = false;
  private timer: number | undefined;

  /** `mod+shift+D`: brings the bar up and puts the keyboard on the active sprout. */
  summon(): void {
    this.summoned = true;
    this.rest();
    void this.updateComplete.then(() => {
      const current = this.renderRoot.querySelector<HTMLElement>("camo-icon-button[aria-current]");
      (current ?? this.renderRoot.querySelector<HTMLElement>("camo-icon-button"))?.focus();
    });
  }

  /** The bar stays a moment after the pointer or a shortcut, then hides. */
  private rest(): void {
    window.clearTimeout(this.timer);
    this.timer = window.setTimeout(() => {
      this.summoned = false;
    }, IDLE_MS);
  }

  private get shown(): boolean {
    return barShown({
      pointer: this.pointer,
      focus: this.hasFocus,
      summoned: this.summoned,
      fullScreen: this.fullScreen,
    });
  }

  override updated(): void {
    this.toggleAttribute("data-shown", this.shown);
  }

  override disconnectedCallback(): void {
    window.clearTimeout(this.timer);
    super.disconnectedCallback();
  }

  private enter = (): void => {
    this.pointer = true;
    window.clearTimeout(this.timer);
  };

  private leave = (): void => {
    this.pointer = false;
    this.summoned = true;
    this.rest();
  };

  override render() {
    if (this.items.length < 2) return nothing;
    return html`<div class="edge" @pointerenter=${this.enter} @pointerleave=${this.leave}></div>
      <div class="rise">
        <camo-provider .skin=${glass}>
          <camo-toolbar
            label="Sprouts"
            placement="floating"
            @pointerenter=${this.enter}
            @pointerleave=${this.leave}
            @focusin=${() => {
              this.hasFocus = true;
            }}
            @focusout=${() => {
              this.hasFocus = false;
            }}
          >
            ${this.items.map((item) => {
              const active = item.id === this.focused;
              return html`<camo-icon-button
                label=${item.name}
                aria-current=${active ? "true" : "false"}
                @click=${() =>
                  this.dispatchEvent(
                    new CustomEvent("croft-dock-action", {
                      detail: { kind: "focus", id: item.id },
                      bubbles: true,
                      composed: true,
                    }),
                  )}
              >
                ${sproutTile(item, this.look)}${active ? html`<span class="mark"></span>` : nothing}
              </camo-icon-button>`;
            })}
          </camo-toolbar>
        </camo-provider>
      </div>`;
  }
}
