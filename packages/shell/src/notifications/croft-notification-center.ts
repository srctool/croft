// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The title bar's bell with its count, and the list behind it (H24). */

import { css, html, LitElement, nothing } from "lit";
import { customElement, property, query, state } from "lit/decorators.js";
import type { Notice, Notices } from "../notices.ts";

const LEVEL_LABEL = { info: "Info", success: "Done", warning: "Warning", error: "Error" } as const;

@customElement("croft-notification-center")
export class CroftNotificationCenter extends LitElement {
  static override styles = css`
    :host {
      display: inline-flex;
      position: relative;
    }
    .count {
      position: absolute;
      top: 0;
      right: 0;
      min-width: 14px;
      height: 14px;
      padding: 0 3px;
      box-sizing: border-box;
      border-radius: 7px;
      font: 600 10px/14px system-ui, sans-serif;
      text-align: center;
      pointer-events: none;
      background: var(--camo-color-error);
      color: var(--camo-color-on-error);
    }
    [popover] {
      position: fixed;
      inset: 40px 8px auto auto;
      margin: 0;
      width: min(360px, 90vw);
      max-height: calc(100vh - 70px);
      overflow: auto;
      padding: 10px;
      border: 1px solid var(--camo-color-outline);
      border-radius: 12px;
      background: var(--camo-color-surface-container-high);
      color: var(--camo-color-on-surface);
    }
    .top {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 8px;
    }
    h2 {
      margin: 0 8px;
      font-size: 13px;
    }
    ul {
      margin: 0;
      padding: 0;
      list-style: none;
    }
    li {
      display: flex;
      align-items: flex-start;
      gap: 12px;
      padding: 12px 8px;
      border-top: 1px solid var(--camo-color-outline-variant);
    }
    li > div {
      flex: 1;
      min-width: 0;
      overflow-wrap: anywhere;
    }
    small {
      display: block;
      color: var(--camo-color-on-surface-variant);
    }
    p {
      margin: 8px;
    }
  `;

  @property({ attribute: false }) notices!: Notices;
  @state() private items: readonly Notice[] = [];
  @query("[popover]") private panel!: HTMLElement;

  override connectedCallback(): void {
    super.connectedCallback();
    void this.refresh();
  }

  async refresh(): Promise<void> {
    this.items = await this.notices.list();
    // What arrives while the list is open has been seen.
    if (this.panel?.matches(":popover-open")) await this.notices.markRead();
  }

  async show(): Promise<void> {
    if (!this.panel.matches(":popover-open")) this.panel.showPopover();
    await this.notices.markRead();
    await this.refresh();
  }

  private async toggle(): Promise<void> {
    if (this.panel.matches(":popover-open")) this.panel.hidePopover();
    else await this.show();
  }

  override render() {
    const unread = this.items.filter((n) => !n.read).length;
    return html`<camo-icon-button
        label=${unread ? `Notifications, ${unread} unread` : "Notifications"}
        @click=${this.toggle}
      >
        <camo-icon name="notifications"></camo-icon>
      </camo-icon-button>
      ${unread ? html`<span class="count" aria-hidden="true">${unread > 99 ? "99+" : unread}</span>` : nothing}
      <div popover="auto" role="dialog" aria-label="Notifications">
        <div class="top">
          <h2>Notifications</h2>
          ${
            this.items.length
              ? html`<camo-button
                  appearance="ghost"
                  text="Clear all"
                  @click=${() => void this.notices.clear()}
                ></camo-button>`
              : nothing
          }
        </div>
        ${
          this.items.length
            ? html`<ul>
                ${this.items.map(
                  (n) => html`<li data-level=${n.level}>
                    <div>
                      <small>${LEVEL_LABEL[n.level]} · ${n.sprout ?? "Croft"}</small>
                      ${n.title ? html`<strong>${n.title}</strong> ` : nothing}${n.message}
                    </div>
                    <camo-icon-button
                      label="Dismiss notification"
                      @click=${() => void this.notices.dismiss(n.id)}
                    >
                      <camo-icon name="close"></camo-icon>
                    </camo-icon-button>
                  </li>`,
                )}
              </ul>`
            : html`<p>Nothing needs your attention.</p>`
        }
      </div>`;
  }
}
