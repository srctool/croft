// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Settings as a tab in the main area (FR-11, ADR-48): this field's pages and Croft's. Look applies
 * as it is chosen; Storage and Memory show what the core measured.
 */

import { css, html, LitElement, nothing, type PropertyValues } from "lit";
import { customElement, property, state } from "lit/decorators.js";
import type { Agents } from "../agents.ts";
import type { Companions } from "../companions.ts";
import type { Core, FieldDto, LookDto } from "../core.ts";
import type { Keymap } from "../keymap.ts";
import { defaultLook, type IconLook, type Looks } from "../look.ts";
import type { Permissions, PermissionsPage } from "../permissions.ts";
import type { SettingsButton, SettingsButtons, SettingsItem } from "../settings-buttons.ts";
import { ACCENTS, schemeFor } from "../theme/compact.ts";
import type { MemoryReport, Storage, Usage } from "../usage.ts";
import "../page-header/croft-page-header.ts";
import "./croft-agents.ts";
import "./croft-integrations.ts";
import "./croft-keymap.ts";
import {
  filterGroups,
  formatBytes,
  LATER,
  type RunningSprout,
  type SettingsPage,
} from "./model.ts";

@customElement("croft-settings")
export class CroftSettings extends LitElement {
  static override styles = css`
    :host {
      display: flex;
      gap: var(--croft-panel-gap, 6px);
      min-height: 0;
      height: 100%;
    }
    nav {
      flex: none;
      width: 180px;
      overflow: auto;
      padding: 8px;
      border-radius: var(--croft-panel-radius, 10px);
      background: var(--camo-color-surface-container-low);
    }
    h2 {
      margin: 12px 8px 4px;
      font-size: 11px;
      letter-spacing: 0.06em;
      text-transform: uppercase;
      color: var(--camo-color-on-surface-variant);
    }
    nav input {
      box-sizing: border-box;
      width: 100%;
      padding: 6px 8px;
      border: 1px solid var(--camo-color-outline-variant);
      border-radius: 6px;
      font: inherit;
      color: inherit;
      background: var(--camo-color-surface);
    }
    .none {
      margin: 8px;
      font-size: 12px;
      color: var(--camo-color-on-surface-variant);
    }
    nav button {
      display: block;
      width: 100%;
      padding: 6px 10px;
      border: 0;
      border-radius: 6px;
      font: inherit;
      text-align: left;
      color: inherit;
      background: transparent;
      cursor: pointer;
    }
    nav button[aria-current="page"] {
      background: var(--camo-color-secondary-container);
      color: var(--camo-color-on-secondary-container);
    }
    section {
      flex: 1;
      min-width: 0;
      overflow: auto;
      padding: 16px 24px 32px;
      border-radius: var(--croft-panel-radius, 10px);
      background: var(--camo-color-surface);
    }
    header {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 16px;
      max-width: 640px;
    }
    h1 {
      margin: 0;
      font-size: 17px;
    }
    section h2 {
      margin: 20px 0 4px;
    }
    fieldset {
      margin: 20px 0 0;
      padding: 0;
      border: 0;
    }
    legend {
      padding: 0;
      margin-bottom: 8px;
      font-weight: 600;
    }
    label {
      display: inline-flex;
      align-items: center;
      gap: 6px;
      margin: 0 16px 8px 0;
      cursor: pointer;
    }
    input[type="radio"] {
      accent-color: var(--camo-color-primary);
    }
    .swatch {
      width: 16px;
      height: 16px;
      border-radius: 50%;
    }
    camo-text-field {
      display: block;
      max-width: 280px;
      margin-top: 20px;
    }
    table {
      width: 100%;
      max-width: 640px;
      margin-top: 16px;
      border-collapse: collapse;
    }
    th,
    td {
      white-space: nowrap;
      padding: 8px 12px 8px 0;
      text-align: left;
      border-bottom: 1px solid var(--camo-color-outline-variant);
    }
    th {
      font-size: 11px;
      color: var(--camo-color-on-surface-variant);
    }
    p {
      max-width: 640px;
      color: var(--camo-color-on-surface-variant);
    }
    p[role="alert"] {
      color: var(--camo-color-error);
    }
  `;

  @property({ attribute: false }) core!: Core;
  @property({ attribute: false }) looks!: Looks;
  @property({ attribute: false }) iconLook: IconLook = defaultLook;
  @property({ attribute: false }) usage!: Usage;
  @property({ attribute: false }) field: FieldDto | null = null;
  /** Sprouts with a live view; shown on the About page. */
  @property({ type: Number }) liveSprouts = 0;
  /** Whether the status bar is shown. */
  @property({ type: Boolean }) statusBar = true;
  @property() switcher: "button" | "bar" = "button";
  @property({ type: Boolean }) companionNames = false;
  /** Whether Croft starts at login, and whether this computer offers the choice. */
  @property({ type: Boolean }) startAtLogin = false;
  @property({ type: Boolean }) startAtLoginSupported = false;
  @property({ attribute: false }) permissions!: Permissions;
  @property({ attribute: false }) keymap!: Keymap;
  @property({ attribute: false }) agents!: Agents;
  @property({ attribute: false }) companions!: Companions;
  @property({ attribute: false }) settingsButtons!: SettingsButtons;
  /** Counts the `settings.changed` notices of sprouts, so the buttons' status text is read again. */
  @property({ type: Number }) settingsTick = 0;
  /** The sprout Back returns to ("Tend"): the one that was focused when Settings opened. */
  @property() backTo = "";
  @state() private buttons: SettingsButton[] | null = null;
  @state() private settingItems: SettingsItem[] = [];
  @state() private query = "";
  /** Whether keys are shown the Mac way. */
  @property({ type: Boolean }) mac = false;
  /** The project on screen, whose trust and grants Permissions shows. */
  @property({ attribute: false }) project: { id: string; name: string } | null = null;
  @state() private allowed: PermissionsPage | null = null;
  @property() page: SettingsPage = "look";
  @property({ attribute: false }) running: readonly RunningSprout[] = [];
  @property() version = "";
  @state() private storage: Storage | null = null;
  @state() private memory: MemoryReport | null = null;
  @state() private fieldNames = new Map<string, string>();
  @state() private error = "";

  override updated(changed: PropertyValues): void {
    const moved = this.page === "permissions" && (changed.has("field") || changed.has("project"));
    const options =
      this.page === "options" && (changed.has("field") || changed.has("settingsTick"));
    if (changed.has("page") || moved || options) void this.load();
  }

  private async load(): Promise<void> {
    this.error = "";
    try {
      if (this.page === "storage") {
        this.fieldNames = new Map((await this.core.fieldsList()).map((f) => [f.id, f.spec.name]));
        this.storage = await this.usage.storage();
      } else if (this.page === "memory") this.memory = await this.usage.memory();
      else if (this.page === "options" && this.field) {
        this.buttons = await this.settingsButtons.list(this.field.id);
        this.settingItems = await this.settingsButtons.items(this.field.id);
      } else if (this.page === "permissions" && this.field) {
        this.allowed = await this.permissions.page(this.field.id, this.project?.id ?? null);
      }
    } catch (error) {
      this.error = (error as { message?: string }).message ?? String(error);
    }
  }

  private emit(name: string, detail?: unknown): void {
    this.dispatchEvent(new CustomEvent(name, { detail, bubbles: true, composed: true }));
  }

  private async act(run: () => Promise<void>): Promise<void> {
    try {
      await run();
    } catch (error) {
      this.error = (error as { message?: string }).message ?? String(error);
      return;
    }
    await this.load();
  }

  private async setLook(patch: Partial<LookDto>): Promise<void> {
    const field = this.field;
    if (!field) return;
    await this.act(async () => {
      await this.core.fieldsEdit(field.id, { look: { ...field.spec.look, ...patch } });
      this.emit("croft-look-changed");
    });
  }

  private choices(
    legend: string,
    name: "theme" | "density" | "accent",
    options: readonly (readonly [value: string, label: string])[],
  ) {
    const current = this.field?.spec.look[name];
    const accents = ACCENTS[schemeFor(this.field?.spec.look.theme)];
    return html`<fieldset>
      <legend>${legend}</legend>
      ${options.map(
        ([value, label]) => html`<label>
          <input
            type="radio"
            name=${name}
            value=${value}
            .checked=${current === value}
            @change=${() => void this.setLook({ [name]: value })}
          />
          ${
            name === "accent" && value
              ? html`<span class="swatch" style="background:${accents[value]}"></span>`
              : nothing
          }
          ${label}
        </label>`,
      )}
    </fieldset>`;
  }

  private look() {
    if (!this.field) return html`<p>Make or pick a field first; the look belongs to it.</p>`;
    const accents = Object.keys(ACCENTS.dark).map(
      (name) => [name, `${name[0]?.toUpperCase()}${name.slice(1)}`] as const,
    );
    return html`<p>For the field “${this.field.spec.name}”. Changes apply at once.</p>
      ${this.choices("Theme", "theme", [
        ["one-dark", "One Dark"],
        ["one-light", "One Light"],
      ])}
      ${this.choices("Density", "density", [
        ["compact", "Compact"],
        ["comfortable", "Comfortable"],
      ])}
      ${this.choices("Accent", "accent", [["", "The theme’s"], ...accents])}
      <camo-text-field
        label="Interface font"
        label-placement="above"
        placeholder="The system’s"
        supporting-text="The name of a font installed on this computer"
        .value=${this.field.spec.look.font}
        @change=${(e: Event) =>
          void this.setLook({ font: (e.target as HTMLElement & { value: string }).value.trim() })}
      ></camo-text-field>`;
  }

  private iconChoices<K extends keyof IconLook>(
    legend: string,
    key: K,
    options: readonly (readonly [value: IconLook[K], label: string])[],
  ) {
    return html`<fieldset>
      <legend>${legend}</legend>
      ${options.map(
        ([value, label]) => html`<label>
          <input
            type="radio"
            name=${`icon-${key}`}
            value=${value}
            .checked=${this.iconLook[key] === value}
            @change=${() => void this.act(() => this.looks.set({ ...this.iconLook, [key]: value }))}
          />
          ${label}
        </label>`,
      )}
    </fieldset>`;
  }

  private appearancePage() {
    return html`<h2>Icons</h2>
      <p>For every field. Sprouts without color art keep their one-color icon on your accent.</p>
      ${this.iconChoices("Shape", "shape", [
        ["squircle", "Squircle"],
        ["circle", "Circle"],
        ["rounded", "Rounded square"],
      ])}
      ${this.iconChoices("Style", "style", [
        ["color", "Color"],
        ["tinted", "Tinted"],
        ["mono", "One-color"],
      ])}`;
  }

  private storagePage() {
    const storage = this.storage;
    if (!storage) return html`<p>Measuring…</p>`;
    return html`<p>What Croft keeps on this computer. Files inside your projects are never counted.</p>
      ${
        storage.sprouts.length
          ? html`<table aria-label="Sprouts">
              <tr>
                <th>Sprout</th>
                <th>Installed</th>
                <th>Data</th>
                <th>Cache</th>
                <th>Previous version</th>
              </tr>
              ${storage.sprouts.map(
                (s) => html`<tr>
                  <td>${s.name} ${s.version}${s.dev ? " (Dev)" : ""}</td>
                  <td>${s.dev ? "—" : formatBytes(s.files)}</td>
                  <td>${formatBytes(s.data)}</td>
                  <td>
                    ${formatBytes(s.cache)}
                    <camo-button
                      appearance="ghost"
                      text="Clear"
                      aria-label=${`Clear ${s.name}’s cache`}
                      ?disabled=${s.cache === 0}
                      @click=${() => void this.act(() => this.usage.clearCache(s.id))}
                    ></camo-button>
                  </td>
                  <td>
                    ${
                      s.previous_version
                        ? html`${s.previous_version}, ${formatBytes(s.previous)}
                            <camo-button
                              appearance="ghost"
                              text="Remove"
                              aria-label=${`Remove ${s.name} ${s.previous_version}`}
                              @click=${() => void this.act(() => this.usage.removePrevious(s.id))}
                            ></camo-button>`
                        : "—"
                    }
                  </td>
                </tr>`,
              )}
            </table>`
          : html`<p>No sprouts are installed.</p>`
      }
      <table aria-label="Fields and tools">
        <tr>
          <th>Field or tools</th>
          <th>Size</th>
        </tr>
        ${storage.fields.map(
          (f) => html`<tr>
            <td>${this.fieldNames.get(f.id) ?? f.id}</td>
            <td>${formatBytes(f.bytes)}</td>
          </tr>`,
        )}
        <tr>
          <td>Tool cache</td>
          <td>
            ${formatBytes(storage.tool_cache)}
            <camo-button
              appearance="ghost"
              text="Clear"
              aria-label="Clear the tool cache"
              ?disabled=${storage.tool_cache === 0}
              @click=${() => void this.act(() => this.usage.clearTools())}
            ></camo-button>
          </td>
        </tr>
      </table>`;
  }

  private memoryPage() {
    const memory = this.memory;
    if (!memory) return html`<p>Measuring…</p>`;
    return html`<table aria-label="Memory in use">
        <tr>
          <th>Process</th>
          <th>Memory</th>
        </tr>
        <tr>
          <td>Croft</td>
          <td>${memory.croft_mb} MB</td>
        </tr>
        <tr>
          <td>Processes Croft started</td>
          <td>${memory.children_mb} MB</td>
        </tr>
      </table>
      <p>
        ${
          memory.includes_webview
            ? "Resident memory, which counts shared pages too."
            : "The window’s web view runs as system processes that can’t be told apart here, so it isn’t included."
        }
        This computer has ${Math.round(memory.total_mb / 1024)} GB.
      </p>
      <camo-text-field
        label="Live memory budget (MB)"
        label-placement="above"
        type="number"
        supporting-text="Sprouts beyond this are frozen, least recently used first"
        .value=${String(memory.budget_mb)}
        @change=${(e: Event) => {
          const mb = Number((e.target as HTMLElement & { value: string }).value);
          if (Number.isInteger(mb) && mb > 0) void this.act(() => this.usage.setBudget(mb));
        }}
      ></camo-text-field>
      ${
        this.running.length
          ? html`<table aria-label="Sprouts running">
              <tr>
                <th>Sprout</th>
                <th>State</th>
                <th>Memory</th>
                <th></th>
              </tr>
              ${this.running.map(
                (s) => html`<tr>
                  <td>${s.name}</td>
                  <td>${s.state === "frozen" ? "Frozen" : s.alwaysLive ? "Always live" : "Live"}</td>
                  <td>${s.mb} MB</td>
                  <td>
                    <camo-button
                      appearance="ghost"
                      text="Freeze"
                      ?disabled=${s.state === "frozen" || s.alwaysLive === true || s.focused === true}
                      @click=${() => this.emit("croft-sprout-freeze", s.id)}
                    ></camo-button>
                    <camo-button
                      appearance="ghost"
                      text="Stop"
                      ?disabled=${s.focused === true}
                      @click=${() => this.emit("croft-sprout-stop", s.id)}
                    ></camo-button>
                  </td>
                </tr>`,
              )}
            </table>`
          : html`<p>No sprouts are running.</p>`
      }`;
  }

  private permissionsPage() {
    if (!this.field) return html`<p>Make or pick a field first; sprouts are turned on in it.</p>`;
    const page = this.allowed;
    if (!page) return html`<p>Reading…</p>`;
    const project = this.project;
    return html`${
      project && page.trusted !== null
        ? html`<p>
              “${project.name}” is ${page.trusted ? "trusted" : "not trusted"}. Sprouts can run
              programs only in a folder you trust.
            </p>
            <camo-button
              appearance="ghost"
              text=${page.trusted ? "Stop trusting this folder" : "Trust this folder"}
              @click=${() => void this.act(() => this.permissions.trust(project.id, !page.trusted))}
            ></camo-button>`
        : html`<p>Open a project to choose whether to trust its folder.</p>`
    }
    ${
      page.sprouts.length
        ? page.sprouts.map(
            (sprout) => html`<h2>${sprout.name}</h2>
              ${
                sprout.permissions.length
                  ? html`<ul aria-label=${`${sprout.name} may`}>
                      ${sprout.permissions.map((line) => html`<li>${line}</li>`)}
                    </ul>`
                  : html`<p>Nothing outside its own window.</p>`
              }
              ${sprout.grants.map(
                (grant) => html`<p>
                  You always allow: ${grant.words}${grant.here || grant.project === "" ? "" : " (in another project)"}
                  <camo-button
                    appearance="ghost"
                    text="Revoke"
                    aria-label=${`Revoke ${grant.words} for ${sprout.name}`}
                    @click=${() => void this.act(() => this.permissions.revoke(grant))}
                  ></camo-button>
                </p>`,
              )}`,
          )
        : html`<p>No sprouts are on in this field.</p>`
    }`;
  }

  /** Saves one value; a refusal is shown, and the list is read again so the control shows the truth. */
  private async save(item: SettingsItem, value: unknown): Promise<void> {
    if (!this.field) return;
    await this.act(() =>
      this.settingsButtons.set(this.field?.id ?? "", item.sprout, item.key, JSON.stringify(value)),
    );
    await this.load();
  }

  private settingItem(item: SettingsItem) {
    const value: unknown = JSON.parse(item.value);
    const id = `${item.sprout}:${item.key}`;
    if (item.kind === "switch") {
      return html`<p>
        <label
          ><input
            type="checkbox"
            data-setting=${id}
            .checked=${value === true}
            @change=${(e: Event) => void this.save(item, (e.target as HTMLInputElement).checked)}
          />
          ${item.label}</label
        >
      </p>`;
    }
    if (item.kind === "choice") {
      return html`<p>
        <label
          >${item.label}
          <select
            data-setting=${id}
            @change=${(e: Event) => void this.save(item, (e.target as HTMLSelectElement).value)}
          >
            ${item.options.map(
              (o) =>
                html`<option value=${o.value} ?selected=${o.value === value}>${o.label}</option>`,
            )}
          </select></label
        >
      </p>`;
    }
    const number = item.kind === "number";
    return html`<camo-text-field
      data-setting=${id}
      label=${item.label}
      label-placement="above"
      type=${number ? "number" : "text"}
      min=${item.min ?? nothing}
      max=${item.max ?? nothing}
      step=${item.step ?? nothing}
      supporting-text=${item.kind === "path" ? `A ${item.mode ?? "file"} on this computer` : nothing}
      .value=${String(value ?? "")}
      @change=${(e: Event) => {
        const text = (e.target as HTMLElement & { value: string }).value;
        void this.save(item, number ? Number(text) : text);
      }}
    ></camo-text-field>`;
  }

  /** Each sprout's buttons, with the text of the setting a button names beside it (#210). */
  private optionsPage() {
    if (!this.field) return html`<p>Make or pick a field first; sprouts are turned on in it.</p>`;
    const buttons = this.buttons;
    if (!buttons) return html`<p>Reading…</p>`;
    const settings = this.settingItems;
    if (!buttons.length && !settings.length) {
      return html`<p>No sprout in this field has options.</p>`;
    }
    const field = this.field.id;
    const sprouts = [
      ...new Map(
        [...buttons, ...settings].map((x) => [x.sprout, x.sprout_name] as const),
      ).entries(),
    ];
    return html`${sprouts.map(
      ([sprout, name]) => html`<h2>${name}</h2>
        ${settings.filter((i) => i.sprout === sprout).map((i) => this.settingItem(i))}
        ${buttons
          .filter((b) => b.sprout === sprout)
          .map(
            (b) => html`<p>
            <camo-button
              appearance="tonal"
              text=${b.label}
              aria-label=${b.label}
              @click=${() => void this.act(() => this.settingsButtons.press(field, b.command))}
            ></camo-button>
            ${b.status === null ? nothing : html` <span data-status=${b.id}>${b.status}</span>`}
          </p>`,
          )}`,
    )}`;
  }

  private body() {
    if (this.page === "options") return this.optionsPage();
    if (this.page === "look") return this.look();
    if (this.page === "appearance") return this.appearancePage();
    if (this.page === "keymap") {
      return html`<croft-keymap
        .keymap=${this.keymap}
        .mac=${this.mac}
        field=${this.field?.id ?? ""}
      ></croft-keymap>`;
    }
    if (this.page === "agents") {
      return html`<croft-agents
        .agents=${this.agents}
        field=${this.field?.id ?? ""}
      ></croft-agents>`;
    }
    if (this.page === "integrations") {
      return html`<croft-integrations
        .companions=${this.companions}
        field=${this.field?.id ?? ""}
      ></croft-integrations>`;
    }
    if (this.page === "permissions") return this.permissionsPage();
    if (this.page === "storage") return this.storagePage();
    if (this.page === "memory") return this.memoryPage();
    if (this.page === "general") {
      return html`<label>
        <input
          type="checkbox"
          .checked=${this.statusBar}
          @change=${(e: Event) =>
            this.emit("croft-status-bar-changed", (e.target as HTMLInputElement).checked)}
        />
        Show the status bar
      </label>
      <label>
        <input
          type="checkbox"
          .checked=${this.companionNames}
          @change=${(e: Event) =>
            this.emit("croft-companion-names-changed", (e.target as HTMLInputElement).checked)}
        />
        Show companion names
      </label>
      <fieldset>
        <legend>Sprout switcher</legend>
        ${(["button", "bar"] as const).map(
          (kind) => html`<label>
            <input
              type="radio"
              name="switcher"
              .checked=${this.switcher === kind}
              @change=${() => this.emit("croft-switcher-changed", kind)}
            />
            ${kind === "button" ? "Button" : "Bar (floats at the bottom, hides when idle)"}
          </label>`,
        )}
      </fieldset>
      ${
        this.startAtLoginSupported
          ? html`<label>
              <input
                type="checkbox"
                .checked=${this.startAtLogin}
                @change=${(e: Event) =>
                  this.emit("croft-start-at-login-changed", (e.target as HTMLInputElement).checked)}
              />
              Start Croft at login
            </label>`
          : nothing
      }`;
    }
    if (this.page === "about")
      return html`<p>Croft ${this.version}. Apache-2.0.</p>
        <p>${this.liveSprouts} live ${this.liveSprouts === 1 ? "sprout" : "sprouts"}.</p>`;
    // The app puts the Sprouts page here: it has its own data and actions.
    if (this.page === "sprouts") return html`<slot name="sprouts"></slot>`;
    return html`<p>${LATER[this.page]}</p>`;
  }

  override render() {
    const title =
      filterGroups("")
        .flatMap((g) => g.pages)
        .find(([id]) => id === this.page)?.[1] ?? "";
    const groups = filterGroups(this.query);
    return html`<nav aria-label="Settings pages">
        <input
          type="search"
          aria-label="Search settings"
          placeholder="Search settings"
          .value=${this.query}
          @input=${(e: Event) => {
            this.query = (e.target as HTMLInputElement).value;
          }}
          @keydown=${(e: KeyboardEvent) => {
            const first = groups[0]?.pages[0];
            if (e.key === "Enter" && first) this.emit("croft-settings-page", first[0]);
          }}
        />
        ${groups.length === 0 ? html`<p class="none">No page matches.</p>` : nothing}
        ${groups.map(
          (group) => html`<h2>${group.title}</h2>
            ${group.pages.map(
              ([id, label]) => html`<button
                type="button"
                aria-current=${this.page === id ? "page" : "false"}
                @click=${() => this.emit("croft-settings-page", id)}
              >
                ${label}
              </button>`,
            )}`,
        )}
      </nav>
      <section aria-label=${title}>
        <croft-page-header
          place=${this.backTo}
          heading="Settings"
          trail=${title}
          @croft-page-back=${() => this.emit("croft-settings-close")}
        ></croft-page-header>
        ${this.error ? html`<p role="alert">${this.error}</p>` : nothing} ${this.body()}
      </section>`;
  }
}
