// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The sprout dock (H8, H9; FR-3): a strip at the left edge, or a bar the user moves around that can
 * hide itself. One icon per sprout with a workbench, then Add Sprout. Collapsed it shows the icons
 * only; expanded, each has its name beside it.
 *
 * The icons are plain buttons: collapsed they are 40 by 30 (UI Specification), which `camo-icon-button`,
 * square by design, can't draw.
 */

import { css, html, LitElement, nothing, type PropertyValues } from "lit";
import { customElement, property, query, state } from "lit/decorators.js";
import { repeat } from "lit/directives/repeat.js";
import { styleMap } from "lit/directives/style-map.js";
import type { BadgeStore } from "../badges.ts";
import type { DockItem, DockPrefs } from "../dock.ts";
import { AutoHide, clampPosition, dropIndex, edgeFor, moveItem } from "./model.ts";

export type DockAction =
  | { readonly kind: "focus" | "configure" | "disable" | "show" | "uninstall"; readonly id: string }
  | { readonly kind: "add" };

/** Pixels the pointer moves before a press on an icon becomes a drag. */
const DRAG_AFTER = 4;
/** Where a floating dock starts, and how far an arrow key moves it (fraction of the window). */
const START = { x: 0.01, y: 0.2 };
const NUDGE = 0.02;

type ContextArea = HTMLElement & { open: boolean; show(x: number, y: number): Promise<void> };

/**
 * WebKit asks for a context menu when the button goes down, and the release then dismisses the
 * menu it just opened (a `camo-context-menu-area` bug). Open it again if the release closed it.
 * A new press or key means the user closed it, perhaps by choosing an entry: leave it closed, or
 * the menu comes back over whatever they do next.
 */
function keepMenuOpen(event: PointerEvent): void {
  if (event.button !== 2 && !(event.button === 0 && event.ctrlKey)) return;
  const area = event.currentTarget as ContextArea;
  const { clientX, clientY } = event;
  const acted = new AbortController();
  // After the `toggle` event that tells the menu it closed.
  const timer = setTimeout(() => {
    acted.abort();
    if (!area.open) void area.show(clientX, clientY);
  }, 50);
  const stop = (): void => {
    clearTimeout(timer);
    acted.abort();
  };
  const options = { capture: true, signal: acted.signal };
  window.addEventListener("pointerdown", stop, options);
  window.addEventListener("keydown", stop, options);
}

@customElement("croft-dock")
export class CroftDock extends LitElement {
  static override styles = css`
    :host {
      display: flex;
      min-height: 0;
    }
    :host([floating]) {
      display: contents;
    }
    nav {
      box-sizing: border-box;
      display: flex;
      flex-direction: column;
      align-items: center;
      width: 52px;
      padding: 6px 0;
      background: var(--camo-color-surface-container);
    }
    :host([floating]) nav {
      position: fixed;
      z-index: 20;
      max-height: calc(100vh - 16px);
      border: 1px solid var(--camo-color-outline);
      border-radius: 14px;
      box-shadow: 0 6px 20px rgb(0 0 0 / 0.35);
      transition: opacity 120ms, translate 120ms;
    }
    :host([floating]) nav[data-hidden] {
      opacity: 0;
      pointer-events: none;
      translate: var(--away) 0;
    }
    .tools {
      display: flex;
      flex-direction: column;
      align-items: center;
      gap: 4px;
      min-height: 0;
      overflow: hidden auto;
      outline: none;
    }
    button {
      all: unset;
      box-sizing: border-box;
      flex: none;
      display: grid;
      place-items: center;
      width: 40px;
      height: 30px;
      border-radius: 15px;
      color: var(--camo-color-on-surface-variant);
      cursor: pointer;
      touch-action: none;
    }
    button:hover {
      background: var(--camo-color-surface-container-high);
    }
    button:focus-visible {
      outline: 2px solid var(--camo-color-primary);
      outline-offset: -2px;
    }
    button[aria-pressed="true"] {
      background: var(--camo-color-secondary-container);
      color: var(--camo-color-on-secondary-container);
    }
    button[data-dragging] {
      opacity: 0.5;
    }
    :host([expanded]) nav {
      width: 180px;
    }
    :host([expanded]) .tools,
    :host([expanded]) camo-context-menu-area,
    :host([expanded]) camo-badged-box {
      align-self: stretch;
    }
    :host([expanded]) .tools {
      align-items: stretch;
      padding: 0 6px;
    }
    :host([expanded]) camo-context-menu-area,
    :host([expanded]) camo-badged-box {
      display: flex;
      flex-direction: column;
      align-items: stretch;
    }
    :host([expanded]) .tools button {
      display: flex;
      align-items: center;
      gap: 8px;
      width: 100%;
      padding: 0 11px;
    }
    :host([expanded]) hr {
      align-self: center;
    }
    .name {
      min-width: 0;
      overflow: hidden;
      text-overflow: ellipsis;
      white-space: nowrap;
    }
    .toggle {
      margin-top: 4px;
    }
    .glyph {
      width: 18px;
      height: 18px;
      background: currentColor;
      mask: no-repeat center / contain;
      -webkit-mask: no-repeat center / contain;
    }
    .letter {
      font: 600 13px/1 system-ui, sans-serif;
    }
    .dev {
      font-size: 9px;
      line-height: 1;
      color: var(--camo-color-on-surface-variant);
    }
    .grip {
      height: 14px;
      margin-bottom: 4px;
      cursor: grab;
    }
    .grip::before {
      content: "";
      width: 18px;
      height: 4px;
      border-radius: 2px;
      background: var(--camo-color-outline);
    }
    hr {
      width: 24px;
      margin: 2px 0;
      border: 0;
      border-top: 1px solid var(--camo-color-outline-variant, var(--camo-color-outline));
    }
    .edge {
      position: fixed;
      top: 36px;
      bottom: 22px;
      width: 6px;
      z-index: 19;
    }
    .edge[data-edge="left"] {
      left: 0;
    }
    .edge[data-edge="right"] {
      right: 0;
    }
  `;

  @property({ attribute: false }) items: readonly DockItem[] = [];
  @property({ attribute: false }) prefs: DockPrefs = {
    floating: false,
    auto_hide: false,
    expanded: false,
    order: [],
    x: null,
    y: null,
  };
  @property({ attribute: false }) focused: string | null = null;
  @property({ attribute: false }) badges: BadgeStore | null = null;

  /** The toolbar's one tab stop. */
  @state() private cursor = 0;
  @state() private hidden_ = false;
  @state() private dragging: number | null = null;
  /** The bar's place while it is being dragged. */
  @state() private moving: { x: number; y: number } | null = null;
  @query("nav") private bar!: HTMLElement;

  private readonly autoHide = new AutoHide((hidden) => {
    this.hidden_ = hidden;
  });
  private unwatch: (() => void) | undefined;
  /** A drag ends with a click on the same button, which must not focus the sprout. */
  private dragged = false;

  override connectedCallback(): void {
    super.connectedCallback();
    this.unwatch = this.badges?.subscribe(() => this.requestUpdate());
  }

  override disconnectedCallback(): void {
    this.unwatch?.();
    this.autoHide.dispose();
    super.disconnectedCallback();
  }

  /** `mod+shift+D`: shows a hidden dock and puts the keyboard on it. */
  async reveal(): Promise<void> {
    this.autoHide.reveal();
    await this.updateComplete;
    this.current()?.focus();
  }

  private buttons(): HTMLElement[] {
    return [...this.renderRoot.querySelectorAll<HTMLElement>(".tools button")];
  }

  private current(): HTMLElement | undefined {
    return this.buttons()[this.cursor];
  }

  private emit(name: string, detail: unknown): void {
    this.dispatchEvent(new CustomEvent(name, { detail }));
  }

  private act(action: DockAction): void {
    this.emit("croft-dock-action", action);
  }

  private save(change: Partial<DockPrefs>): void {
    this.emit("croft-dock-prefs", { ...this.prefs, ...change });
  }

  protected override willUpdate(changed: PropertyValues): void {
    if (changed.has("prefs")) {
      this.toggleAttribute("floating", this.prefs.floating);
      this.toggleAttribute("expanded", this.prefs.expanded);
      this.autoHide.setEnabled(this.prefs.floating && this.prefs.auto_hide);
    }
    if (changed.has("focused")) {
      const at = this.items.findIndex((i) => i.id === this.focused);
      if (at >= 0) this.cursor = at;
    }
    this.cursor = Math.min(this.cursor, this.items.length);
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
    // The parent answers with the new order; the keyboard stays on the icon that moved.
    await new Promise((done) => setTimeout(done));
    await this.updateComplete;
    this.current()?.focus();
  }

  private onKey(event: KeyboardEvent): void {
    const buttons = this.buttons();
    const at = buttons.indexOf(event.target as HTMLElement);
    if (at < 0) return;
    const step = event.key === "ArrowDown" ? 1 : event.key === "ArrowUp" ? -1 : 0;
    if (step && event.altKey) {
      event.preventDefault();
      if (at < this.items.length) void this.reorder(at, at + step);
      return;
    }
    let next: number;
    if (step) next = (at + step + buttons.length) % buttons.length;
    else if (event.key === "Home") next = 0;
    else if (event.key === "End") next = buttons.length - 1;
    else return;
    event.preventDefault();
    this.cursor = next;
    buttons[next]?.focus();
  }

  private pressItem(event: PointerEvent, from: number): void {
    if (event.button !== 0) return;
    const button = event.currentTarget as HTMLElement;
    const startY = event.clientY;
    this.dragged = false;
    const move = (e: PointerEvent): void => {
      if (!this.dragged && Math.abs(e.clientY - startY) < DRAG_AFTER) return;
      if (!this.dragged) button.setPointerCapture(e.pointerId);
      this.dragged = true;
      this.dragging = from;
      this.autoHide.hold("drag", true);
    };
    const up = (e: PointerEvent): void => {
      button.removeEventListener("pointermove", move);
      button.removeEventListener("pointerup", up);
      button.removeEventListener("pointercancel", up);
      this.dragging = null;
      this.autoHide.hold("drag", false);
      if (!this.dragged || e.type === "pointercancel") return;
      const middles = this.buttons()
        .slice(0, this.items.length)
        .map((b) => {
          const box = b.getBoundingClientRect();
          return box.top + box.height / 2;
        });
      void this.reorder(from, dropIndex(middles, e.clientY, from));
    };
    button.addEventListener("pointermove", move);
    button.addEventListener("pointerup", up);
    button.addEventListener("pointercancel", up);
  }

  private place(): { x: number; y: number } {
    return this.moving ?? { x: this.prefs.x ?? START.x, y: this.prefs.y ?? START.y };
  }

  private clamped(x: number, y: number): { x: number; y: number } {
    const box = this.bar.getBoundingClientRect();
    return clampPosition(
      x,
      y,
      { width: box.width, height: box.height },
      { width: window.innerWidth, height: window.innerHeight },
    );
  }

  private pressGrip(event: PointerEvent): void {
    if (event.button !== 0) return;
    event.preventDefault();
    const grip = event.currentTarget as HTMLElement;
    const box = this.bar.getBoundingClientRect();
    const hold = { x: event.clientX - box.left, y: event.clientY - box.top };
    grip.setPointerCapture(event.pointerId);
    this.autoHide.hold("drag", true);
    const move = (e: PointerEvent): void => {
      this.moving = this.clamped(
        (e.clientX - hold.x) / window.innerWidth,
        (e.clientY - hold.y) / window.innerHeight,
      );
    };
    const up = (): void => {
      grip.removeEventListener("pointermove", move);
      grip.removeEventListener("pointerup", up);
      grip.removeEventListener("pointercancel", up);
      this.autoHide.hold("drag", false);
      if (this.moving) this.save(this.moving);
      this.moving = null;
    };
    grip.addEventListener("pointermove", move);
    grip.addEventListener("pointerup", up);
    grip.addEventListener("pointercancel", up);
  }

  private keyGrip(event: KeyboardEvent): void {
    const dx = event.key === "ArrowLeft" ? -NUDGE : event.key === "ArrowRight" ? NUDGE : 0;
    const dy = event.key === "ArrowUp" ? -NUDGE : event.key === "ArrowDown" ? NUDGE : 0;
    if (!dx && !dy) return;
    event.preventDefault();
    const at = this.place();
    this.save(this.clamped(at.x + dx, at.y + dy));
  }

  private name(text: string) {
    return this.prefs.expanded
      ? html`<span class="name" aria-hidden="true">${text}</span>`
      : nothing;
  }

  private glyph(item: DockItem) {
    if (!item.icon) {
      return html`<span class="letter" aria-hidden="true">${item.name.charAt(0).toUpperCase()}</span>`;
    }
    // A mask, so the sprout's one-color icon takes the theme's color. SVG in a mask runs nothing.
    const image = `url("data:image/svg+xml,${encodeURIComponent(item.icon)}")`;
    return html`<span
      class="glyph"
      aria-hidden="true"
      style=${styleMap({ "mask-image": image, "-webkit-mask-image": image })}
    ></span>`;
  }

  private menu(item: DockItem) {
    const { floating, auto_hide, expanded } = this.prefs;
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
      entry(expanded ? "Collapse dock" : "Expand dock", () => this.save({ expanded: !expanded })),
      entry(floating ? "Pin dock" : "Float dock", () => this.save({ floating: !floating })),
      html`<camo-menu-item
        slot="items"
        text="Auto-hide"
        checkable
        ?checked=${floating && auto_hide}
        ?disabled=${!floating}
        @click=${() => this.save({ auto_hide: !auto_hide })}
      ></camo-menu-item>`,
      html`<camo-menu-divider slot="items"></camo-menu-divider>`,
      html`<camo-menu-item
        slot="items"
        text="Uninstall…"
        tone="error"
        @click=${ask("uninstall")}
      ></camo-menu-item>`,
    ];
  }

  private item(item: DockItem, index: number) {
    const badge = this.badges?.get(item.id);
    const name = item.dev ? `${item.name} (Dev)` : item.name;
    return html`<camo-context-menu-area
      @pointerup=${keepMenuOpen}
      @camo-open=${() => this.autoHide.hold("menu", true)}
      @camo-close=${() => this.autoHide.hold("menu", false)}
    >
      <camo-badged-box>
        <button
          type="button"
          data-id=${item.id}
          title=${name}
          aria-label=${name}
          aria-pressed=${item.id === this.focused}
          tabindex=${index === this.cursor ? 0 : -1}
          ?data-dragging=${this.dragging === index}
          @pointerdown=${(e: PointerEvent) => this.pressItem(e, index)}
          @click=${() => {
            if (this.dragged) this.dragged = false;
            else {
              this.cursor = index;
              this.act({ kind: "focus", id: item.id });
            }
          }}
        >
          ${this.glyph(item)}${this.name(item.name)}${item.dev ? html`<span class="dev" aria-hidden="true">Dev</span>` : nothing}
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

  override render() {
    const { floating, expanded } = this.prefs;
    const toggle = expanded ? "Collapse dock" : "Expand dock";
    const at = this.place();
    const edge = edgeFor(at.x);
    const style: Record<string, string> = floating
      ? {
          // A bar widened by expanding it must not leave the window.
          left: `min(${at.x * 100}vw, calc(100vw - ${expanded ? 188 : 60}px))`,
          top: `${at.y * 100}vh`,
          "--away": edge === "left" ? "-12px" : "12px",
        }
      : {};
    return html`<nav
        aria-label="Sprout dock"
        style=${styleMap(style)}
        ?data-hidden=${this.hidden_}
        @pointerenter=${() => this.autoHide.hold("pointer", true)}
        @pointerleave=${() => this.autoHide.hold("pointer", false)}
        @focusin=${() => this.autoHide.hold("focus", true)}
        @focusout=${(e: FocusEvent) => {
          const next = e.relatedTarget as Node | null;
          if (!next || !this.renderRoot.contains(next)) this.autoHide.hold("focus", false);
        }}
      >
        ${
          floating
            ? html`<button
                type="button"
                class="grip"
                aria-label="Move dock (arrow keys)"
                @pointerdown=${this.pressGrip}
                @keydown=${this.keyGrip}
              ></button>`
            : nothing
        }
        <div
          class="tools"
          role="toolbar"
          aria-label="Sprouts"
          aria-orientation="vertical"
          data-region="dock"
          tabindex="-1"
          @keydown=${this.onKey}
          @focus=${() => this.current()?.focus()}
        >
          ${repeat(
            this.items,
            (item) => item.id,
            (item, i) => this.item(item, i),
          )}
          <hr />
          <button
            type="button"
            aria-label="Add Sprout"
            title="Add Sprout"
            tabindex=${this.cursor === this.items.length ? 0 : -1}
            @click=${() => this.act({ kind: "add" })}
          >
            <camo-icon name="add"></camo-icon>${this.name("Add Sprout")}
          </button>
        </div>
        <button
          type="button"
          class="toggle"
          aria-label=${toggle}
          title=${toggle}
          aria-expanded=${expanded}
          @click=${() => this.save({ expanded: !expanded })}
        >
          <camo-icon name=${expanded ? "chevron_left" : "chevron_right"}></camo-icon>
        </button>
      </nav>
      ${
        floating && this.hidden_
          ? html`<div
              class="edge"
              data-edge=${edge}
              @pointerenter=${() => this.autoHide.reveal()}
            ></div>`
          : nothing
      }`;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    "croft-dock": CroftDock;
  }
}
