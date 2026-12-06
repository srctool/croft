// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** One chip per open project, with `▾` on the active one; what doesn't fit moves into that menu. */

import { css, html, LitElement, nothing, type PropertyValues } from "lit";
import { customElement, property, query, state } from "lit/decorators.js";
import type { ProjectInfo } from "../projects.ts";
import { fitChips, mostUrgent, STATUS_LABEL } from "./model.ts";

const GAP = 4;
const DRAG_TYPE = "application/x-croft-project";

@customElement("croft-project-chips")
export class CroftProjectChips extends LitElement {
  static override styles = css`
    :host {
      display: flex;
      flex: 1;
      min-width: 0;
      align-items: center;
      gap: 4px;
    }
    .row {
      position: relative;
      display: flex;
      flex: 0 1 auto;
      min-width: 0;
      height: 28px;
      align-items: center;
      gap: ${GAP}px;
      overflow: hidden;
      padding: 0 2px;
    }
    .chip {
      display: inline-flex;
      flex: none;
      align-items: center;
    }
    .chip[data-overflow] {
      position: absolute;
      visibility: hidden;
    }
    .dot {
      width: 8px;
      height: 8px;
      border-radius: 50%;
    }
    .dot[data-status="error"] {
      background: var(--camo-color-error);
    }
    .dot[data-status="warning"] {
      background: var(--camo-color-warning);
    }
    .dot[data-status="info"] {
      background: var(--camo-color-info);
    }
  `;

  @property({ attribute: false }) projects: readonly ProjectInfo[] = [];
  @property({ attribute: false }) active: string | null = null;
  @property({ attribute: false }) available = true;
  @state() private shown: ReadonlySet<string> | null = null;
  @query(".add") private add!: HTMLElement;

  private readonly observer = new ResizeObserver(() => this.fit());

  override connectedCallback(): void {
    super.connectedCallback();
    this.observer.observe(this);
  }

  override disconnectedCallback(): void {
    this.observer.disconnect();
    super.disconnectedCallback();
  }

  override updated(changed: PropertyValues): void {
    if (changed.has("projects") || changed.has("active")) {
      // Chips are measured after they've drawn their own shadow trees.
      const chips = [...this.renderRoot.querySelectorAll<LitElement>("camo-chip")];
      void Promise.all(chips.map((c) => c.updateComplete)).then(() => this.fit());
    }
  }

  private fit(): void {
    const wrappers = [...this.renderRoot.querySelectorAll<HTMLElement>(".chip")];
    const available = this.clientWidth - (this.add?.offsetWidth ?? 0) - 2 * GAP - 4;
    const fits = fitChips(
      wrappers.map((w) => w.offsetWidth),
      available,
      this.projects.findIndex((p) => p.id === this.active),
      GAP,
    );
    const next = new Set(fits.map((i) => this.projects[i]?.id ?? ""));
    const same =
      this.shown !== null &&
      this.shown.size === next.size &&
      [...next].every((id) => this.shown?.has(id));
    if (!same) this.shown = next;
  }

  private emit(name: string, detail?: unknown): void {
    this.dispatchEvent(new CustomEvent(name, { detail }));
  }

  private onKey(event: KeyboardEvent): void {
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
    const chips = [
      ...this.renderRoot.querySelectorAll<HTMLElement>(".chip:not([data-overflow]) camo-chip"),
    ];
    const at = chips.indexOf(event.target as HTMLElement);
    if (at < 0) return;
    event.preventDefault();
    const step = event.key === "ArrowRight" ? 1 : -1;
    chips[(at + step + chips.length) % chips.length]?.focus();
  }

  private drop(event: DragEvent, index: number): void {
    const id = event.dataTransfer?.getData(DRAG_TYPE);
    if (!id) return;
    event.preventDefault();
    event.stopPropagation();
    this.emit("croft-project-move", { id, index });
  }

  private chip(project: ProjectInfo, index: number) {
    const status = mostUrgent(project.statuses);
    const active = project.id === this.active;
    const overflow = this.shown !== null && !this.shown.has(project.id);
    return html`<span
      class="chip"
      data-id=${project.id}
      ?data-overflow=${overflow}
      draggable="true"
      @dragstart=${(e: DragEvent) => e.dataTransfer?.setData(DRAG_TYPE, project.id)}
      @dragover=${(e: DragEvent) => e.preventDefault()}
      @drop=${(e: DragEvent) => this.drop(e, index)}
    >
      <camo-chip
        label=${project.name}
        aria-label=${status ? `${project.name}, ${STATUS_LABEL[status]}` : project.name}
        title=${project.path}
        selectable
        ?selected=${active}
        @click=${() => this.emit("croft-project-activate", project.id)}
      >
        ${status ? html`<span slot="leading" class="dot" data-status=${status}></span>` : nothing}
      </camo-chip>
      ${
        active
          ? html`<camo-icon-button label="Project menu" @click=${() => this.emit("croft-project-menu")}>
              <camo-icon name="keyboard_arrow_down"></camo-icon>
            </camo-icon-button>`
          : nothing
      }
    </span>`;
  }

  override render() {
    return html`<nav
        class="row"
        aria-label="Projects"
        data-tauri-drag-region="false"
        @keydown=${this.onKey}
      >
        ${this.projects.map((p, i) => this.chip(p, i))}
      </nav>
      <camo-icon-button
        class="add"
        label=${this.available ? "Open Folder…" : "Open Folder… (not yet)"}
        ?disabled=${!this.available}
        @click=${() => this.emit("croft-project-open")}
      >
        <camo-icon name="add"></camo-icon>
      </camo-icon-button>`;
  }
}
