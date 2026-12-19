// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * H10, the field menu: switch, New, New Window with Field, Duplicate, Edit, Export, Import, Delete.
 * Its button works like a browser's profile button: a circle in the field's color with its icon, and
 * the names in the menu.
 */

import { css, html, LitElement } from "lit";
import { customElement, property, query } from "lit/decorators.js";
import { styleMap } from "lit/directives/style-map.js";
import type { FieldDto } from "../core.ts";
import { ACCENTS, schemeFor } from "../theme/compact.ts";

export type FieldAction =
  | { readonly kind: "switch"; readonly id: string }
  | { readonly kind: "new" | "newWindow" | "duplicate" | "edit" | "delete" };

@customElement("croft-field-menu")
export class CroftFieldMenu extends LitElement {
  static override styles = css`
    :host {
      display: inline-flex;
    }
    .avatar {
      display: grid;
      place-items: center;
      width: 26px;
      height: 26px;
      border-radius: 50%;
    }
  `;

  @property({ attribute: false }) fields: readonly FieldDto[] = [];
  @property({ attribute: false }) current: FieldDto | null = null;
  @property({ attribute: false }) windowLabel = "main";

  @query("camo-menu") private menu!: HTMLElement & {
    open: boolean;
    show(): Promise<void>;
    hide(): void;
  };
  @query("camo-icon-button") anchor!: HTMLElement;

  show(): void {
    void this.menu.show();
  }

  /**
   * Call before opening a dialog. `camo-menu` learns it closed only from the popover's `toggle`
   * event, which WebKit drops when a modal dialog opens in the same turn: the menu then stays
   * marked open and its button stops working.
   */
  close(): void {
    if (!this.menu.open) return;
    this.menu.hide();
    this.menu.open = false;
  }

  private act(action: FieldAction): void {
    this.dispatchEvent(new CustomEvent("croft-field-action", { detail: action }));
  }

  private elsewhere(field: FieldDto): boolean {
    return field.open_in.some((label) => label !== this.windowLabel);
  }

  /** Field colors in the hues that stay visible on this window's theme. */
  private tint(color: string | undefined): string {
    return ACCENTS[schemeFor(this.current?.spec.look.theme)][color ?? "gray"] ?? "";
  }

  override render() {
    const current = this.current;
    // Deleting the shown field switches this window to another one first, so one must exist,
    // and no other window may be showing it.
    const canDelete = current !== null && this.fields.length > 1 && !this.elsewhere(current);
    const label = current ? `Field: ${current.spec.name}` : "No field";
    return html`<camo-menu>
      <!-- The role and name are repeated as attributes: the menu puts aria-expanded on this
           element, and tools that can't read ElementInternals would see it on nothing. -->
      <camo-icon-button
        slot="anchor"
        role="button"
        aria-label=${label}
        label=${label}
        title=${label}
      >
        <span class="avatar" style=${styleMap({ background: this.tint(current?.spec.color) })}>
          <camo-icon
            name=${current?.spec.icon ?? "folder"}
            tint="var(--camo-color-surface)"
          ></camo-icon>
        </span>
      </camo-icon-button>
      ${this.fields.map(
        (field) => html`<camo-menu-item
          text=${field.spec.name}
          trailing-text=${this.elsewhere(field) ? "Open in another window" : ""}
          checkable
          ?checked=${field.id === current?.id}
          @click=${() => this.act({ kind: "switch", id: field.id })}
        >
          <camo-icon
            slot="leading-icon"
            name=${field.spec.icon}
            tint=${this.tint(field.spec.color)}
          ></camo-icon>
        </camo-menu-item>`,
      )}
      <camo-menu-divider></camo-menu-divider>
      <camo-menu-item text="New Field…" @click=${() => this.act({ kind: "new" })}></camo-menu-item>
      <camo-menu-item
        text="New Window with Field…"
        ?disabled=${current === null}
        @click=${() => this.act({ kind: "newWindow" })}
      ></camo-menu-item>
      <camo-menu-item
        text="Duplicate"
        ?disabled=${current === null}
        @click=${() => this.act({ kind: "duplicate" })}
      ></camo-menu-item>
      <camo-menu-item
        text="Edit…"
        ?disabled=${current === null}
        @click=${() => this.act({ kind: "edit" })}
      ></camo-menu-item>
      <camo-menu-item text="Export…" trailing-text="Not yet" disabled></camo-menu-item>
      <camo-menu-item text="Import a .croft-field…" trailing-text="Not yet" disabled></camo-menu-item>
      <camo-menu-divider></camo-menu-divider>
      <camo-menu-item
        text="Delete…"
        tone="error"
        ?disabled=${!canDelete}
        @click=${() => this.act({ kind: "delete" })}
      ></camo-menu-item>
    </camo-menu>`;
  }
}
