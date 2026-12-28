// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * H1–H5 (FR-1, ADR-36): Welcome, Set up a field, Add sprouts, Review and install, Open a project.
 * Every step but install can be gone back from. The same flow serves New Field… (from step 2) and
 * installing what was dropped into a field (review only). The field is made when it is needed,
 * so going back never leaves one behind.
 */

import { css, html, LitElement, nothing, type PropertyValues } from "lit";
import { customElement, property, state } from "lit/decorators.js";
import type { Core, FieldDto, FieldSpecDto } from "../core.ts";
import { MODE_CHOICES } from "../field-mode.ts";
import type { FieldFile, Installer, Review } from "../install.ts";
import { escContext, escLeavesPage } from "../page-header/model.ts";
import type { Projects } from "../projects.ts";
import { formatBytes } from "../settings/model.ts";
import { ACCENTS } from "../theme/compact.ts";
import { FIELD_ICONS } from "../title-bar/icons.ts";
import {
  choiceFor,
  defaultParts,
  type FlowStep,
  flowBack,
  memoryMb,
  question,
  resolveParts,
  STEP_NAMES,
} from "./model.ts";
import "../page-header/croft-page-header.ts";
import "./croft-review.ts";

export type FlowMode = "first" | "new" | "install";
type Step = FlowStep;

interface Added {
  readonly review: Review;
  readonly parts: readonly string[];
  readonly agreed: boolean;
}

const BLANK: FieldSpecDto = {
  name: "My field",
  icon: "folder",
  color: "blue",
  purpose: "",
  mode: "project",
  look: {
    skin: "material",
    density: "compact",
    theme: "one-dark",
    keymap: "default",
    accent: "",
    font: "",
  },
};

@customElement("croft-onboarding")
export class CroftOnboarding extends LitElement {
  static override styles = css`
    :host {
      display: block;
      width: min(560px, 100%);
      max-height: 100%;
      overflow: auto;
      box-sizing: border-box;
      padding: 24px;
    }
    h1 {
      margin: 0 0 8px;
      font-size: 20px;
    }
    p {
      margin: 6px 0;
      color: var(--camo-color-on-surface-variant);
    }
    .actions {
      display: flex;
      flex-wrap: wrap;
      gap: 8px;
      margin-top: 24px;
    }
    .end {
      margin-left: auto;
    }
    [data-field-mode] {
      margin-top: 16px;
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
    fieldset {
      display: flex;
      flex-wrap: wrap;
      gap: 6px;
      margin: 16px 0 0;
      padding: 0;
      border: 0;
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
    fieldset input {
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
    ul {
      margin: 12px 0;
      padding: 0;
      list-style: none;
    }
    li {
      display: flex;
      align-items: center;
      gap: 12px;
      padding: 8px 0;
      border-bottom: 1px solid var(--camo-color-outline-variant);
    }
    li > div {
      flex: 1;
    }
    camo-text-field {
      display: block;
      margin-top: 16px;
    }
    .drop {
      margin: 16px 0;
      padding: 24px;
      border: 2px dashed var(--camo-color-outline);
      border-radius: 12px;
      text-align: center;
    }
    p[role="alert"] {
      color: var(--camo-color-error);
    }
  `;

  @property({ attribute: false }) core!: Core;
  @property({ attribute: false }) installer!: Installer;
  @property({ attribute: false }) projects!: Projects;
  @property() mode: FlowMode = "first";
  /** The sprout Back returns to when the flow is left ("Tend"). */
  @property() backTo = "";
  /** The field to install into, in `install` mode. */
  @property({ attribute: false }) field: FieldDto | null = null;
  @state() private step: Step = "welcome";
  @state() private spec: FieldSpecDto = structuredClone(BLANK);
  @state() private added: readonly Added[] = [];
  @state() private at = 0;
  @state() private kit: FieldFile | null = null;
  @state() private error = "";
  /** The signature of a file is being checked. */
  @state() private verifying = false;
  @state() private done: readonly string[] = [];
  private fieldId = "";
  private started = false;

  override willUpdate(): void {
    if (this.started) return;
    this.started = true;
    this.step = this.mode === "first" ? "welcome" : this.mode === "new" ? "field" : "sprouts";
  }

  // WebKit ignores `autofocus` on content added later, so the step's first field is focused here.
  override updated(changed: PropertyValues): void {
    if (!changed.has("step" as keyof CroftOnboarding) || this.step !== "custom") return;
    const name = this.renderRoot.querySelector<HTMLElement & { updateComplete?: Promise<unknown> }>(
      "camo-text-field",
    );
    void name?.updateComplete?.then(() => name.focus());
  }

  private finish(): void {
    this.dispatchEvent(new CustomEvent("croft-onboarding-done", { bubbles: true, composed: true }));
  }

  /** Whether the page header (Back at the top left, Cancel at the top right) frames this step. */
  private get headed(): boolean {
    return this.mode !== "install" && flowBack(this.step, this.mode, this.kit !== null) !== null;
  }

  /** Back goes to the screen before; from the flow's first screen it leaves, like Cancel. */
  private back(): void {
    if (this.step === "review" && this.at > 0) {
      this.at -= 1;
      return;
    }
    const to = flowBack(this.step, this.mode, this.kit !== null);
    if (to === "leave") this.finish();
    else if (to) {
      if (this.step === "sprouts") this.kit = null;
      this.go(to);
    }
  }

  private header() {
    const to = flowBack(this.step, this.mode, this.kit !== null);
    const place = to === "leave" ? this.backTo : (STEP_NAMES[to ?? "welcome"] ?? "");
    return html`<croft-page-header
      place=${place}
      heading=${this.mode === "first" ? "Welcome to Croft" : "New field"}
      @croft-page-back=${() => this.back()}
    >
      ${
        this.mode === "first"
          ? nothing
          : html`<camo-button appearance="ghost" text="Cancel" @click=${() => this.finish()}></camo-button>`
      }
    </croft-page-header>`;
  }

  /** Esc steps back, like Back, unless a field or menu inside has the key (#303). */
  private readonly onKey = (event: KeyboardEvent): void => {
    if (!this.headed || !escLeavesPage(escContext(event))) return;
    event.preventDefault();
    this.back();
  };

  override connectedCallback(): void {
    super.connectedCallback();
    window.addEventListener("keydown", this.onKey);
  }

  override disconnectedCallback(): void {
    window.removeEventListener("keydown", this.onKey);
    super.disconnectedCallback();
  }

  private fail(error: unknown): void {
    this.error = (error as { message?: string }).message ?? String(error);
  }

  /** Files chosen or dropped: sprouts join the list, a field file starts from its kit. */
  async add(paths: readonly string[]): Promise<void> {
    this.error = "";
    for (const path of paths) {
      try {
        const kind = await this.installer.classify(path);
        if (kind === "field" && this.mode !== "install") {
          this.kit = await this.installer.readField(path);
          this.spec = this.kit.spec;
          this.step = "sprouts";
          continue;
        }
        if (kind !== "sprout" && kind !== "dev") {
          this.error = "This isn’t a Croft sprout or field.";
          continue;
        }
        this.verifying = true;
        const review = await this.installer.inspect(path);
        const listed = this.kit?.sprouts.find((s) => s.id === review.id);
        const parts = listed?.parts ? resolveParts(review, listed.parts) : defaultParts(review);
        this.added = [
          ...this.added.filter((a) => a.review.id !== review.id),
          { review, parts, agreed: false },
        ];
        if (this.step === "welcome" || this.step === "field") this.step = "sprouts";
        if (this.mode === "install") {
          this.step = "review";
          this.at = 0;
        }
      } catch (error) {
        this.fail(error);
      } finally {
        this.verifying = false;
      }
    }
  }

  private async browse(): Promise<void> {
    await this.add(await this.installer.pick());
  }

  /** A sprout being written: its folder is run where it is, and reloads when saved. */
  private async browseFolder(): Promise<void> {
    await this.add(await this.installer.pickFolder());
  }

  private async makeField(spec: FieldSpecDto): Promise<string> {
    if (this.mode === "install") return this.field?.id ?? "";
    if (this.fieldId) return this.fieldId;
    const created = await this.core.fieldsCreate(spec);
    await this.core.windowSwitchField(created.id);
    this.fieldId = created.id;
    return created.id;
  }

  /** "Blank", and skipping step 3: the field exists and the welcome tab takes over. */
  private async finishWithoutSprouts(spec: FieldSpecDto): Promise<void> {
    try {
      await this.makeField(spec);
      this.finish();
    } catch (error) {
      this.fail(error);
    }
  }

  private async install(): Promise<void> {
    this.step = "installing";
    this.error = "";
    this.done = [];
    try {
      const field = await this.makeField(this.spec);
      for (const { review, parts, agreed } of this.added) {
        await this.installer.install(field, review, choiceFor(review, parts, agreed));
        this.done = [...this.done, review.id];
      }
    } catch (error) {
      this.fail(error);
      return;
    }
    if (this.mode === "install") this.finish();
    else this.step = "project";
  }

  private button(text: string, run: () => void, kind: "main" | "plain" = "plain", end = false) {
    return html`<camo-button
      class=${end ? "end" : ""}
      appearance=${kind === "main" ? "solid" : "ghost"}
      text=${text}
      @click=${run}
    ></camo-button>`;
  }

  /** "Create your own field" starts unnamed; "My field" is Blank's name. */
  private customise(): void {
    if (this.spec.name === BLANK.name) this.spec = { ...this.spec, name: "" };
    this.go("custom");
  }

  private go(step: Step): void {
    this.error = "";
    this.step = step;
  }

  private welcome() {
    return html`<h1>Welcome to Croft</h1>
      <p>Croft starts empty. Set it up for the work you do.</p>
      <p>Sprouts are plugins: small apps you install into Croft.</p>
      <p>Have a .croft-field file? Drop it here.</p>
      <div class="actions">
        ${this.button("Get started", () => this.go("field"), "main")}
        ${this.button("Open a field file…", () => void this.browse())}
      </div>`;
  }

  private fieldChoice() {
    return html`<h1>Set up a field</h1>
      <p>A field holds the sprouts and the look for one kind of work.</p>
      <camo-list-item
        clickable
        headline="Blank"
        supporting="A field named “My field”. Add sprouts later."
        @click=${() => void this.finishWithoutSprouts(BLANK)}
      ></camo-list-item>
      <camo-list-item
        clickable
        headline="Create your own field"
        supporting="Name it, pick an icon and a color, then add sprouts."
        @click=${() => this.customise()}
      ></camo-list-item>
      ${
        this.headed
          ? nothing
          : html`<div class="actions">
              ${
                this.mode === "first"
                  ? this.button("Back", () => this.go("welcome"))
                  : this.button("Cancel", () => this.finish())
              }
            </div>`
      }`;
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
              : html`<span class="swatch" style="background:${ACCENTS.dark[value]}"></span>`
          }
        </label>`,
      )}
    </fieldset>`;
  }

  private custom() {
    const next = () => {
      if (this.spec.name.trim()) this.go("sprouts");
      else this.error = "Give the field a name.";
    };
    const text = (key: "name" | "purpose") => (e: Event) => {
      this.spec = { ...this.spec, [key]: (e.target as HTMLElement & { value: string }).value };
    };
    return html`<h1>Create your own field</h1>
      <camo-text-field
        label="Name"
        label-placement="above"
        .value=${this.spec.name}
        @input=${text("name")}
        @keydown=${(e: KeyboardEvent) => {
          if (e.key === "Enter") next();
        }}
      ></camo-text-field>
      ${this.choices("icon", FIELD_ICONS)} ${this.choices("color", Object.keys(ACCENTS.dark))}
      <div data-field-mode role="radiogroup" aria-label="Projects">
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
      </div>
      <camo-text-field
        label="What is this field for? (optional)"
        label-placement="above"
        .value=${this.spec.purpose}
        @input=${text("purpose")}
      ></camo-text-field>
      <div class="actions">
        ${this.headed ? nothing : this.button("Back", () => this.go("field"))}
        ${this.button("Next", next, "main", true)}
      </div>`;
  }

  private sprouts() {
    const missing = this.kit?.sprouts.filter((s) => !this.added.some((a) => a.review.id === s.id));
    return html`<h1>${this.mode === "install" ? "Install a sprout" : "Add sprouts"}</h1>
      ${this.kit ? html`<p>“${this.spec.name}” lists these sprouts. Add each one’s file.</p>` : nothing}
      <div class="drop">
        <p>Drop .sprout files here</p>
        ${this.button("Browse…", () => void this.browse())}
        ${this.button("Dev folder…", () => void this.browseFolder())}
        <camo-button appearance="ghost" text="Find sprouts on the website (not yet)" disabled></camo-button>
      </div>
      <ul aria-label="Added sprouts">
        ${this.added.map(
          (a) => html`<li>
            <div>
              <strong>${a.review.name} ${a.review.version}</strong>
              <p>
                ${a.review.trust === "unsigned" ? "Not signed" : a.review.trust === "dev" ? "Dev folder" : "Signed"}
                ${a.review.size ? ` · ${formatBytes(a.review.size)}` : nothing}
                ${memoryMb(a.review, a.parts) === null ? nothing : ` · about ${memoryMb(a.review, a.parts)} MB`}
              </p>
            </div>
            ${this.button("Remove", () => {
              this.added = this.added.filter((x) => x !== a);
            })}
          </li>`,
        )}
        ${missing?.map((s) => html`<li><div>${s.id}<p>Waiting for its file</p></div></li>`)}
      </ul>
      <div class="actions">
        ${
          this.headed
            ? nothing
            : this.mode === "install"
              ? this.button("Cancel", () => this.finish())
              : this.button("Back", () => this.back())
        }
        ${
          this.mode === "install"
            ? nothing
            : this.button(
                "Skip, add sprouts later",
                () => void this.finishWithoutSprouts(this.spec),
                "plain",
                true,
              )
        }
        ${
          this.added.length
            ? this.button(
                "Review",
                () => {
                  this.at = 0;
                  this.go("review");
                },
                "main",
                this.mode === "install",
              )
            : nothing
        }
      </div>`;
  }

  private reviewStep() {
    const current = this.added[this.at];
    if (!current) return this.sprouts();
    const last = this.at === this.added.length - 1;
    const waiting = question(current.review) !== null && !current.agreed;
    return html`<p>Sprout ${this.at + 1} of ${this.added.length}</p>
      <croft-review
        .review=${current.review}
        .parts=${current.parts}
        .agreed=${current.agreed}
        @croft-review-change=${(e: CustomEvent<{ parts: string[]; agreed: boolean }>) => {
          this.added = this.added.map((a) => (a === current ? { ...a, ...e.detail } : a));
        }}
      ></croft-review>
      <div class="actions">
        ${this.headed ? nothing : this.button("Back", () => this.back())}
        <camo-button
          class="end"
          text=${last ? "Install" : "Next"}
          ?disabled=${waiting}
          @click=${() => {
            if (last) void this.install();
            else this.at += 1;
          }}
        ></camo-button>
      </div>`;
  }

  private installing() {
    return html`<h1>Installing</h1>
      <ul aria-label="Progress">
        ${this.added.map(
          (a) => html`<li>
            <div>${a.review.name}</div>
            <span>${this.done.includes(a.review.id) ? "Installed" : this.error ? "Not installed" : "Waiting"}</span>
          </li>`,
        )}
      </ul>
      ${
        this.error
          ? html`<div class="actions">
              ${this.button("Back to review", () => this.go("review"))}
              ${this.button("Close", () => this.finish(), "plain", true)}
            </div>`
          : nothing
      }`;
  }

  private project() {
    return html`<h1>Open a project</h1>
      <p>Installed: ${this.added.map((a) => a.review.name).join(", ")}.</p>
      <p>A project is any folder where a piece of work lives. You can also do this later.</p>
      <div class="actions">
        ${this.button(
          "Open Folder…",
          () => {
            void this.projects.openFolder().then(
              () => this.finish(),
              (error: unknown) => this.fail(error),
            );
          },
          "main",
        )}
        ${this.button("Skip", () => this.finish(), "plain", true)}
      </div>`;
  }

  override render() {
    const steps: Record<Step, () => unknown> = {
      welcome: () => this.welcome(),
      field: () => this.fieldChoice(),
      custom: () => this.custom(),
      sprouts: () => this.sprouts(),
      review: () => this.reviewStep(),
      installing: () => this.installing(),
      project: () => this.project(),
    };
    return html`${this.headed ? this.header() : nothing}${steps[this.step]()}
    ${this.verifying ? html`<p role="status">Verifying…</p>` : nothing}
    ${this.error ? html`<p role="alert">${this.error}</p>` : nothing}`;
  }
}
