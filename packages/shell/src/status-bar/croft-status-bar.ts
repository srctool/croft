// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The status bar (FR-8): a flat strip in the tab row's colour under the panels, shown or hidden in Settings › General. */

import { css, html, LitElement, nothing, type PropertyValues } from "lit";
import { customElement, property, state } from "lit/decorators.js";
import {
  dueJobs,
  emptyStatus,
  type Job,
  type SidecarItem,
  type StatusData,
  sidecarButton,
  sidecarStateText,
} from "./model.ts";

@customElement("croft-status-bar")
export class CroftStatusBar extends LitElement {
  static override styles = css`
    :host {
      display: block;
    }
    /* The window's frame again, like the strip the project tabs sit on: no panel of its own. */
    footer {
      display: flex;
      align-items: center;
      gap: 16px;
      height: 24px;
      padding: 0 12px;
      box-sizing: border-box;
      font-size: 11px;
      white-space: nowrap;
      overflow: hidden;
      background: var(--camo-color-outline-variant);
      color: var(--camo-color-on-surface);
    }
    .host {
      display: flex;
      align-items: center;
      gap: 16px;
      margin-left: auto;
    }
    .sidecar {
      display: inline-flex;
      align-items: center;
      gap: 6px;
    }
    .sidecar .state {
      opacity: 0.75;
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
      display: inline-grid;
      place-items: center;
      border: 0;
      padding: 0 4px;
      font: inherit;
      color: inherit;
      background: transparent;
      border-radius: 4px;
      cursor: pointer;
    }
    button:hover {
      background: color-mix(in srgb, var(--camo-color-on-surface) 8%, transparent);
    }
    button:focus-visible {
      outline: 2px solid var(--camo-color-primary);
    }
    button camo-icon {
      --camo-icon-size: 14px;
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

  private fire(name: string, detail: string): void {
    this.dispatchEvent(new CustomEvent(name, { detail, bubbles: true, composed: true }));
  }

  /** A helper a sprout shows: its name (a button when it has a command), state, text and Start or Stop. */
  private sidecar(item: SidecarItem) {
    const action = sidecarButton(item);
    return html`<span class="sidecar" data-sidecar=${item.sprout} data-state=${item.state}>
      ${
        item.command
          ? html`<button
              type="button"
              @click=${() => this.fire("croft-sidecar-run", item.command ?? "")}
            >
              ${item.label}
            </button>`
          : html`<span>${item.label}</span>`
      }
      <span class="state" role="status">${sidecarStateText(item)}</span>
      ${item.text ? html`<span>${item.text}</span>` : nothing}
      <button
        type="button"
        aria-label=${`${action} ${item.label}`}
        @click=${() => this.fire(`croft-sidecar-${action.toLowerCase()}`, item.sprout)}
      >
        ${action}
      </button>
    </span>`;
  }

  override render() {
    const { items, sidecars, restarting } = this.status;
    return html`<footer data-region="status-bar" tabindex="-1" aria-label="Status bar">
      ${items.map((item) => html`<span title=${item.tooltip ?? ""}>${item.text}</span>`)}
      ${sidecars.map((item) => this.sidecar(item))}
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
      </div>
    </footer>`;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    "croft-status-bar": CroftStatusBar;
  }
}
