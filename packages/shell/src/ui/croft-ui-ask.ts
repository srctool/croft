// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * What a sprout asks the host to draw and wait on (`ui.quickPick`, `ui.input`, `ui.confirm`,
 * `ui.resourceMenu`), in Croft's look. Closing it any other way is a dismissal.
 */

import { css, html, LitElement, nothing } from "lit";
import { customElement, property, state } from "lit/decorators.js";
import type { UiAsk } from "../ui.ts";

interface Pick {
  readonly id: string;
  readonly label: string;
  readonly description?: string;
}

interface MenuItem extends Pick {
  readonly disabled?: boolean;
}

/** The standard section of the resource menu, the same in every sprout (ADR-67). */
export const STANDARD_ITEMS = [
  { id: "reveal", label: "Reveal in file manager" },
  { id: "copyPath", label: "Copy path" },
] as const;

@customElement("croft-ui-ask")
export class CroftUiAsk extends LitElement {
  static override styles = css`
    .menu {
      position: fixed;
      z-index: 1000;
      min-width: 200px;
      padding: 4px;
      border-radius: 8px;
      background: var(--camo-color-surface-container-high, Canvas);
      color: var(--camo-color-on-surface, CanvasText);
      box-shadow: 0 6px 24px rgb(0 0 0 / 0.3);
    }
    .menu button,
    .list button {
      display: block;
      width: 100%;
      padding: 6px 10px;
      border: 0;
      border-radius: 4px;
      font: inherit;
      text-align: left;
      color: inherit;
      background: transparent;
      cursor: pointer;
    }
    .menu button:hover:not(:disabled),
    .list button:hover,
    .list button[aria-pressed="true"] {
      background: color-mix(in srgb, var(--camo-color-on-surface) 10%, transparent);
    }
    .menu button:disabled {
      opacity: 0.5;
      cursor: default;
    }
    hr {
      margin: 4px 0;
      border: 0;
      border-top: 1px solid var(--camo-color-outline-variant);
    }
    small {
      display: block;
      opacity: 0.7;
    }
    input {
      width: 100%;
      box-sizing: border-box;
      padding: 6px 8px;
      font: inherit;
    }
  `;

  @property({ attribute: false }) ask!: UiAsk;
  @state() private chosen: readonly string[] = [];
  @state() private typed = "";

  override willUpdate(changed: Map<string, unknown>): void {
    if (changed.has("ask")) {
      this.chosen = [];
      this.typed = typeof this.ask.params.value === "string" ? this.ask.params.value : "";
    }
  }

  private answer(answer: unknown): void {
    this.dispatchEvent(new CustomEvent("croft-ui-answer", { detail: { id: this.ask.id, answer } }));
  }

  private get text(): (key: string) => string {
    return (key) => {
      const value = this.ask.params[key];
      return typeof value === "string" ? value : "";
    };
  }

  private button(slot: "confirm" | "dismiss", label: string, run: () => void, filled = false) {
    return html`<camo-button
      slot=${slot}
      appearance=${filled ? "filled" : "ghost"}
      text=${label}
      @click=${run}
    ></camo-button>`;
  }

  private pick() {
    const items = (this.ask.params.items as Pick[] | undefined) ?? [];
    const multiple = this.ask.params.multiple === true;
    const toggle = (id: string) => {
      if (!multiple) return this.answer({ ids: [id] });
      this.chosen = this.chosen.includes(id)
        ? this.chosen.filter((c) => c !== id)
        : [...this.chosen, id];
    };
    return html`<camo-dialog open title=${this.text("placeholder") || "Choose"} @camo-close=${() => this.answer(null)}>
      <div class="list">
        ${items.map(
          (
            item,
          ) => html`<button type="button" aria-pressed=${this.chosen.includes(item.id)} @click=${() => toggle(item.id)}>
            ${item.label}${item.description ? html`<small>${item.description}</small>` : nothing}
          </button>`,
        )}
      </div>
      ${this.button("dismiss", "Cancel", () => this.answer(null))}
      ${multiple ? this.button("confirm", "OK", () => this.answer({ ids: this.chosen }), true) : nothing}
    </camo-dialog>`;
  }

  private input() {
    const password = this.ask.params.password === true;
    const send = () => this.answer({ value: this.typed });
    return html`<camo-dialog open title=${this.text("prompt")} @camo-close=${() => this.answer(null)}>
      <input
        autofocus
        type=${password ? "password" : "text"}
        placeholder=${this.text("placeholder")}
        .value=${this.typed}
        @input=${(e: Event) => {
          this.typed = (e.target as HTMLInputElement).value;
        }}
        @keydown=${(e: KeyboardEvent) => {
          if (e.key === "Enter") send();
        }}
      />
      ${this.button("dismiss", "Cancel", () => this.answer(null))}
      ${this.button("confirm", "OK", send, true)}
    </camo-dialog>`;
  }

  private confirm() {
    const label = this.text("confirmLabel") || "OK";
    return html`<camo-dialog
      open
      title=${this.text("title") || "Confirm"}
      message=${this.text("message")}
      @camo-close=${() => this.answer({ confirmed: false })}
    >
      ${this.button("dismiss", "Cancel", () => this.answer({ confirmed: false }))}
      ${this.button("confirm", label, () => this.answer({ confirmed: true }), true)}
    </camo-dialog>`;
  }

  private menu() {
    const at = (this.ask.params.at as { x: number; y: number } | undefined) ?? { x: 0, y: 0 };
    const items = (this.ask.params.items as MenuItem[] | undefined) ?? [];
    return html`<div
      class="menu"
      role="menu"
      style=${`left:${at.x}px;top:${at.y}px`}
      @keydown=${(e: KeyboardEvent) => {
        if (e.key === "Escape") this.answer(null);
      }}
    >
      ${items.map(
        (
          item,
        ) => html`<button type="button" role="menuitem" ?disabled=${item.disabled} @click=${() => this.answer({ chosen: item.id })}>
          ${item.label}
        </button>`,
      )}
      ${items.length > 0 ? html`<hr />` : nothing}
      ${STANDARD_ITEMS.map(
        (
          item,
        ) => html`<button type="button" role="menuitem" @click=${() => this.answer({ standard: item.id })}>
          ${item.label}
        </button>`,
      )}
    </div>`;
  }

  override render() {
    switch (this.ask.kind) {
      case "quickPick":
        return this.pick();
      case "input":
        return this.input();
      case "confirm":
        return this.confirm();
      case "resourceMenu":
        // A click anywhere else dismisses it.
        return html`<div
            style="position:fixed;inset:0;z-index:999"
            @pointerdown=${() => this.answer(null)}
            @contextmenu=${(e: Event) => {
              e.preventDefault();
              this.answer(null);
            }}
          ></div>
          ${this.menu()}`;
      default:
        return nothing;
    }
  }
}

declare global {
  interface HTMLElementTagNameMap {
    "croft-ui-ask": CroftUiAsk;
  }
}
