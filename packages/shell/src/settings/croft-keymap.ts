// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Settings › Keymap (H25, FR-46, ADR-50): every command with its keys, grouped by source. Click a
 * key cell and press the keys to set one; a collision is shown while recording and the person
 * chooses Replace or Cancel. The core finds conflicts and keeps `keymap.toml`; this only draws.
 */

import { css, html, LitElement, nothing, type PropertyValues } from "lit";
import { customElement, property, state } from "lit/decorators.js";
import type { Conflict, KeyCheck, Keymap, KeymapPage, KeymapRow } from "../keymap.ts";
import { filterRows, groupRows, recordKey, scopeLabel, showKey } from "./keymap-model.ts";

interface Recording {
  readonly command: string;
  readonly title: string;
  readonly scope: string | null;
  readonly check: KeyCheck | null;
}

@customElement("croft-keymap")
export class CroftKeymap extends LitElement {
  static override styles = css`
    :host {
      display: block;
      max-width: 760px;
    }
    .bar {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: 12px;
      margin-bottom: 12px;
    }
    input[type="search"],
    select {
      font: inherit;
      padding: 4px 8px;
      border-radius: 6px;
      border: 1px solid var(--camo-color-outline-variant);
      color: inherit;
      background: var(--camo-color-surface);
    }
    h2 {
      margin: 18px 0 4px;
      font-size: 11px;
      letter-spacing: 0.06em;
      text-transform: uppercase;
      color: var(--camo-color-on-surface-variant);
    }
    table {
      width: 100%;
      border-collapse: collapse;
    }
    td {
      padding: 4px 8px 4px 0;
      vertical-align: top;
      border-bottom: 1px solid var(--camo-color-outline-variant);
    }
    td.keys {
      white-space: nowrap;
    }
    kbd,
    button.key {
      font: inherit;
      padding: 1px 8px;
      border: 1px solid var(--camo-color-outline-variant);
      border-radius: 6px;
      background: var(--camo-color-surface-container);
      color: inherit;
    }
    button.key {
      cursor: pointer;
    }
    button.key[aria-pressed="true"] {
      outline: 2px solid var(--camo-color-primary);
    }
    .changed::after {
      content: " •";
      color: var(--camo-color-primary);
    }
    .scope,
    .missing {
      color: var(--camo-color-on-surface-variant);
      font-size: 12px;
    }
    .conflict,
    [role="alert"] {
      color: var(--camo-color-error);
      font-size: 12px;
    }
    .recording {
      margin: 8px 0;
      padding: 8px 12px;
      border-radius: 8px;
      background: var(--camo-color-surface-container-high);
    }
    button.plain {
      font: inherit;
      border: 0;
      background: transparent;
      color: var(--camo-color-primary);
      cursor: pointer;
      padding: 0 4px;
    }
  `;

  @property({ attribute: false }) keymap!: Keymap;
  @property() field = "";
  @property({ type: Boolean }) mac = false;
  @state() private page: KeymapPage | null = null;
  @state() private query = "";
  @state() private mode: "name" | "key" = "name";
  @state() private recording: Recording | null = null;
  @state() private error = "";

  private readonly onKeyDown = (event: KeyboardEvent): void => {
    const recording = this.recording;
    if (!recording) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.key === "Escape") {
      this.recording = null;
      return;
    }
    const key = recordKey(event, this.mac);
    if (key) void this.consider(recording, key);
  };

  override async connectedCallback(): Promise<void> {
    super.connectedCallback();
    window.addEventListener("keydown", this.onKeyDown, true);
    await this.keymap.watch((field) => {
      if (field === this.field) void this.load();
    });
  }

  override disconnectedCallback(): void {
    window.removeEventListener("keydown", this.onKeyDown, true);
    super.disconnectedCallback();
  }

  override updated(changed: PropertyValues): void {
    if (changed.has("field") || changed.has("keymap")) void this.load();
  }

  private async load(): Promise<void> {
    if (!this.field) return;
    await this.run(async () => {
      this.page = await this.keymap.page(this.field);
    });
  }

  private async run(action: () => Promise<void>): Promise<void> {
    this.error = "";
    try {
      await action();
    } catch (error) {
      this.error = (error as { message?: string }).message ?? String(error);
    }
  }

  /** A key was pressed while recording: look it up, and set it if nothing is in the way. */
  private async consider(recording: Recording, key: string): Promise<void> {
    await this.run(async () => {
      const check = await this.keymap.check(this.field, recording.command, key, recording.scope);
      if (check.reserved) {
        this.recording = { ...recording, check };
        return;
      }
      if (check.conflicts.length) {
        // The scopes meet: the person chooses Replace or Cancel.
        this.recording = { ...recording, check };
        return;
      }
      this.recording = null;
      this.page = await this.keymap.bind(
        this.field,
        recording.command,
        key,
        recording.scope,
        false,
      );
    });
  }

  private async replace(): Promise<void> {
    const recording = this.recording;
    const key = recording?.check?.key;
    if (!recording || !key) return;
    await this.run(async () => {
      this.page = await this.keymap.bind(this.field, recording.command, key, recording.scope, true);
      this.recording = null;
    });
  }

  private conflictLine(conflicts: readonly Conflict[]): string {
    return conflicts
      .map((c) => `${c.source} › ${c.title}${c.when ? `, when ${c.when}` : ""}`)
      .join("; ");
  }

  private recordingPanel() {
    const recording = this.recording;
    if (!recording) return nothing;
    const check = recording.check;
    return html`<div class="recording" role="status">
      Press the keys for “${recording.title}”. Esc cancels.
      ${
        check?.reserved
          ? html`<p role="alert">
              ${showKey(check.key, this.mac)} is kept by the system and can't be set.
            </p>`
          : check?.conflicts.length
            ? html`<p role="alert">
                  ${showKey(check.key, this.mac)} is used by ${this.conflictLine(check.conflicts)}.
                </p>
                <button type="button" class="plain" @click=${() => void this.replace()}>
                  Replace
                </button>
                <button type="button" class="plain" @click=${() => {
                  this.recording = null;
                }}>
                  Cancel
                </button>`
            : nothing
      }
    </div>`;
  }

  private row(row: KeymapRow) {
    const recording = this.recording?.command === row.id;
    return html`<tr>
      <td>
        ${row.title}
        ${row.missing ? html`<div class="missing">Item missing; its key is kept.</div>` : nothing}
      </td>
      <td class="keys">
        ${row.keys.map(
          (k) => html`<span>
            <kbd class=${k.changed ? "changed" : ""}>${showKey(k.key, this.mac)}</kbd>
            <button
              type="button"
              class="plain"
              aria-label=${`Remove ${showKey(k.key, this.mac)} from ${row.title}`}
              @click=${() =>
                void this.run(async () => {
                  this.page = await this.keymap.unbind(this.field, row.id, k.key);
                })}
            >
              ×
            </button>
            <span class="scope">${scopeLabel(k.scope, row.when)}</span>
            ${
              k.conflicts.length
                ? html`<div class="conflict">Also used by ${this.conflictLine(k.conflicts)}</div>`
                : nothing
            }
          </span>`,
        )}
        ${
          row.missing
            ? nothing
            : html`<button
                type="button"
                class="key"
                aria-pressed=${recording ? "true" : "false"}
                aria-label=${`Set a key for ${row.title}`}
                @click=${() => {
                  this.recording = { command: row.id, title: row.title, scope: null, check: null };
                }}
              >
                ${row.keys.length ? "Add key" : "Set key"}
              </button>`
        }
        ${
          row.keys.some((k) => k.changed) || row.keys.length === 0
            ? html`<button
                type="button"
                class="plain"
                aria-label=${`Reset ${row.title}`}
                @click=${() =>
                  void this.run(async () => {
                    this.page = await this.keymap.reset(this.field, row.id, null);
                  })}
              >
                Reset
              </button>`
            : nothing
        }
      </td>
    </tr>`;
  }

  override render() {
    const page = this.page;
    if (!this.field) return html`<p>Make or pick a field first; its keys are kept with it.</p>`;
    if (!page) return html`<p>${this.error || "Reading…"}</p>`;
    const rows = filterRows(page.rows, this.query, this.mode);
    return html`<div class="bar">
        <label>
          Preset
          <select
            @change=${(e: Event) =>
              void this.run(async () => {
                this.page = await this.keymap.setPreset(
                  this.field,
                  (e.target as HTMLSelectElement).value,
                );
              })}
          >
            ${page.presets.map(
              (p) => html`<option value=${p} ?selected=${p === page.preset}>${p}</option>`,
            )}
          </select>
        </label>
        <input
          type="search"
          aria-label=${this.mode === "key" ? "Find by key" : "Search commands"}
          placeholder=${this.mode === "key" ? "Find by key, like mod+alt+p" : "Search commands"}
          .value=${this.query}
          @input=${(e: Event) => {
            this.query = (e.target as HTMLInputElement).value;
          }}
        />
        <label>
          <input
            type="checkbox"
            .checked=${this.mode === "key"}
            @change=${(e: Event) => {
              this.mode = (e.target as HTMLInputElement).checked ? "key" : "name";
            }}
          />
          Find by key
        </label>
        <button type="button" class="plain" @click=${() =>
          void this.run(async () => {
            this.page = await this.keymap.reset(this.field, null, null);
          })}>
          Reset all
        </button>
      </div>
      ${this.error ? html`<p role="alert">${this.error}</p>` : nothing}
      ${this.recordingPanel()}
      ${groupRows(rows).map(
        (group) => html`<h2>${group.source}</h2>
          <table>
            ${group.rows.map((row) => this.row(row))}
          </table>`,
      )}
      ${rows.length ? nothing : html`<p>Nothing matches.</p>`}`;
  }
}
