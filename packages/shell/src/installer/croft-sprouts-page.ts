// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** Settings › Sprouts (H14): what is installed, and what this field has of it. */

import { css, html, LitElement, nothing, type PropertyValues } from "lit";
import { customElement, property, state } from "lit/decorators.js";
import type { SproutRow, Sprouts, SproutsPage } from "../sprouts.ts";
import { signer } from "./model.ts";
import { sproutGlyph } from "./sprout-glyph.ts";

export type SproutsAction =
  | { readonly kind: "install" }
  | { readonly kind: "installFolder" }
  | { readonly kind: "configure" | "off" | "reload"; readonly id: string }
  | {
      readonly kind: "uninstall";
      readonly id: string;
      readonly name: string;
      readonly dev: boolean;
    };

@customElement("croft-sprouts-page")
export class CroftSproutsPage extends LitElement {
  static override styles = css`
    :host {
      display: block;
    }
    .top {
      display: flex;
      flex-wrap: wrap;
      gap: 8px;
      margin-bottom: 12px;
    }
    h3 {
      margin: 20px 0 4px;
      font-size: 13px;
    }
    ul {
      margin: 0;
      padding: 0;
      list-style: none;
    }
    li {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: 12px;
      padding: 8px 0;
      border-bottom: 1px solid var(--camo-color-outline-variant);
    }
    li > div {
      flex: 1;
      min-width: 180px;
    }
    p {
      margin: 2px 0;
      color: var(--camo-color-on-surface-variant);
    }
    .glyph,
    .letter {
      flex: none;
      width: 20px;
      height: 20px;
    }
    .glyph {
      background: currentColor;
      mask: center / contain no-repeat;
    }
    .letter {
      display: grid;
      place-items: center;
      font-weight: 600;
    }
    label {
      display: flex;
      align-items: center;
      gap: 6px;
    }
    input {
      accent-color: var(--camo-color-primary);
    }
    .skeleton {
      height: 36px;
      margin: 8px 0;
      border-radius: 6px;
      background: var(--camo-color-surface-container);
    }
    p[role="alert"] {
      color: var(--camo-color-error);
    }
  `;

  @property({ attribute: false }) sprouts!: Sprouts;
  @property() field = "";
  /** Bumped when sprouts change, to read the page again. */
  @property({ type: Number }) revision = 0;
  /** What each live sprout is expected to use, by id. */
  @property({ attribute: false }) memory: ReadonlyMap<string, number> = new Map();
  @state() private data: SproutsPage | null = null;
  @state() private error = "";

  override willUpdate(changed: PropertyValues<this>): void {
    if (changed.has("field") || changed.has("revision")) void this.load();
  }

  private async load(): Promise<void> {
    const field = this.field;
    if (!field) return;
    try {
      const data = await this.sprouts.page(field);
      if (field !== this.field) return;
      this.data = data;
      this.error = "";
    } catch (error) {
      this.error = (error as { message?: string }).message ?? String(error);
    }
  }

  private act(action: SproutsAction): void {
    this.dispatchEvent(
      new CustomEvent("croft-sprouts-action", { detail: action, bubbles: true, composed: true }),
    );
  }

  private button(text: string, label: string, run: () => void) {
    return html`<camo-button appearance="ghost" text=${text} aria-label=${label} @click=${run}></camo-button>`;
  }

  private row(sprout: SproutRow, on: boolean) {
    const live = this.memory.get(sprout.id);
    return html`<li data-id=${sprout.id}>
      ${sproutGlyph(sprout.name, sprout.icon)}
      <div>
        <strong>${sprout.name}</strong> ${sprout.version}
        <p>${signer(sprout)}</p>
        <p>
          ${
            on
              ? `${sprout.parts.length ? `Parts: ${sprout.parts.join(", ")}` : "No parts to choose"} · ${
                  live === undefined ? "Not running" : `Running, about ${live} MB`
                }`
              : sprout.elsewhere.length
                ? `On in ${sprout.elsewhere.join(", ")}`
                : "Not on in any field"
          }
        </p>
      </div>
      <label>
        <input
          type="checkbox"
          role="switch"
          aria-label=${`${sprout.name} on in this field`}
          .checked=${on}
          @click=${(e: Event) => {
            // The switch moves when the field has changed, not before.
            e.preventDefault();
            this.act({ kind: on ? "off" : "configure", id: sprout.id });
          }}
        />
        On
      </label>
      ${on ? this.button("Configure", `Configure ${sprout.name}`, () => this.act({ kind: "configure", id: sprout.id })) : nothing}
      ${
        on && sprout.dev
          ? this.button("Reload", `Reload ${sprout.name}`, () =>
              this.act({ kind: "reload", id: sprout.id }),
            )
          : nothing
      }
      ${this.button(
        sprout.dev ? "Remove from Croft" : "Uninstall",
        sprout.dev ? `Remove ${sprout.name} from Croft` : `Uninstall ${sprout.name}`,
        () => this.act({ kind: "uninstall", id: sprout.id, name: sprout.name, dev: sprout.dev }),
      )}
    </li>`;
  }

  private lists(data: SproutsPage) {
    return html`${
      data.here.length
        ? html`<ul aria-label="Sprouts in this field">
            ${data.here.map((s) => this.row(s, true))}
          </ul>`
        : html`<p>No sprouts in this field.</p>
            <camo-button text="Add" @click=${() => this.act({ kind: "install" })}></camo-button>`
    }
    ${
      data.others.length
        ? html`<h3>Not on in this field</h3>
            <ul aria-label="Sprouts not on in this field">
              ${data.others.map((s) => this.row(s, false))}
            </ul>`
        : nothing
    }`;
  }

  override render() {
    return html`<div class="top">
        <camo-button text="Install from file…" @click=${() => this.act({ kind: "install" })}></camo-button>
        <camo-button text="Add a dev folder…" @click=${() => this.act({ kind: "installFolder" })}></camo-button>
        <camo-button appearance="ghost" text="Find on the website (not yet)" disabled></camo-button>
        <camo-button appearance="ghost" text="Check for updates (not yet)" disabled></camo-button>
      </div>
      ${this.error ? html`<p role="alert">${this.error}</p>` : nothing}
      ${
        this.data
          ? this.lists(this.data)
          : this.error
            ? nothing
            : html`<div role="status" aria-label="Reading sprouts">
                <div class="skeleton"></div>
                <div class="skeleton"></div>
              </div>`
      }`;
  }
}
