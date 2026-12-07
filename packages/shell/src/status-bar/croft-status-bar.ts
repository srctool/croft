// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The 22 px status bar (FR-8). */

import { css, html, LitElement, nothing, type PropertyValues } from "lit";
import { customElement, property, state } from "lit/decorators.js";
import { dueJobs, emptyStatus, type Job, memoryLabel, type StatusData } from "./model.ts";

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

  override render() {
    const { items, restarting } = this.status;
    return html`<footer data-region="status-bar" tabindex="-1" aria-label="Status bar">
      ${items.map((item) => html`<span title=${item.tooltip ?? ""}>${item.text}</span>`)}
      <div class="host">
        ${restarting ? html`<span role="status">Restarting ${restarting}…</span>` : nothing}
        ${this.shown.map(
          (job) => html`<span class="job">
            ${job.title}
            <camo-progress-bar label=${job.title} .progress=${job.fraction ?? null}></camo-progress-bar>
          </span>`,
        )}
        <button type="button" title="Open Settings › Memory" @click=${this.openMemory}>
          ${memoryLabel(this.status)}
        </button>
      </div>
    </footer>`;
  }
}
