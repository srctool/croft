// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Configure parts (H16, FR-23): the parts a field has on, with their memory and what they would
 * newly be allowed to do, before anything is applied. Turning a sprout on in a field uses the
 * same dialog, so nothing is allowed without being shown.
 */

import { css, html, LitElement, nothing } from "lit";
import { customElement, property, state } from "lit/decorators.js";
import { defaultParts, locked, memoryMb, resolveParts } from "../onboarding/model.ts";
import type { SproutParts, Sprouts } from "../sprouts.ts";
import { asked } from "./model.ts";

@customElement("croft-configure")
export class CroftConfigure extends LitElement {
  static override styles = css`
    h3 {
      margin: 12px 0 4px;
      font-size: 13px;
    }
    p {
      margin: 4px 0;
    }
    label {
      display: flex;
      align-items: center;
      gap: 8px;
      padding: 4px 0;
    }
    input {
      accent-color: var(--camo-color-primary);
    }
    ul {
      margin: 0;
      padding-left: 18px;
    }
    strong {
      color: var(--camo-color-warning);
    }
    p[role="alert"] {
      color: var(--camo-color-error);
    }
  `;

  @property({ attribute: false }) sprouts!: Sprouts;
  @property() field = "";
  @property() sprout = "";
  @state() private found: SproutParts | null = null;
  @state() private on: readonly string[] = [];
  @state() private error = "";

  override connectedCallback(): void {
    super.connectedCallback();
    void this.load();
  }

  private async load(): Promise<void> {
    await this.updateComplete;
    try {
      const found = await this.sprouts.parts(this.field, this.sprout);
      this.on = found.on ?? defaultParts(found);
      this.found = found;
    } catch (error) {
      this.error = (error as { message?: string }).message ?? String(error);
    }
  }

  private close(): void {
    this.dispatchEvent(new CustomEvent("croft-configure-close"));
  }

  private async apply(): Promise<void> {
    try {
      await this.sprouts.setParts(this.field, this.sprout, this.on);
      this.close();
    } catch (error) {
      this.error = (error as { message?: string }).message ?? String(error);
    }
  }

  private body(found: SproutParts) {
    const lines = asked(found.parts, found.on ?? [], this.on);
    const memory = memoryMb(found, this.on);
    return html`${
      found.parts.length
        ? found.parts.map(
            (part) => html`<label>
              <input
                type="checkbox"
                .checked=${this.on.includes(part.id)}
                ?disabled=${locked(found, this.on, part.id)}
                @change=${(e: Event) => {
                  const wanted = (e.target as HTMLInputElement).checked
                    ? [...this.on, part.id]
                    : this.on.filter((p) => p !== part.id);
                  this.on = resolveParts(found, wanted);
                }}
              />
              ${part.title}${part.required ? " (always)" : ""}${
                part.supported ? "" : " (not on this system)"
              }${part.memory_mb === null ? "" : ` · about ${part.memory_mb} MB`}
            </label>`,
          )
        : html`<p>This sprout has no parts to choose.</p>`
    }
    <h3>It will be able to</h3>
    ${
      lines.length
        ? html`<ul aria-label="Permissions">
            ${lines.map((line) => html`<li>${line.text}${line.added ? html` <strong>New</strong>` : nothing}</li>`)}
          </ul>`
        : html`<p>Nothing outside its own window.</p>`
    }
    ${memory === null ? nothing : html`<p>Uses about ${memory} MB while open.</p>`}`;
  }

  override render() {
    const found = this.found;
    const title = !found
      ? "Configure parts"
      : found.on
        ? `Parts of ${found.name}`
        : `Turn on ${found.name}`;
    return html`<camo-dialog open title=${title} message="For this field only." @camo-close=${() => this.close()}>
      ${found ? this.body(found) : this.error ? nothing : html`<p role="status">Reading…</p>`}
      ${this.error ? html`<p role="alert">${this.error}</p>` : nothing}
      <camo-button slot="dismiss" appearance="ghost" text="Cancel" @click=${() => this.close()}></camo-button>
      <camo-button
        slot="confirm"
        text=${found && !found.on ? "Turn on" : "Apply"}
        ?disabled=${!found}
        @click=${() => void this.apply()}
      ></camo-button>
    </camo-dialog>`;
  }
}
