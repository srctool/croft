// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The app menu on Windows and Linux (H27, ADR-51): a ≡ button at the left of the title bar that
 * opens the menus as a list, each opening to the side, and `Alt` shows them as a row. On macOS
 * the host draws the same model as the menu bar, so this element isn't used there.
 */

import { css, html, LitElement, nothing, type TemplateResult } from "lit";
import { customElement, property, state } from "lit/decorators.js";
import type { Menu, MenuItem } from "../menu.ts";
import { showKey } from "../settings/keymap-model.ts";

@customElement("croft-app-menu")
export class CroftAppMenu extends LitElement {
  static override styles = css`
    :host {
      position: relative;
      display: inline-flex;
      align-self: center;
      align-items: center;
      -webkit-app-region: no-drag;
    }
    button {
      font: inherit;
      color: inherit;
      border: 0;
      background: transparent;
      cursor: pointer;
      padding: 4px 10px;
      border-radius: 6px;
    }
    button:hover,
    button[aria-expanded="true"] {
      background: var(--camo-color-surface-container-highest);
    }
    .row {
      display: flex;
    }
    .panel {
      position: absolute;
      top: 100%;
      left: 0;
      z-index: 20;
      min-width: 220px;
      padding: 4px;
      border-radius: 8px;
      background: var(--camo-color-surface-container-high);
      box-shadow: 0 4px 16px rgb(0 0 0 / 0.3);
    }
    .panel.side {
      top: 0;
      left: 100%;
    }
    .item {
      position: relative;
    }
    .item > button {
      display: flex;
      width: 100%;
      gap: 24px;
      justify-content: space-between;
      text-align: left;
    }
    .item > button[disabled] {
      opacity: 0.5;
      cursor: default;
    }
    .key {
      color: var(--camo-color-on-surface-variant);
    }
    hr {
      border: 0;
      border-top: 1px solid var(--camo-color-outline-variant);
      margin: 4px 0;
    }
  `;

  @property({ attribute: false }) menus: readonly Menu[] = [];
  @state() private open = false;
  /** The menu opened in the Alt row, or in the ≡ list. */
  @state() private shown: string | null = null;
  @state() private row = false;
  /** The submenu path opened inside it. */
  @state() private sub: string | null = null;

  private readonly onKeyUp = (event: KeyboardEvent): void => {
    // A lone Alt press shows the menus as a row; Alt plus a letter opens the menu with it.
    if (event.key === "Alt" && !event.ctrlKey && !event.metaKey && !event.shiftKey) {
      this.row = !this.row;
      this.open = false;
      this.shown = null;
    }
  };
  private readonly onKeyDown = (event: KeyboardEvent): void => {
    if (event.key === "Escape" && (this.open || this.row)) this.close();
    if (!event.altKey || event.key.length !== 1) return;
    const menu = this.menus.find((m) => m.title.toLowerCase().startsWith(event.key.toLowerCase()));
    if (!menu) return;
    event.preventDefault();
    this.row = true;
    this.open = false;
    this.shown = menu.id;
  };

  override connectedCallback(): void {
    super.connectedCallback();
    window.addEventListener("keyup", this.onKeyUp);
    window.addEventListener("keydown", this.onKeyDown);
  }

  override disconnectedCallback(): void {
    window.removeEventListener("keyup", this.onKeyUp);
    window.removeEventListener("keydown", this.onKeyDown);
    super.disconnectedCallback();
  }

  private close(): void {
    this.open = false;
    this.row = false;
    this.shown = null;
    this.sub = null;
  }

  private choose(item: MenuItem): void {
    if (!item.id || !item.enabled) return;
    this.dispatchEvent(
      new CustomEvent("croft-menu-run", { detail: item.id, bubbles: true, composed: true }),
    );
    this.close();
  }

  private mac = false;

  private items(items: readonly MenuItem[], path: string): TemplateResult {
    return html`<div class="panel ${path ? "side" : ""}" role="menu">
      ${items.map((item, i) => {
        if (item.kind === "separator") return html`<hr />`;
        const here = `${path}/${i}`;
        if (item.kind === "submenu") {
          return html`<div class="item">
            <button
              type="button"
              role="menuitem"
              aria-haspopup="menu"
              aria-expanded=${this.sub === here ? "true" : "false"}
              @click=${() => {
                this.sub = this.sub === here ? null : here;
              }}
            >
              <span>${item.title}</span><span>▸</span>
            </button>
            ${this.sub === here ? this.items(item.items, here) : nothing}
          </div>`;
        }
        return html`<div class="item">
          <button
            type="button"
            role=${item.checked === null ? "menuitem" : "menuitemcheckbox"}
            aria-checked=${item.checked === null ? nothing : String(item.checked)}
            ?disabled=${!item.enabled}
            @click=${() => this.choose(item)}
          >
            <span>${item.checked ? "✓ " : ""}${item.title}</span>
            <span class="key">${item.key ? showKey(item.key, this.mac) : ""}</span>
          </button>
        </div>`;
      })}
    </div>`;
  }

  private menuButtons() {
    return this.menus.map((menu) => {
      const shown = this.shown === menu.id;
      return html`<div class="item">
        <button
          type="button"
          role="menuitem"
          aria-haspopup="menu"
          aria-expanded=${shown ? "true" : "false"}
          @click=${() => {
            this.shown = shown ? null : menu.id;
            this.sub = null;
          }}
        >
          <span>${menu.title}</span>${this.row ? nothing : html`<span>▸</span>`}
        </button>
        ${shown && menu.items.length ? this.items(menu.items, this.row ? "" : "m") : nothing}
      </div>`;
    });
  }

  override render() {
    if (!this.menus.length) return nothing;
    if (this.row) return html`<div class="row" role="menubar">${this.menuButtons()}</div>`;
    return html`<button
        type="button"
        aria-label="Menu"
        aria-haspopup="menu"
        aria-expanded=${this.open ? "true" : "false"}
        @click=${() => {
          this.open = !this.open;
          this.shown = null;
        }}
      >
        ≡
      </button>
      ${this.open ? html`<div class="panel" role="menu">${this.menuButtons()}</div>` : nothing}`;
  }
}
