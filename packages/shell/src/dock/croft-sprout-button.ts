// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The sprout button (FR-3): a round button that floats over the window, is dragged anywhere and snaps
 * to the nearest edge or corner, and fades when idle. A tap, or `mod+shift+D`, opens a picker with
 * the profile's sprouts and Add Sprout. A press that moves less than 5 px is a tap.
 */

import { css, html, LitElement, nothing, type PropertyValues } from "lit";
import { customElement, property, query, state } from "lit/decorators.js";
import { repeat } from "lit/directives/repeat.js";
import { styleMap } from "lit/directives/style-map.js";
import type { BadgeStore } from "../badges.ts";
import type { DockItem, DockPrefs } from "../dock.ts";
import { sproutTile, tileStyles } from "../icons/tile.ts";
import { defaultLook, type IconLook } from "../look.ts";
import { keepMenuOpen } from "./keep-menu-open.ts";
import {
  clampPosition,
  gridStep,
  isDrag,
  moveItem,
  nearestIndex,
  pickerSide,
  project,
  snap,
} from "./model.ts";

export type DockAction =
  | { readonly kind: "focus" | "configure" | "disable" | "show" | "uninstall"; readonly id: string }
  | { readonly kind: "add" };

const SIZE = 44;
/** Tiles per row in the picker. */
const COLUMNS = 3;
/** The gap between a resting button and the window's edge (px). */
const MARGIN = 8;
/** Where the button starts, and how far an arrow key moves it (fraction of the window). */
const START = { x: 1 - (SIZE + MARGIN) / 1000, y: 0.6 };
const NUDGE = 0.02;

@customElement("croft-sprout-button")
export class CroftSproutButton extends LitElement {
  static override styles = [
    tileStyles,
    css`
    :host {
      display: contents;
    }
    .fab {
      all: unset;
      box-sizing: border-box;
      position: fixed;
      z-index: 20;
      display: grid;
      place-items: center;
      width: 44px;
      height: 44px;
      border-radius: 22px;
      background: var(--camo-color-surface-container-highest, var(--camo-color-surface-container));
      color: var(--camo-color-on-surface);
      border: 1px solid var(--camo-color-outline);
      box-shadow: 0 4px 14px rgb(0 0 0 / 0.35);
      cursor: grab;
      touch-action: none;
      opacity: 0.45;
      /* A short spring: it overshoots the edge a little and settles, as AssistiveTouch does. */
      transition:
        opacity 160ms,
        left 420ms cubic-bezier(0.2, 1.3, 0.4, 1),
        top 420ms cubic-bezier(0.2, 1.3, 0.4, 1);
    }
    /*
     * Glass (FR-66): the button is the one place besides the switcher bar that is drawn as Liquid
     * Glass, with the same recipe as the Cupertino skin's (translucent fill, blur, a bright edge).
     * It stays the opaque fill above where blur isn't supported or Reduce Transparency is on.
     */
    @supports (backdrop-filter: blur(1px)) or (-webkit-backdrop-filter: blur(1px)) {
      @media (prefers-reduced-transparency: no-preference) {
        .fab {
          background: color-mix(
            in srgb,
            var(--camo-color-surface-container-highest, var(--camo-color-surface-container)) 55%,
            transparent
          );
          -webkit-backdrop-filter: blur(16px) saturate(180%);
          backdrop-filter: blur(16px) saturate(180%);
          border-color: color-mix(in srgb, white 25%, transparent);
          box-shadow:
            inset 0 0.5px 0 color-mix(in srgb, white 55%, transparent),
            0 4px 14px rgb(0 0 0 / 0.25);
        }
      }
    }
    /* The panel takes the button's place while it is open. */
    .fab[data-away] {
      opacity: 0;
      visibility: hidden;
      pointer-events: none;
    }
    .fab:hover,
    .fab:focus-visible,
    .fab[data-dragging] {
      opacity: 1;
    }
    .fab[data-dragging] {
      cursor: grabbing;
      transition: opacity 160ms;
    }
    .fab:focus-visible {
      outline: 2px solid var(--camo-color-primary);
      outline-offset: 2px;
    }
    .fab camo-icon {
      --camo-icon-size: 22px;
    }
    /*
     * Like AssistiveTouch: a dark, translucent, rounded square that is the same in every theme,
     * with white icons over their names in a 3 by 3 grid. More than nine tiles scroll inside it.
     */
    .picker {
      position: fixed;
      z-index: 21;
      box-sizing: border-box;
      display: grid;
      grid-template-columns: repeat(3, 76px);
      grid-auto-rows: 76px;
      align-content: start;
      gap: 6px;
      width: 264px;
      height: 264px;
      padding: 12px;
      overflow: hidden auto;
      scrollbar-width: none;
      border-radius: 40px;
      color: #fff;
      background: rgb(34 34 36 / 0.88);
      backdrop-filter: blur(22px) saturate(1.4);
      -webkit-backdrop-filter: blur(22px) saturate(1.4);
      box-shadow:
        0 0 0 0.5px rgb(255 255 255 / 0.12),
        0 14px 40px rgb(0 0 0 / 0.5);
      transform-origin: var(--origin, center);
      animation: pop 200ms cubic-bezier(0.2, 1.2, 0.4, 1);
    }
    .picker::-webkit-scrollbar {
      display: none;
    }
    @keyframes pop {
      from {
        opacity: 0;
        transform: scale(0.4);
      }
    }
    @media (prefers-reduced-motion: reduce) {
      .picker {
        animation: none;
      }
    }
    .picker button {
      all: unset;
      box-sizing: border-box;
      width: 76px;
      height: 76px;
      display: flex;
      flex-direction: column;
      align-items: center;
      justify-content: center;
      gap: 6px;
      padding: 6px 4px;
      /* Concentric with the panel: its 40px corner less its 12px padding. */
      border-radius: 28px;
      color: inherit;
      cursor: pointer;
    }
    .picker button:hover {
      background: rgb(255 255 255 / 0.12);
    }
    .picker button:active {
      background: rgb(255 255 255 / 0.22);
    }
    .picker button:focus-visible {
      outline: 2px solid #fff;
      outline-offset: -3px;
    }
    .picker button[aria-current="true"] {
      background: rgb(255 255 255 / 0.2);
    }
    .picker button[data-dragging] {
      opacity: 0.5;
    }
    camo-context-menu-area,
    camo-badged-box {
      display: block;
    }
    .tile-icon {
      display: grid;
      place-items: center;
      width: 32px;
      height: 32px;
    }
    .tile-icon camo-icon {
      --camo-icon-size: 28px;
    }
    .name {
      max-width: 100%;
      overflow: hidden;
      text-overflow: ellipsis;
      white-space: nowrap;
      font: 500 11px/1.2 system-ui, sans-serif;
      color: rgb(255 255 255 / 0.92);
    }
    .dev {
      font-size: 9px;
      line-height: 1;
      opacity: 0.7;
    }
    /* A tile is the button's face: the button's own circle goes, except in one-color. */
    .fab[data-tile] {
      --croft-tile-size: 44px;
      background: none;
      border: 0;
      box-shadow: none;
      filter: drop-shadow(0 4px 10px rgb(0 0 0 / 0.35));
    }
  `,
  ];

  @property({ attribute: false }) items: readonly DockItem[] = [];
  @property({ attribute: false }) prefs: DockPrefs = { order: [], x: null, y: null };
  @property({ attribute: false }) focused: string | null = null;
  @property({ attribute: false }) badges: BadgeStore | null = null;
  @property({ attribute: false }) look: IconLook = defaultLook;
  /** Pixels at the right edge the button keeps clear of: the companion rail (#340). */
  @property({ type: Number }) reserveRight = 0;

  @state() private open = false;
  @state() private cursor = 0;
  @state() private dragging: number | null = null;
  /** The button's place while it is being dragged. */
  @state() private moving: { x: number; y: number } | null = null;
  @query(".fab") private fab!: HTMLElement;
  @query(".picker") private picker!: HTMLElement | null;

  private unwatch: (() => void) | undefined;
  /** A drag ends with a click on the same element, which must not act. */
  private dragged = false;

  private readonly onWindowDown = (event: Event): void => {
    if (this.open && !this.inside(event)) this.close(false);
  };
  private readonly onBlur = (): void => this.close(false);

  override connectedCallback(): void {
    super.connectedCallback();
    this.unwatch = this.badges?.subscribe(() => this.requestUpdate());
    window.addEventListener("pointerdown", this.onWindowDown, true);
    // Clicking into a sprout's frame blurs the window; it never reaches a pointer listener here.
    window.addEventListener("blur", this.onBlur);
  }

  override disconnectedCallback(): void {
    this.unwatch?.();
    window.removeEventListener("pointerdown", this.onWindowDown, true);
    window.removeEventListener("blur", this.onBlur);
    super.disconnectedCallback();
  }

  private inside(event: Event): boolean {
    const path = event.composedPath();
    return path.includes(this.fab) || (this.picker !== null && path.includes(this.picker));
  }

  /** `mod+shift+D`: opens the picker and puts the keyboard on it. */
  async show(): Promise<void> {
    if (this.open) {
      this.close(true);
      return;
    }
    await this.openPicker();
  }

  /** F6 lands on the button itself. */
  focusButton(): void {
    this.fab.focus();
  }

  private async openPicker(): Promise<void> {
    this.open = true;
    const at = this.items.findIndex((i) => i.id === this.focused);
    this.cursor = Math.max(at, 0);
    await this.updateComplete;
    this.entries()[this.cursor]?.focus();
  }

  private close(refocus: boolean): void {
    if (!this.open) return;
    this.open = false;
    if (refocus) void this.updateComplete.then(() => this.fab.focus());
  }

  private entries(): HTMLElement[] {
    return [...this.renderRoot.querySelectorAll<HTMLElement>(".picker button")];
  }

  private emit(name: string, detail: unknown): void {
    this.dispatchEvent(new CustomEvent(name, { detail }));
  }

  /** Whatever is chosen, the panel gives the button back. */
  private act(action: DockAction): void {
    this.close(false);
    this.emit("croft-dock-action", action);
  }

  private save(change: Partial<DockPrefs>): void {
    this.emit("croft-dock-prefs", { ...this.prefs, ...change });
  }

  private place(): { x: number; y: number } {
    return this.moving ?? { x: this.prefs.x ?? START.x, y: this.prefs.y ?? START.y };
  }

  private bounds() {
    return {
      bar: { width: SIZE, height: SIZE },
      window: { width: window.innerWidth, height: window.innerHeight },
    };
  }

  /** A press moves the button once it passes the threshold; letting go under it is a tap. */
  private pressButton(event: PointerEvent): void {
    if (event.button !== 0) return;
    const button = event.currentTarget as HTMLElement;
    const box = button.getBoundingClientRect();
    const hold = { x: event.clientX - box.left, y: event.clientY - box.top };
    const origin = { x: event.clientX, y: event.clientY };
    const { bar, window: size } = this.bounds();
    this.dragged = false;
    button.setPointerCapture(event.pointerId);
    // The last 100 ms of the drag, for how fast it was going when let go.
    const trail: { t: number; x: number; y: number }[] = [];
    const move = (e: PointerEvent): void => {
      trail.push({ t: e.timeStamp, x: e.clientX, y: e.clientY });
      while (trail.length > 2 && e.timeStamp - (trail[0]?.t ?? 0) > 100) trail.shift();
      if (!this.dragged && !isDrag(e.clientX - origin.x, e.clientY - origin.y)) return;
      if (!this.dragged) {
        this.dragged = true;
        this.close(false);
      }
      this.moving = clampPosition(
        (e.clientX - hold.x) / size.width,
        (e.clientY - hold.y) / size.height,
        bar,
        size,
      );
    };
    const up = (e: PointerEvent): void => {
      button.removeEventListener("pointermove", move);
      button.removeEventListener("pointerup", up);
      button.removeEventListener("pointercancel", up);
      const landed = this.moving;
      this.moving = null;
      if (landed && e.type === "pointerup") {
        const first = trail[0];
        const last = trail.at(-1);
        // A pause before letting go is a stop, not a throw.
        const held = last ? e.timeStamp - last.t : 0;
        const span = first && last && held < 60 ? last.t - first.t : 0;
        const vx = first && last && span > 0 ? (last.x - first.x) / span : 0;
        const vy = first && last && span > 0 ? (last.y - first.y) / span : 0;
        const heading = project(landed.x, landed.y, vx, vy, bar, size);
        this.save(snap(heading.x, heading.y, bar, size, MARGIN));
      }
    };
    button.addEventListener("pointermove", move);
    button.addEventListener("pointerup", up);
    button.addEventListener("pointercancel", up);
  }

  private clickButton(): void {
    if (this.dragged) this.dragged = false;
    else if (this.open) this.close(true);
    else void this.openPicker();
  }

  private keyButton(event: KeyboardEvent): void {
    const { bar, window: size } = this.bounds();
    if (event.key === "ArrowDown" && !event.altKey && !this.open) {
      event.preventDefault();
      void this.openPicker();
      return;
    }
    // Alt with an arrow moves the button, as the mouse does; it snaps like a drop.
    if (!event.altKey) return;
    const dx = event.key === "ArrowLeft" ? -NUDGE : event.key === "ArrowRight" ? NUDGE : 0;
    const dy = event.key === "ArrowUp" ? -NUDGE : event.key === "ArrowDown" ? NUDGE : 0;
    if (!dx && !dy) return;
    event.preventDefault();
    const at = this.place();
    const next = clampPosition(at.x + dx, at.y + dy, bar, size);
    this.save(snap(next.x, next.y, bar, size, MARGIN));
  }

  private async reorder(from: number, to: number): Promise<void> {
    if (from === to || to < 0 || to >= this.items.length) return;
    const order = moveItem(
      this.items.map((i) => i.id),
      from,
      to,
    );
    this.cursor = to;
    this.save({ order });
    // The parent answers with the new order; the keyboard stays on the entry that moved.
    await new Promise((done) => setTimeout(done));
    await this.updateComplete;
    this.entries()[this.cursor]?.focus();
  }

  private keyPicker(event: KeyboardEvent): void {
    if (event.key === "Escape") {
      event.preventDefault();
      this.close(true);
      return;
    }
    const entries = this.entries();
    const at = entries.indexOf(event.target as HTMLElement);
    if (at < 0) return;
    const step =
      event.key === "ArrowRight"
        ? 1
        : event.key === "ArrowLeft"
          ? -1
          : event.key === "ArrowDown"
            ? COLUMNS
            : event.key === "ArrowUp"
              ? -COLUMNS
              : 0;
    if (step && event.altKey) {
      event.preventDefault();
      if (at < this.items.length) void this.reorder(at, at + step);
      return;
    }
    let next: number;
    if (step) next = gridStep(at, step, entries.length, COLUMNS);
    else if (event.key === "Home") next = 0;
    else if (event.key === "End") next = entries.length - 1;
    else return;
    event.preventDefault();
    this.cursor = next;
    entries[next]?.focus();
  }

  private pressEntry(event: PointerEvent, from: number): void {
    if (event.button !== 0) return;
    const entry = event.currentTarget as HTMLElement;
    const origin = { x: event.clientX, y: event.clientY };
    this.dragged = false;
    const move = (e: PointerEvent): void => {
      if (!this.dragged && Math.hypot(e.clientX - origin.x, e.clientY - origin.y) < 4) return;
      if (!this.dragged) entry.setPointerCapture(e.pointerId);
      this.dragged = true;
      this.dragging = from;
    };
    const up = (e: PointerEvent): void => {
      entry.removeEventListener("pointermove", move);
      entry.removeEventListener("pointerup", up);
      entry.removeEventListener("pointercancel", up);
      this.dragging = null;
      if (!this.dragged || e.type === "pointercancel") return;
      const centers = this.entries()
        .slice(0, this.items.length)
        .map((b) => {
          const box = b.getBoundingClientRect();
          return { x: box.left + box.width / 2, y: box.top + box.height / 2 };
        });
      void this.reorder(from, nearestIndex(centers, e.clientX, e.clientY));
    };
    entry.addEventListener("pointermove", move);
    entry.addEventListener("pointerup", up);
    entry.addEventListener("pointercancel", up);
  }

  protected override willUpdate(changed: PropertyValues): void {
    if (changed.has("items")) this.cursor = Math.min(this.cursor, this.items.length);
    if (changed.has("items") && this.open && this.items.length === 0) this.open = false;
  }

  private menu(item: DockItem) {
    const entry = (text: string, run: () => void, disabled = false) =>
      html`<camo-menu-item slot="items" text=${text} ?disabled=${disabled} @click=${run}></camo-menu-item>`;
    // For entries that open a dialog: let the menu hear that it closed first, or WebKit leaves it
    // marked open and it won't open again.
    const ask = (kind: "configure" | "uninstall") => () => {
      setTimeout(() => this.act({ kind, id: item.id }), 50);
    };
    return [
      entry("Configure parts…", ask("configure")),
      entry("Disable in this field", () => this.act({ kind: "disable", id: item.id })),
      entry("Show in Sprouts", () => this.act({ kind: "show", id: item.id })),
      entry("Check for updates", () => {}, true),
      html`<camo-menu-divider slot="items"></camo-menu-divider>`,
      html`<camo-menu-item
        slot="items"
        text="Uninstall…"
        tone="error"
        @click=${ask("uninstall")}
      ></camo-menu-item>`,
    ];
  }

  private entry(item: DockItem, index: number) {
    const badge = this.badges?.get(item.id);
    const name = item.dev ? `${item.name} (Dev)` : item.name;
    return html`<camo-context-menu-area @pointerup=${keepMenuOpen}>
      <camo-badged-box>
        <button
          type="button"
          role="menuitem"
          data-id=${item.id}
          title=${name}
          aria-current=${item.id === this.focused}
          tabindex=${index === this.cursor ? 0 : -1}
          ?data-dragging=${this.dragging === index}
          @pointerdown=${(e: PointerEvent) => this.pressEntry(e, index)}
          @click=${() => {
            if (this.dragged) {
              this.dragged = false;
              return;
            }
            this.close(false);
            this.act({ kind: "focus", id: item.id });
          }}
        >
          ${sproutTile(item, this.look)}<span class="name">${item.name}</span>${item.dev ? html`<span class="dev">(Dev)</span>` : nothing}
        </button>
        ${
          badge
            ? html`<camo-badge slot="badge" count=${badge.count ?? nothing}></camo-badge>`
            : nothing
        }
      </camo-badged-box>
      ${this.menu(item)}
    </camo-context-menu-area>`;
  }

  /** Beside the button, opening toward the room there is. */
  private pickerStyle(at: { x: number; y: number }): Record<string, string> {
    const { below, right } = pickerSide(at.x, at.y);
    const left = at.x * window.innerWidth;
    const top = at.y * window.innerHeight;
    const style: Record<string, string> = {};
    if (right) style.right = `${Math.max(MARGIN, window.innerWidth - left - SIZE)}px`;
    else style.left = `${left}px`;
    if (below) style.top = `${top + SIZE + 6}px`;
    else style.bottom = `${Math.max(MARGIN, window.innerHeight - top + 6)}px`;
    // It grows out of the corner nearest the button.
    style["--origin"] = `${below ? "top" : "bottom"} ${right ? "right" : "left"}`;
    return style;
  }

  override render() {
    const at = this.place();
    const dragging = this.moving !== null;
    const focused = this.items.find((i) => i.id === this.focused);
    return html`<button
        type="button"
        class="fab"
        data-region="sprout-button"
        aria-label="Sprouts"
        title="Sprouts (drag to move)"
        aria-haspopup="menu"
        aria-expanded=${this.open}
        ?data-tile=${focused !== undefined && this.look.style !== "mono"}
        ?data-dragging=${dragging}
        ?data-away=${this.open}
        style=${styleMap({
          left: `min(${at.x * 100}vw, calc(100vw - ${SIZE + this.reserveRight}px))`,
          top: `min(${at.y * 100}vh, calc(100vh - ${SIZE}px))`,
        })}
        @pointerdown=${this.pressButton}
        @click=${this.clickButton}
        @keydown=${this.keyButton}
      >
        ${focused ? sproutTile(focused, this.look) : html`<camo-icon name="spa"></camo-icon>`}
      </button>
      ${
        this.open
          ? html`<div
              class="picker"
              role="menu"
              aria-label="Sprouts"
              style=${styleMap(this.pickerStyle(at))}
              @keydown=${this.keyPicker}
            >
              ${repeat(
                this.items,
                (item) => item.id,
                (item, i) => this.entry(item, i),
              )}
              <button
                type="button"
                role="menuitem"
                tabindex=${this.cursor === this.items.length ? 0 : -1}
                @click=${() => {
                  this.close(false);
                  this.act({ kind: "add" });
                }}
              >
                <span class="tile-icon"><camo-icon name="add"></camo-icon></span><span class="name">Add Sprout</span>
              </button>
            </div>`
          : nothing
      }`;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    "croft-sprout-button": CroftSproutButton;
  }
}
