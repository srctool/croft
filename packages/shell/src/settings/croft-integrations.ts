// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Settings › Integrations (H30, ADR-53): one row for each pair of sprouts that are joined by an
 * interface and are both on in this field. A row turns the integration off here without
 * uninstalling anything; the provider then treats that partner as absent. With nothing to join
 * there are no rows, so the page says so rather than listing sprouts that aren't there.
 */

import { css, html, LitElement, nothing, type PropertyValues } from "lit";
import { customElement, property, state } from "lit/decorators.js";
import type { Companions, Integration } from "../companions.ts";

@customElement("croft-integrations")
export class CroftIntegrations extends LitElement {
  static override styles = css`
    :host {
      display: block;
      max-width: 640px;
    }
    h3 {
      margin: 16px 0 4px;
      font: inherit;
      font-weight: 600;
    }
    label {
      display: flex;
      align-items: baseline;
      gap: 8px;
      padding: 4px 0;
    }
    small {
      color: var(--camo-color-on-surface-variant);
    }
  `;

  @property({ attribute: false }) companions!: Companions;
  @property() field = "";
  @state() private rows: Integration[] = [];
  @state() private loaded = false;

  protected override willUpdate(changed: PropertyValues<this>): void {
    if (changed.has("field") || changed.has("companions")) void this.load();
  }

  private async load(): Promise<void> {
    if (!this.field || !this.companions) return;
    this.rows = await this.companions.integrations(this.field);
    this.loaded = true;
  }

  private async toggle(row: Integration, on: boolean): Promise<void> {
    await this.companions.setIntegration(this.field, row.provider, row.partner, on);
    await this.load();
    this.dispatchEvent(
      new CustomEvent("croft-integrations-changed", { bubbles: true, composed: true }),
    );
  }

  override render() {
    if (!this.loaded) return nothing;
    if (!this.rows.length) {
      return html`<p>
        No sprouts in this field work together yet. When one provides what another uses, it
        appears here.
      </p>`;
    }
    const providers = [...new Set(this.rows.map((r) => r.provider))];
    return html`${providers.map((provider) => {
      const rows = this.rows.filter((r) => r.provider === provider);
      return html`<h3>${rows[0]?.provider_name}</h3>
        ${rows.map(
          (row) => html`<label>
            <input
              type="checkbox"
              .checked=${row.on}
              @change=${(e: Event) => void this.toggle(row, (e.target as HTMLInputElement).checked)}
            />
            <span>With ${row.partner_name} <small>(${row.interface})</small></span>
          </label>`,
        )}`;
    })}`;
  }
}
