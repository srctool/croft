// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** One sprout's review: signer, parts, and the permissions of the chosen parts only. */

import { css, html, LitElement, nothing } from "lit";
import { customElement, property } from "lit/decorators.js";
import type { Review } from "../install.ts";
import { publisher } from "../installer/model.ts";
import { sproutGlyph } from "../installer/sprout-glyph.ts";
import { formatBytes } from "../settings/model.ts";
import { locked, memoryMb, permissions, question, resolveParts, SIGNATURE } from "./model.ts";

@customElement("croft-review")
export class CroftReview extends LitElement {
  static override styles = css`
    :host {
      display: block;
    }
    h2 {
      display: flex;
      align-items: center;
      gap: 8px;
      margin: 0 0 4px;
      font-size: 15px;
    }
    .glyph,
    .letter {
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
    }
    h3 {
      margin: 16px 0 6px;
      font-size: 13px;
    }
    p {
      margin: 4px 0;
      color: var(--camo-color-on-surface-variant);
    }
    .warn {
      color: var(--camo-color-warning);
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
    code {
      overflow-wrap: anywhere;
    }
  `;

  @property({ attribute: false }) review!: Review;
  @property({ attribute: false }) parts: readonly string[] = [];
  @property({ type: Boolean }) agreed = false;

  private change(parts: readonly string[], agreed: boolean): void {
    this.dispatchEvent(new CustomEvent("croft-review-change", { detail: { parts, agreed } }));
  }

  private toggle(id: string, on: boolean): void {
    const wanted = on ? [...this.parts, id] : this.parts.filter((p) => p !== id);
    this.change(resolveParts(this.review, wanted), this.agreed);
  }

  override render() {
    const review = this.review;
    const memory = memoryMb(review, this.parts);
    const asks = permissions(review, this.parts);
    const ask = question(review);
    return html`<h2>${sproutGlyph(review.name, review.icon)} ${review.name} ${review.version}</h2>
      <p>
        By ${publisher(review.id)} · ${review.id}${
          review.size ? ` · ${formatBytes(review.size)}` : nothing
        }
      </p>
      <p class=${review.trust === "unsigned" || review.trust === "changed" ? "warn" : ""}>
        ${SIGNATURE[review.trust]}
      </p>
      ${review.key ? html`<p>Key <code>${review.key}</code></p>` : nothing}
      ${review.change === "update" ? html`<p>Updates ${review.from}.</p>` : nothing}
      ${review.warnings.map((w) => html`<p class="warn">${w}</p>`)}
      <h3>Parts</h3>
      ${review.parts.map(
        (part) => html`<label>
          <input
            type="checkbox"
            .checked=${this.parts.includes(part.id)}
            ?disabled=${locked(review, this.parts, part.id)}
            @change=${(e: Event) => this.toggle(part.id, (e.target as HTMLInputElement).checked)}
          />
          ${part.title}${part.required ? " (always)" : ""}${
            part.supported ? "" : " (not on this system)"
          }
        </label>`,
      )}
      <h3>It will be able to</h3>
      ${
        asks.length
          ? html`<ul aria-label="Permissions">
              ${asks.map((line) => html`<li>${line}</li>`)}
            </ul>`
          : html`<p>Nothing outside its own window.</p>`
      }
      ${memory === null ? nothing : html`<p>Uses about ${memory} MB while open.</p>`}
      ${
        ask
          ? html`<label class="warn">
              <input
                type="checkbox"
                .checked=${this.agreed}
                @change=${(e: Event) =>
                  this.change(this.parts, (e.target as HTMLInputElement).checked)}
              />
              ${ask}
            </label>`
          : nothing
      }`;
  }
}
