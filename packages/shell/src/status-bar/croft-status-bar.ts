// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The 22 px status bar (FR-8). */

import { css, html, LitElement, nothing, type PropertyValues } from "lit";
import { customElement, property, state } from "lit/decorators.js";
import { keepMenuOpen } from "../dock/keep-menu-open.ts";
import type { DockPrefs } from "../dock.ts";
import { dueJobs, emptyStatus, type Job, memoryLabel, type StatusData } from "./model.ts";

/** The two things the dock options button changes. */
export type DockView = Pick<DockPrefs, "expanded" | "floating">;

@customElement("croft-status-bar")
export class CroftStatusBar extends LitElement {
  static override styles = css`
    :host {
      display: block;
    }
    footer {
      display: flex;
      align-items: center;
      gap: 16px;
      height: 22px;
      padding: 0 12px;
      box-sizing: border-box;
      font-size: 11px;
      white-space: nowrap;
      overflow: hidden;
      background: var(--camo-color-surface-container-low);
      color: var(--camo-color-on-surface-variant);
      border-top: 1px solid var(--camo-color-outline-variant);
    }
    /* At the far left, against the window's edge. */
    .dock-button {
      display: inline-flex;
      flex: none;
      margin-left: -12px;
    }
    .dock-button button {
      display: grid;
      place-items: center;
      width: 32px;
      height: 21px;
      padding: 0;
    }
    .dock-button button:hover {
      background: color-mix(in srgb, var(--camo-color-on-surface) 8%, transparent);
    }
    .dock-button button:focus-visible {
      outline-offset: -2px;
    }
    .dock-button camo-icon {
      --camo-icon-size: 16px;
    }
    .host {
      display: flex;
      align-items: center;
      gap: 16px;
      margin-left: auto;
    }
    .job {
      display: inline-flex;
      align-items: center;
      gap: 6px;
    }
    camo-progress-bar {
      width: 80px;
    }
    button {
      border: 0;
      padding: 0 4px;
      font: inherit;
      color: inherit;
      background: transparent;
      cursor: pointer;
    }
    button:focus-visible {
      outline: 2px solid var(--camo-color-primary);
    }
  `;

  @property({ attribute: false }) status: StatusData = emptyStatus;
  /** How the sprout dock is shown; `null` while there is no dock. */
  @property({ attribute: false }) dock: DockView | null = null;
  @state() private shown: readonly Job[] = [];
  private readonly started = new Map<string, number>();
  private timer: ReturnType<typeof setTimeout> | undefined;

  override willUpdate(changed: PropertyValues): void {
    if (!changed.has("status")) return;
    const now = performance.now();
    const ids = new Set(this.status.jobs.map((j) => j.id));
    for (const id of this.started.keys()) if (!ids.has(id)) this.started.delete(id);
    for (const id of ids) if (!this.started.has(id)) this.started.set(id, now);
    this.refresh();
  }

  override disconnectedCallback(): void {
    clearTimeout(this.timer);
    super.disconnectedCallback();
  }

  private refresh(): void {
    clearTimeout(this.timer);
    const { show, wait } = dueJobs(this.started, this.status.jobs, performance.now());
    this.shown = show;
    if (wait !== null) this.timer = setTimeout(() => this.refresh(), wait);
  }

  private openMemory(): void {
    this.dispatchEvent(
      new CustomEvent("croft-open-settings", {
        detail: "memory",
        bubbles: true,
        composed: true,
      }),
    );
  }

  /** A click expands or collapses the dock; a right click offers that and docked or floating. */
  private dockButton() {
    const dock = this.dock;
    if (dock === null) return nothing;
    const set = (change: Partial<DockView>) =>
      this.dispatchEvent(new CustomEvent("croft-dock-view", { detail: change }));
    const option = (text: string, checked: boolean, change: Partial<DockView>) =>
      html`<camo-menu-item
        slot="items"
        text=${text}
        checkable
        ?checked=${checked}
        @click=${() => set(change)}
      ></camo-menu-item>`;
    const label = dock.expanded ? "Collapse dock" : "Expand dock";
    return html`<camo-context-menu-area
      class="dock-button"
      @pointerup=${keepMenuOpen}
    >
      <button
        type="button"
        aria-label=${label}
        title=${`${label} (right-click for options)`}
        aria-expanded=${dock.expanded}
        @click=${() => set({ expanded: !dock.expanded })}
      >
        <camo-icon name=${dock.expanded ? "left_panel_close" : "left_panel_open"}></camo-icon>
      </button>
      ${option("Expanded", dock.expanded, { expanded: true })}
      ${option("Collapsed", !dock.expanded, { expanded: false })}
      <camo-menu-divider slot="items"></camo-menu-divider>
      ${option("Docked", !dock.floating, { floating: false })}
      ${option("Floating", dock.floating, { floating: true })}
    </camo-context-menu-area>`;
  }

  override render() {
    const { items, restarting } = this.status;
    return html`<footer data-region="status-bar" tabindex="-1" aria-label="Status bar">
      ${this.dockButton()}
      ${items.map((item) => html`<span title=${item.tooltip ?? ""}>${item.text}</span>`)}
      <div class="host">
        ${restarting ? html`<span role="status">Restarting ${restarting}…</span>` : nothing}
        ${this.shown.map(
          (job) => html`<span class="job">
            ${job.title}
            <camo-progress-bar label=${job.title} .progress=${job.fraction ?? null}></camo-progress-bar>
            ${
              job.cancellable
                ? html`<button
                    type="button"
                    aria-label=${`Cancel ${job.title}`}
                    title="Cancel"
                    @click=${() =>
                      this.dispatchEvent(
                        new CustomEvent("croft-cancel-job", {
                          detail: job.id,
                          bubbles: true,
                          composed: true,
                        }),
                      )}
                  >
                    <camo-icon name="close"></camo-icon>
                  </button>`
                : nothing
            }
          </span>`,
        )}
        <button type="button" title="Open Settings › Memory" @click=${this.openMemory}>
          ${memoryLabel(this.status)}
        </button>
      </div>
    </footer>`;
  }
}
