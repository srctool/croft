// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The field dialogs: New, Edit, Duplicate, pick for New Window, and the Delete confirmation. */

import { css, html, LitElement, nothing } from "lit";
import { customElement, property, state } from "lit/decorators.js";
import type { FieldDto, FieldSpecDto } from "../core.ts";
import { MODE_CHOICES } from "../field-mode.ts";
import { FIELD_COLORS } from "../theme/compact.ts";
import { FIELD_ICONS } from "./icons.ts";

export type FieldDialogMode = "new" | "edit" | "duplicate" | "newWindow" | "delete";

export interface FieldDialogResult {
  readonly mode: FieldDialogMode;
  readonly spec: FieldSpecDto;
  /** The field picked for "New Window with Field". */
  readonly fieldId: string;
}

const DEFAULT_LOOK = {
  skin: "material",
  density: "compact",
  theme: "one-dark",
  keymap: "default",
  accent: "",
  font: "",
};

const TITLES: Record<FieldDialogMode, [title: string, confirm: string]> = {
  new: ["New field", "Create"],
  edit: ["Edit field", "Save"],
  duplicate: ["Duplicate field", "Duplicate"],
  newWindow: ["New window with field", "Open window"],
  delete: ["Delete field?", "Delete"],
};

@customElement("croft-field-dialog")
export class CroftFieldDialog extends LitElement {
  static override styles = css`
    fieldset {
      border: 0;
      margin: 16px 0 0;
      padding: 0;
      display: flex;
      flex-wrap: wrap;
      gap: 6px;
      max-width: 320px;
    }
    legend {
      padding: 0;
      margin-bottom: 8px;
    }
    fieldset label {
      display: inline-flex;
      align-items: center;
      justify-content: center;
      width: 28px;
      height: 28px;
      border-radius: 6px;
      border: 2px solid transparent;
      cursor: pointer;
    }
    fieldset label:has(input:checked) {
      border-color: var(--camo-color-primary);
    }
    fieldset label:has(input:focus-visible) {
      outline: 3px solid var(--camo-color-primary);
    }
    fieldset input[type="radio"] {
      position: absolute;
      opacity: 0;
      width: 1px;
      height: 1px;
    }
    .swatch {
      width: 16px;
      height: 16px;
      border-radius: 50%;
    }
    p[role="alert"] {
      color: var(--camo-color-error);
    }
    [data-field-mode] label {
      display: grid;
      grid-template-columns: auto 1fr;
      column-gap: 8px;
      align-items: baseline;
      margin-block: 6px;
    }
    [data-field-mode] label span {
      grid-column: 2;
      color: var(--camo-color-on-surface-variant);
      font-size: 0.85em;
    }
  `;

  @property({ attribute: false }) fields: readonly FieldDto[] = [];
  @property({ attribute: false }) error = "";
  @state() private mode: FieldDialogMode | null = null;
  @state() private spec: FieldSpecDto = this.blank();
  @state() private fieldId = "";

  private blank(): FieldSpecDto {
    return {
      name: "",
      icon: "folder",
      color: "blue",
      purpose: "",
      mode: "project",
      look: { ...DEFAULT_LOOK },
    };
  }

  open(mode: FieldDialogMode, field: FieldDto | null): void {
    this.error = "";
    this.mode = mode;
    this.fieldId = field?.id ?? "";
    this.spec = mode === "new" || !field ? this.blank() : structuredClone(field.spec);
    if (mode === "duplicate") this.spec = { ...this.spec, name: `${this.spec.name} copy` };
  }

  close(): void {
    this.mode = null;
  }

  private confirm(): void {
    if (!this.mode) return;
    const detail: FieldDialogResult = { mode: this.mode, spec: this.spec, fieldId: this.fieldId };
    this.dispatchEvent(new CustomEvent("croft-field-submit", { detail }));
  }

  private choices(name: "icon" | "color", values: readonly string[]) {
    return html`<fieldset>
      <legend>${name === "icon" ? "Icon" : "Color"}</legend>
      ${values.map(
        (value) => html`<label title=${value.replace(/_/g, " ")}>
          <input
            type="radio"
            name=${name}
            aria-label=${value.replace(/_/g, " ")}
            .checked=${this.spec[name] === value}
            @change=${() => {
              this.spec = { ...this.spec, [name]: value };
            }}
          />
          ${
            name === "icon"
              ? html`<camo-icon name=${value}></camo-icon>`
              : html`<span class="swatch" style="background:${FIELD_COLORS[value]}"></span>`
          }
        </label>`,
      )}
    </fieldset>`;
  }

  /** Project or general, each with a line saying what it means (field modes). */
  private modeChoice(editing: boolean) {
    return html`<div data-field-mode role="radiogroup" aria-label="Projects">
      <strong>Projects</strong>
      ${MODE_CHOICES.map(
        (choice) => html`<label>
          <input
            type="radio"
            name="field-mode"
            aria-label=${choice.label}
            .checked=${this.spec.mode === choice.id}
            @change=${() => {
              this.spec = { ...this.spec, mode: choice.id };
            }}
          />
          <strong>${choice.label}</strong>
          <span>${choice.about}</span>
        </label>`,
      )}
      ${editing ? html`<p>Projects already open stay as they are when the kind changes.</p>` : nothing}
    </div>`;
  }

  private body(mode: FieldDialogMode) {
    if (mode === "delete") return nothing;
    if (mode === "newWindow") {
      return html`${this.fields.map(
        (field) => html`<camo-list-item
          clickable
          headline=${field.spec.name}
          ?selected=${field.id === this.fieldId}
          @click=${() => {
            this.fieldId = field.id;
          }}
        ></camo-list-item>`,
      )}`;
    }
    return html`<camo-text-field
        label="Name"
        autofocus
        label-placement="above"
        .value=${this.spec.name}
        @input=${(e: Event) => {
          this.spec = { ...this.spec, name: (e.target as HTMLElement & { value: string }).value };
        }}
        @keydown=${(e: KeyboardEvent) => {
          if (e.key === "Enter") this.confirm();
        }}
      ></camo-text-field>
      ${
        mode === "duplicate"
          ? nothing
          : [
              this.choices("icon", FIELD_ICONS),
              this.choices("color", Object.keys(FIELD_COLORS)),
              this.modeChoice(mode === "edit"),
            ]
      }`;
  }

  override render() {
    const mode = this.mode;
    if (!mode) return nothing;
    const [title, confirm] = TITLES[mode];
    return html`<camo-dialog
      open
      title=${title}
      message=${
        mode === "delete"
          ? `“${this.spec.name}” and its settings are removed. This window switches to another field.`
          : ""
      }
      @camo-close=${() => this.close()}
    >
      ${this.body(mode)}
      ${this.error ? html`<p role="alert">${this.error}</p>` : nothing}
      <camo-button slot="dismiss" appearance="ghost" text="Cancel" @click=${() => this.close()}></camo-button>
      <camo-button
        slot="confirm"
        text=${confirm}
        tone=${mode === "delete" ? "error" : "default"}
        @click=${() => this.confirm()}
      ></camo-button>
    </camo-dialog>`;
  }
}
