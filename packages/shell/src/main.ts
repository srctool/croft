// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** Croft's shell UI: Lit 3 on Camouflage Web's Material skin (ADR-3, ADR-37). */

import "@srctool/camouflage-core/define";
import "@srctool/camouflage-skin-material/register";
import { css, html, LitElement } from "lit";
import { customElement, query, state } from "lit/decorators.js";
import { appProjects } from "./app-projects.ts";
import { appCommands } from "./commands.ts";
import { type Core, type FieldDto, getCore } from "./core.ts";
import { fakeCommands } from "./fake-core/commands.ts";
import { demoProjects } from "./fake-core/demo.ts";
import { createFakeNotices } from "./fake-core/notices.ts";
import type { CroftFileTree } from "./file-tree/croft-file-tree.ts";
import type { CroftPalette, PaletteChoice } from "./palette/croft-palette.ts";
import "./palette/croft-palette.ts";
import { createFakeUsage } from "./fake-core/usage.ts";
import type { SettingsPage } from "./settings/model.ts";
import "./settings/croft-settings.ts";
import { registerFileIcons } from "./file-tree/icons.ts";
import { getLayout, type Layout } from "./layout.ts";
import { appNotices, type Notices } from "./notices.ts";
import type { CroftToasts } from "./notifications/croft-toasts.ts";
import { emptyStatus, type StatusData } from "./status-bar/model.ts";
import { appUsage, type Usage } from "./usage.ts";
import "./notifications/croft-toasts.ts";
import "./status-bar/croft-status-bar.ts";
import { noProjects, type Projects, type ProjectsState } from "./projects.ts";
import { fontStack, schemeFor, themeFor } from "./theme/compact.ts";
import type { CroftTitleBar } from "./title-bar/croft-title-bar.ts";
import { registerTitleBarIcons } from "./title-bar/icons.ts";
import { nextRegion, shortcutFor } from "./title-bar/model.ts";
import { getWindowChrome, type WindowChrome } from "./window-chrome.ts";
import "./title-bar/croft-title-bar.ts";
import "./file-tree/croft-file-tree.ts";
// A file, not an inline <style>: Tauri would add a CSP nonce for it, which blocks the components'.
import "./shell.css";

registerTitleBarIcons();
registerFileIcons();

/** The file tree's width before the user has resized it, and its limits (px). */
const SIDE = { width: 240, min: 160, max: 480 };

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
    .body {
      flex: 1;
      display: flex;
      min-height: 0;
    }
    croft-file-tree {
      height: 100%;
      background: var(--camo-color-surface-container-low);
    }
    /* A workbench that hides the tree takes its space, divider included. */
    camo-split-pane[data-tree-hidden] > camo-pane:first-of-type {
      display: none;
    }
    camo-split-pane[data-tree-hidden] > camo-pane:last-of-type {
      flex-grow: 1 !important;
    }
    .body > * {
      flex: 1;
      min-width: 0;
    }
    main {
      flex: 1;
      height: 100%;
      display: grid;
      place-content: center;
      overflow: hidden;
    }
    main:has(croft-settings) {
      place-content: stretch;
      grid-template: minmax(0, 1fr) / minmax(0, 1fr);
    }
  `;

  @state() private chrome: WindowChrome | null = null;
  @state() private field: FieldDto | null = null;
  @state() private projectsState: ProjectsState = { open: [], active: null, recent: [] };
  @state() private sideSize = 0;
  @state() private status: StatusData = emptyStatus;
  @state() private settingsPage: SettingsPage | null = null;
  @state() private version = "";
  @query("croft-toasts") private toasts!: CroftToasts;
  @query("croft-palette") private palette!: CroftPalette;
  @query("croft-file-tree") private tree!: CroftFileTree | null;
  private notices!: Notices;
  @query("croft-title-bar") private titleBar!: CroftTitleBar;

  private readonly core: Core = getCore();
  private readonly usage: Usage = inApp ? appUsage : createFakeUsage();
  private readonly layout: Layout = getLayout();
  private projects: Projects = inApp ? appProjects : noProjects;

  private readonly onKeyDown = (event: KeyboardEvent): void => {
    const shortcut = shortcutFor(event, this.chrome?.mac ?? false);
    if (shortcut !== "nextRegion" && shortcut !== "previousRegion") return;
    const regions = new Map<string, HTMLElement>();
    const bar = this.renderRoot.querySelector("croft-status-bar");
    for (const root of [this.renderRoot, this.titleBar.renderRoot, bar?.shadowRoot]) {
      if (!root) continue;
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
    this.sideSize = (await this.layout.sideSize()) ?? SIDE.width / window.innerWidth;
    const chrome = await getWindowChrome();
    this.version = (await this.core.appInfo()).version;
    this.notices = inApp ? appNotices(chrome.label) : createFakeNotices();
    // Lets `pnpm shell:dev` and the browser tests play a sprout or the host posting.
    if (!inApp) Object.assign(window, { croftNotices: this.notices });
    this.chrome = chrome;
    await this.updateComplete;
    await this.notices.watch((toast) => {
      if (toast) this.toasts.show(toast);
      void this.titleBar.center.refresh();
    });
    await this.chrome.onDropAtTop(36, (paths) => void this.titleBar.openDropped(paths));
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

  private async choose(choice: PaletteChoice): Promise<void> {
    if (choice.kind === "field") await this.titleBar.switchField(choice.id);
    else if (choice.kind === "project") await this.titleBar.openProject({ id: choice.id });
    else if (choice.kind === "recent") await this.titleBar.openProject({ path: choice.path });
    else if (choice.kind === "file") await this.tree?.reveal(choice.path);
    else if (!(await this.titleBar.runCommand(choice.id))) {
      if (choice.id === "croft.settings.memory") this.settingsPage = "memory";
      else if (choice.id === "croft.settings.open") this.settingsPage = "look";
      else await this.notices.post("info", "The sprout installer isn’t built yet.", "Sprouts");
    }
  }

  /** The main area: the Settings tab when it is open, else the workbench. */
  private workbench() {
    return html`<main data-region="main" tabindex="-1" aria-label="Workbench">
      ${
        this.settingsPage
          ? html`<croft-settings
              .core=${this.core}
              .usage=${this.usage}
              .field=${this.field}
              .page=${this.settingsPage}
              .version=${this.version}
              @croft-settings-page=${(e: CustomEvent<SettingsPage>) => {
                this.settingsPage = e.detail;
              }}
              @croft-settings-close=${() => {
                this.settingsPage = null;
              }}
              @croft-look-changed=${() => void this.titleBar.refresh()}
            ></croft-settings>`
          : html`<p>${this.projectsState.active ? "No sprout focused." : "No project open."}</p>`
      }
    </main>`;
  }

  /**
   * The file tree beside the workbench, once a project is open, with a divider to drag or move
   * with the arrow keys. Sprouts choose the tree's mode from L1-12 on.
   */
  private body() {
    const project = this.projectsState.open.find((p) => p.id === this.projectsState.active);
    if (!project) return this.workbench();
    return html`<camo-split-pane
      @camo-resize=${(e: CustomEvent<{ fractions: number[] }>) => {
        this.sideSize = e.detail.fractions[0] ?? this.sideSize;
        void this.layout.setSideSize(this.sideSize);
      }}
    >
      <camo-pane
        size=${this.sideSize}
        min-size=${SIDE.min}
        max-size=${SIDE.max}
        label="Resize file tree"
      >
        <croft-file-tree
          data-region="side"
          tabindex="-1"
          @croft-tree-mode=${(e: CustomEvent<string>) => {
            (e.currentTarget as HTMLElement)
              .closest("camo-split-pane")
              ?.toggleAttribute("data-tree-hidden", e.detail === "hide");
          }}
          .projects=${this.projects}
          .project=${project}
        ></croft-file-tree>
      </camo-pane>
      <camo-pane size=${1 - this.sideSize}>${this.workbench()}</camo-pane>
    </camo-split-pane>`;
  }

  override render() {
    if (!this.chrome) return html``;
    return html`<camo-provider
      skin="material"
      scheme=${schemeFor(this.field?.spec.look.theme)}
      .theme=${themeFor(this.field?.spec.look)}
    >
      <div
        class="window"
        style="color-scheme: ${schemeFor(this.field?.spec.look.theme)}; font-family: ${fontStack(
          this.field?.spec.look.font ?? "",
        )}"
      >
        <croft-title-bar
          .core=${this.core}
          .projects=${this.projects}
          .chrome=${this.chrome}
          .notices=${this.notices}
          @croft-field-changed=${(e: CustomEvent<FieldDto | null>) => {
            this.field = e.detail;
          }}
          @croft-open-palette=${() => void this.palette.show()}
          @croft-open-settings=${(e: CustomEvent<SettingsPage>) => {
            this.settingsPage = e.detail;
          }}
          @croft-projects-changed=${(e: CustomEvent<ProjectsState>) => {
            this.projectsState = e.detail;
          }}
        ></croft-title-bar>
        <div class="body">${this.body()}</div>
        <croft-status-bar
          .status=${this.status}
          @croft-open-settings=${(e: CustomEvent<SettingsPage>) => {
            this.settingsPage = e.detail;
          }}
        ></croft-status-bar>
        <croft-toasts></croft-toasts>
        <croft-palette
          .core=${this.core}
          .projects=${this.projects}
          .commands=${inApp ? appCommands : fakeCommands}
          .mac=${this.chrome.mac}
          @croft-palette-choice=${(e: CustomEvent<PaletteChoice>) => void this.choose(e.detail)}
        ></croft-palette>
      </div>
    </camo-provider>`;
  }
}
