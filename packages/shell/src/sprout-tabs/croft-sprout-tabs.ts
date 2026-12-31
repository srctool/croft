// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The top bar's strip while a sprout that sends its own tabs is in front (FR-61): Croft draws
 * the tabs, the sprout owns what they mean. It tells the app what the user did and nothing more;
 * the strip changes only when the sprout sends the new tabs.
 */

import { css, html, LitElement, nothing } from "lit";
import { customElement, property } from "lit/decorators.js";
import { nextTab, type SproutTabs } from "./model.ts";

@customElement("croft-sprout-tabs")
export class CroftSproutTabs extends LitElement {
  static override styles = css`
    :host {
      display: flex;
      flex: 1;
      min-width: 0;
      height: max(28px, var(--camo-chip-height, 28px));
      align-items: center;
      gap: 6px;
    }
    .row {
      display: flex;
      flex: 0 1 auto;
      min-width: 0;
      height: 100%;
      gap: 2px;
      overflow-x: auto;
      scrollbar-width: none;
      padding: 0 8px;
    }
    .tab {
      display: inline-flex;
      flex: none;
      align-items: center;
      border-radius: 8px 8px 0 0;
      color: var(--camo-color-on-surface-variant);
    }
    .tab:not([data-active]):hover {
      background: color-mix(in srgb, var(--camo-color-on-surface) 8%, transparent);
    }
    .tab[data-active] {
      background: var(--camo-color-surface-container-high);
      color: var(--camo-color-on-surface);
    }
    .name {
      all: unset;
      box-sizing: border-box;
      display: inline-flex;
      align-items: center;
      gap: 6px;
      height: max(28px, var(--camo-chip-height, 28px));
      padding: 0 12px;
      font-size: 12px;
      white-space: nowrap;
      cursor: pointer;
    }
    .name:focus-visible {
      outline: 2px solid var(--camo-color-primary);
      outline-offset: -2px;
    }
    .dirty {
      width: 8px;
      height: 8px;
      border-radius: 50%;
      background: var(--camo-color-on-surface-variant);
    }
  `;

  @property({ attribute: false }) strip: SproutTabs = { tabs: [], activeId: null };

  private emit(name: string, id?: string): void {
    this.dispatchEvent(new CustomEvent(name, { detail: id, bubbles: true, composed: true }));
  }

  private onKey(event: KeyboardEvent): void {
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
    const from = (event.target as HTMLElement).closest<HTMLElement>("[data-id]")?.dataset.id;
    const to = from
      ? nextTab(
          this.strip.tabs.map((t) => t.id),
          from,
          event.key === "ArrowRight" ? 1 : -1,
        )
      : null;
    if (!to) return;
    event.preventDefault();
    this.renderRoot.querySelector<HTMLElement>(`[data-id="${CSS.escape(to)}"] .name`)?.focus();
  }

  override render() {
    return html`<div class="row" role="tablist" aria-label="Tabs" data-tauri-drag-region="false" @keydown=${this.onKey}>
        ${this.strip.tabs.map((tab) => {
          const active = tab.id === this.strip.activeId;
          return html`<span class="tab" data-id=${tab.id} ?data-active=${active}>
            <button
              type="button"
              class="name"
              role="tab"
              aria-selected=${active}
              tabindex=${active ? 0 : -1}
              aria-label=${tab.dirty ? `${tab.title}, unsaved` : tab.title}
              @click=${() => this.emit("croft-tab-activate", tab.id)}
            >
              ${tab.dirty ? html`<span class="dirty"></span>` : nothing}${tab.title}
            </button>
            ${
              tab.closable
                ? html`<camo-icon-button
                    label=${`Close ${tab.title}`}
                    @click=${() => this.emit("croft-tab-close", tab.id)}
                  >
                    <camo-icon name="close"></camo-icon>
                  </camo-icon-button>`
                : nothing
            }
          </span>`;
        })}
      </div>
      <camo-icon-button label="New tab" @click=${() => this.emit("croft-tab-request")}>
        <camo-icon name="add"></camo-icon>
      </camo-icon-button>`;
  }
}
