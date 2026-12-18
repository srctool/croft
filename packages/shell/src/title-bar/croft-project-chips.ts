// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * One tab per open project, with `▾` on the active one; what doesn't fit moves into that menu.
 * The active tab is drawn like a browser's: the content's color, flowing into the strip below.
 * The tabs are plain buttons, which `camo-chip` can't be shaped into.
 */

import { css, html, LitElement, nothing, type PropertyValues } from "lit";
import { customElement, property, query, state } from "lit/decorators.js";
import type { ProjectInfo } from "../projects.ts";
import { fitChips, mostUrgent, STATUS_LABEL } from "./model.ts";

const GAP = 2;
/** How far the pointer moves before a press on a chip becomes a drag. */
const DRAG_SLOP = 5;

@customElement("croft-project-chips")
export class CroftProjectChips extends LitElement {
  static override styles = css`
    :host {
      display: flex;
      flex: 1;
      min-width: 0;
      height: max(28px, var(--camo-chip-height, 28px)); /* 32 px when comfortable */
      align-items: center;
      gap: 6px;
    }
    .row {
      position: relative;
      display: flex;
      flex: 0 1 auto;
      min-width: 0;
      height: max(28px, var(--camo-chip-height, 28px)); /* 32 px when comfortable */
      gap: ${GAP}px;
      overflow: hidden;
      padding: 0 8px;
    }
    .chip {
      position: relative;
      display: inline-flex;
      flex: none;
      align-items: center;
      border-radius: 8px 8px 0 0;
      color: var(--camo-color-on-surface-variant);
    }
    .chip:not([data-active]):hover {
      background: color-mix(in srgb, var(--camo-color-on-surface) 8%, transparent);
    }
    .chip[data-active] {
      background: var(--camo-color-surface-container-high);
      color: var(--camo-color-on-surface);
    }
    /* The curves where the active tab meets the strip. */
    .chip[data-active]::before,
    .chip[data-active]::after {
      content: "";
      position: absolute;
      bottom: 0;
      width: 8px;
      height: 8px;
    }
    .chip[data-active]::before {
      left: -8px;
      background: radial-gradient(
        circle at 0 0,
        transparent 8px,
        var(--camo-color-surface-container-high) 8.5px
      );
    }
    .chip[data-active]::after {
      right: -8px;
      background: radial-gradient(
        circle at 100% 0,
        transparent 8px,
        var(--camo-color-surface-container-high) 8.5px
      );
    }
    .tab {
      all: unset;
      box-sizing: border-box;
      display: inline-flex;
      align-items: center;
      gap: 6px;
      height: max(28px, var(--camo-chip-height, 28px)); /* 32 px when comfortable */
      padding: 0 12px;
      border-radius: 8px 8px 0 0;
      font-size: 12px;
      white-space: nowrap;
      cursor: pointer;
    }
    .chip[data-active] .tab {
      padding-right: 4px;
    }
    .tab:focus-visible {
      outline: 2px solid var(--camo-color-primary);
      outline-offset: -2px;
    }
    .chip[data-overflow] {
      position: absolute;
      visibility: hidden;
    }
    .add {
      align-self: center;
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
      // The `▾` button draws its own shadow tree before the tabs can be measured.
      const menu = this.renderRoot.querySelector<LitElement>(".row camo-icon-button");
      void Promise.resolve(menu?.updateComplete).then(() => this.fit());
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
      ...this.renderRoot.querySelectorAll<HTMLElement>(".chip:not([data-overflow]) .tab"),
    ];
    const at = chips.indexOf(event.target as HTMLElement);
    if (at < 0) return;
    event.preventDefault();
    const step = event.key === "ArrowRight" ? 1 : -1;
    chips[(at + step + chips.length) % chips.length]?.focus();
  }

  private drag: { id: string; x: number; moved: boolean } | null = null;
  /** The click that ends a drag must not also activate the chip. */
  private swallowClick = false;

  // Pointer events, not HTML5 drag and drop: Tauri's file-drop handler blocks that on Windows.
  private dragStart(event: PointerEvent, id: string): void {
    this.swallowClick = false;
    if (event.button !== 0) return;
    this.drag = { id, x: event.clientX, moved: false };
    window.addEventListener("pointermove", this.dragMove);
    window.addEventListener("pointerup", this.dragEnd, { once: true });
  }

  private readonly dragMove = (event: PointerEvent): void => {
    if (this.drag && Math.abs(event.clientX - this.drag.x) > DRAG_SLOP) this.drag.moved = true;
  };

  private readonly dragEnd = (event: PointerEvent): void => {
    window.removeEventListener("pointermove", this.dragMove);
    const drag = this.drag;
    this.drag = null;
    if (!drag?.moved) return;
    this.swallowClick = true;
    const over = [
      ...this.renderRoot.querySelectorAll<HTMLElement>(".chip:not([data-overflow])"),
    ].find((chip) => {
      const box = chip.getBoundingClientRect();
      return event.clientX >= box.left && event.clientX <= box.right;
    });
    const index = this.projects.findIndex((p) => p.id === over?.dataset.id);
    if (index >= 0 && over?.dataset.id !== drag.id) {
      this.emit("croft-project-move", { id: drag.id, index });
    }
  };

  private chip(project: ProjectInfo) {
    const status = mostUrgent(project.statuses);
    const active = project.id === this.active;
    const overflow = this.shown !== null && !this.shown.has(project.id);
    return html`<span
      class="chip"
      data-id=${project.id}
      ?data-active=${active}
      ?data-overflow=${overflow}
      @pointerdown=${(e: PointerEvent) => this.dragStart(e, project.id)}
    >
      <button
        type="button"
        class="tab"
        data-name=${project.name}
        aria-label=${status ? `${project.name}, ${STATUS_LABEL[status]}` : project.name}
        aria-pressed=${active}
        title=${project.path}
        @click=${() => {
          if (!this.swallowClick) this.emit("croft-project-activate", project.id);
          this.swallowClick = false;
        }}
      >
        ${status ? html`<span class="dot" data-status=${status}></span>` : nothing}
        ${project.name}
      </button>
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
        ${this.projects.map((p) => this.chip(p))}
      </nav>
      <camo-icon-button
        class="add"
        label=${this.available ? "Open Folder…" : "Open Folder… (make a field first)"}
        ?disabled=${!this.available}
        @click=${() => this.emit("croft-project-open")}
      >
        <camo-icon name="add"></camo-icon>
      </camo-icon-button>`;
  }
}
