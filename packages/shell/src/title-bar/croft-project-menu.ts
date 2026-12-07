// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** H11, the project menu and `mod+P` quick switch: find, open and recent projects, and actions. */

import { css, html, LitElement, nothing } from "lit";
import { customElement, property, query, state } from "lit/decorators.js";
import type { ProjectsState } from "../projects.ts";
import { matchProjects, mostUrgent, STATUS_LABEL } from "./model.ts";

export type ProjectAction =
  | { readonly kind: "activate" | "close" | "move" | "reveal"; readonly id: string }
  | { readonly kind: "open"; readonly path?: string };

@customElement("croft-project-menu")
export class CroftProjectMenu extends LitElement {
  static override styles = css`
    [popover] {
      position: fixed;
      inset: 40px auto auto 50%;
      translate: -50% 0;
      margin: 0;
      width: min(420px, 90vw);
      max-height: calc(100vh - 56px);
      overflow: auto;
      padding: 10px;
      border: 1px solid var(--camo-color-outline);
      border-radius: 12px;
      background: var(--camo-color-surface-container-high);
      color: var(--camo-color-on-surface);
      /* 32 px rows in menus and pickers (ADR-37). */
      --camo-list-item-min-height-one-line: 32px;
      --camo-list-item-min-height-two-lines: 44px;
    }
    camo-search-field {
      display: block;
      width: 100%;
    }
    h2 {
      margin: 14px 12px 6px;
      font-size: 11px;
      font-weight: 500;
      color: var(--camo-color-on-surface-variant);
    }
    p {
      margin: 8px;
    }
  `;

  @property({ attribute: false }) projects: ProjectsState = { open: [], active: null, recent: [] };
  @property({ attribute: false }) available = true;
  @state() private query = "";
  @query("[popover]") private panel!: HTMLElement;
  @query("camo-search-field") private search!: HTMLElement & { value: string };

  private returnTo: HTMLElement | null = null;

  async show(): Promise<void> {
    if (!this.panel.matches(":popover-open")) {
      this.returnTo = deepActiveElement();
      this.query = "";
      this.panel.showPopover();
    }
    await this.updateComplete;
    this.search.value = "";
    this.search.focus();
  }

  hide(): void {
    this.panel.hidePopover();
  }

  private act(action: ProjectAction): void {
    this.hide();
    this.dispatchEvent(new CustomEvent("croft-project-action", { detail: action }));
  }

  private items(): HTMLElement[] {
    return [...this.renderRoot.querySelectorAll<HTMLElement>("camo-list-item[clickable]")];
  }

  private onKey(event: KeyboardEvent): void {
    const items = this.items();
    const at = items.indexOf(event.target as HTMLElement);
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      const next = at + (event.key === "ArrowDown" ? 1 : -1);
      if (next < 0) this.search.focus();
      else items[Math.min(next, items.length - 1)]?.focus();
    } else if (event.key === "Enter" && at < 0) {
      event.preventDefault();
      items[0]?.click();
    }
  }

  private onToggle(event: Event): void {
    if ((event as ToggleEvent).newState === "closed") this.returnTo?.focus();
  }

  override render() {
    const { open, active, recent } = this.projects;
    const found = matchProjects(open, this.query);
    const old = matchProjects(recent, this.query);
    return html`<div
      popover="auto"
      role="dialog"
      aria-label="Projects"
      @keydown=${this.onKey}
      @toggle=${this.onToggle}
    >
      <camo-search-field
        placeholder="Find a project"
        aria-label="Find a project"
        @input=${(e: Event) => {
          this.query = (e.target as HTMLElement & { value: string }).value;
        }}
      ></camo-search-field>
      ${found.length ? html`<h2>Open projects</h2>` : nothing}
      ${found.map((p) => {
        const status = mostUrgent(p.statuses);
        return html`<camo-list-item
          clickable
          headline=${p.name}
          supporting=${status ? `${p.path} · ${STATUS_LABEL[status]}` : p.path}
          ?selected=${p.id === active}
          @click=${() => this.act({ kind: "activate", id: p.id })}
        ></camo-list-item>`;
      })}
      ${old.length ? html`<h2>Recent</h2>` : nothing}
      ${old.map(
        (r) => html`<camo-list-item
          clickable
          headline=${r.name}
          supporting=${r.path}
          @click=${() => this.act({ kind: "open", path: r.path })}
        ></camo-list-item>`,
      )}
      ${this.query && !found.length && !old.length ? html`<p>No project matches.</p>` : nothing}
      <camo-divider></camo-divider>
      <camo-list-item
        clickable
        headline="Open Folder…"
        ?disabled=${!this.available}
        @click=${() => this.act({ kind: "open" })}
      ></camo-list-item>
      ${
        active
          ? [
              ["move", "Move to New Window"],
              ["reveal", "Reveal in File Manager"],
              ["close", "Close Project"],
            ].map(
              ([kind, label]) => html`<camo-list-item
                clickable
                headline=${label}
                @click=${() => this.act({ kind: kind as "move" | "reveal" | "close", id: active })}
              ></camo-list-item>`,
            )
          : nothing
      }
    </div>`;
  }
}

export function deepActiveElement(): HTMLElement | null {
  let node = document.activeElement as HTMLElement | null;
  while (node?.shadowRoot?.activeElement) node = node.shadowRoot.activeElement as HTMLElement;
  return node;
}
