// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** Croft's shell UI: Lit 3 on Camouflage Web's Material skin (ADR-3, ADR-37). */

import "@srctool/camouflage-core/define";
import "@srctool/camouflage-skin-material/register";
import { css, html, LitElement } from "lit";
import { customElement, query, state } from "lit/decorators.js";
import { type Core, type FieldDto, getCore } from "./core.ts";
import { demoProjects } from "./fake-core/demo.ts";
import { noProjects, type Projects } from "./projects.ts";
import { compactTheme, schemeFor } from "./theme/compact.ts";
import type { CroftTitleBar } from "./title-bar/croft-title-bar.ts";
import { registerTitleBarIcons } from "./title-bar/icons.ts";
import { nextRegion, shortcutFor } from "./title-bar/model.ts";
import { getWindowChrome, type WindowChrome } from "./window-chrome.ts";
import "./title-bar/croft-title-bar.ts";
// A file, not an inline <style>: Tauri would add a CSP nonce for it, which blocks the components'.
import "./shell.css";

registerTitleBarIcons();

const inApp = "__TAURI_INTERNALS__" in window;

@customElement("croft-app")
export class CroftApp extends LitElement {
  static override styles = css`
    .window {
      display: flex;
      flex-direction: column;
      height: 100vh;
      background: var(--camo-color-surface);
      color: var(--camo-color-on-surface);
      font-family: system-ui, sans-serif;
      font-size: 13px;
    }
    main {
      flex: 1;
      display: grid;
      place-content: center;
    }
  `;

  @state() private chrome: WindowChrome | null = null;
  @state() private field: FieldDto | null = null;
  @query("croft-title-bar") private titleBar!: CroftTitleBar;

  private readonly core: Core = getCore();
  private projects: Projects = noProjects;

  private readonly onKeyDown = (event: KeyboardEvent): void => {
    const shortcut = shortcutFor(event, this.chrome?.mac ?? false);
    if (shortcut !== "nextRegion" && shortcut !== "previousRegion") return;
    const regions = new Map<string, HTMLElement>();
    for (const root of [this.renderRoot, this.titleBar.renderRoot]) {
      for (const el of root.querySelectorAll<HTMLElement>("[data-region]")) {
        regions.set(el.dataset.region ?? "", el);
      }
    }
    const path = event.composedPath();
    const current = [...regions].find(([, el]) => path.includes(el))?.[0] ?? null;
    const next = nextRegion([...regions.keys()], current, shortcut === "nextRegion" ? 1 : -1);
    if (!next) return;
    event.preventDefault();
    const region = regions.get(next);
    if (next === "title-bar") this.titleBar.fieldMenu.anchor.focus();
    else region?.focus();
  };

  override async connectedCallback(): Promise<void> {
    super.connectedCallback();
    window.addEventListener("keydown", this.onKeyDown);
    if (!inApp) this.projects = await demoProjects(this.core);
    this.chrome = await getWindowChrome();
    await this.updateComplete;
    // Smoke tests wait for this, so only say it when a Camouflage component really drew itself
    // in this webview (the open Camouflage check on WebView2 and WebKitGTK, Overview > Risks).
    if (await this.camoRendered()) await this.core.shellReady();
    else console.error("croft: a Camouflage component did not render");
  }

  override disconnectedCallback(): void {
    window.removeEventListener("keydown", this.onKeyDown);
    super.disconnectedCallback();
  }

  private async camoRendered(): Promise<boolean> {
    await this.titleBar.updateComplete;
    await this.titleBar.fieldMenu.updateComplete;
    const button = this.titleBar.fieldMenu.anchor as HTMLElement & {
      updateComplete?: Promise<unknown>;
    };
    if (!button || !customElements.get("camo-button")) return false;
    // No requestAnimationFrame here: it never fires in an occluded window, and
    // getBoundingClientRect forces the layout it needs.
    await button.updateComplete;
    const box = button.getBoundingClientRect();
    return box.width > 0 && box.height > 0;
  }

  override render() {
    if (!this.chrome) return html``;
    return html`<camo-provider
      skin="material"
      scheme=${schemeFor(this.field?.spec.look.theme)}
      .theme=${compactTheme}
    >
      <div class="window">
        <croft-title-bar
          .core=${this.core}
          .projects=${this.projects}
          .chrome=${this.chrome}
          @croft-field-changed=${(e: CustomEvent<FieldDto | null>) => {
            this.field = e.detail;
          }}
        ></croft-title-bar>
        <main data-region="main" tabindex="-1" aria-label="Workbench">
          <p>No project open.</p>
        </main>
      </div>
    </camo-provider>`;
  }
}
