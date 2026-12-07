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
import { createFakeProjects } from "./fake-core/projects.ts";
import type { CroftFileTree } from "./file-tree/croft-file-tree.ts";
import type { CroftPalette, PaletteChoice } from "./palette/croft-palette.ts";
import "./palette/croft-palette.ts";
import { createFakeInstaller } from "./fake-core/install.ts";
import { createFakeUsage } from "./fake-core/usage.ts";
import { appInstaller, type InstalledSprout, type Installer } from "./install.ts";
import type { CroftOnboarding, FlowMode } from "./onboarding/croft-onboarding.ts";
import "./onboarding/croft-drop-overlay.ts";
import "./onboarding/croft-onboarding.ts";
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
import { type Drag, getWindowChrome, type WindowChrome } from "./window-chrome.ts";
import "./title-bar/croft-title-bar.ts";
import "./file-tree/croft-file-tree.ts";
// A file, not an inline <style>: Tauri would add a CSP nonce for it, which blocks the components'.
import "./shell.css";

registerTitleBarIcons();
registerFileIcons();

/** The file tree's width before the user has resized it, and its limits (px). */
const SIDE = { width: 240, min: 160, max: 480 };

const inApp = "__TAURI_INTERNALS__" in window;
/** `?first` shows a browser the first start; `?empty` a field with no sprouts. */
const flags = new URLSearchParams(location.search);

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
    .welcome {
      display: flex;
      flex-direction: column;
      align-items: center;
      gap: 8px;
    }
    main:has(croft-onboarding) {
      place-content: center;
      justify-items: center;
      grid-template: minmax(0, 1fr) / minmax(0, 1fr);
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
  /** The onboarding or install flow in the main area, or `null`. */
  @state() private flow: FlowMode | null = null;
  @state() private sprouts: readonly InstalledSprout[] = [];
  @state() private dragLabel = "";
  @query("croft-onboarding") private onboarding!: CroftOnboarding | null;
  @query("croft-toasts") private toasts!: CroftToasts;
  @query("croft-palette") private palette!: CroftPalette;
  @query("croft-file-tree") private tree!: CroftFileTree | null;
  private notices!: Notices;
  @query("croft-title-bar") private titleBar!: CroftTitleBar;

  private readonly core: Core = getCore();
  private readonly usage: Usage = inApp ? appUsage : createFakeUsage();
  private installer: Installer = appInstaller;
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
    if (next === "title-bar") this.titleBar.fieldMenu?.anchor.focus();
    else region?.focus();
  };

  override async connectedCallback(): Promise<void> {
    super.connectedCallback();
    window.addEventListener("keydown", this.onKeyDown);
    if (!inApp) {
      const installed: Record<string, InstalledSprout[]> = {};
      if (!flags.has("first")) {
        this.projects = await demoProjects(this.core);
        if (!flags.has("empty")) {
          installed.software = [{ id: "acme.graft", name: "Graft", version: "0.2.0", dev: false }];
        }
      } else this.projects = createFakeProjects();
      this.installer = createFakeInstaller(installed);
      Object.assign(window, { croftInstaller: this.installer });
    }
    this.flow = (await this.core.fieldsList()).length === 0 ? "first" : null;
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
    await chrome.onDrag((drag) => void this.dragged(drag));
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
    // The first start has no field menu; onboarding's own button stands in for it.
    const owner: LitElement | null = this.titleBar.fieldMenu ?? this.onboarding;
    await owner?.updateComplete;
    const button = owner?.renderRoot.querySelector("camo-button") as
      | (HTMLElement & { updateComplete?: Promise<unknown> })
      | null;
    if (!button || !customElements.get("camo-button")) return false;
    // No requestAnimationFrame here: it never fires in an occluded window, and
    // getBoundingClientRect forces the layout it needs.
    await button.updateComplete;
    const box = button.getBoundingClientRect();
    return box.width > 0 && box.height > 0;
  }

  private async refreshSprouts(): Promise<void> {
    this.sprouts = this.field ? await this.installer.inField(this.field.id) : [];
  }

  /** The project switcher and tree exist to serve sprouts (Container). */
  private get hasSprouts(): boolean {
    return this.sprouts.length > 0;
  }

  private async finishFlow(): Promise<void> {
    this.flow = null;
    await this.titleBar.refresh();
    await this.refreshSprouts();
  }

  /** Starts a flow with these files, or adds them to the one on screen. */
  private async install(paths: readonly string[]): Promise<void> {
    if (!paths.length) return;
    if (!this.flow) {
      if (!this.field) {
        await this.notices.post("info", "Make or pick a field first, then install into it.");
        return;
      }
      this.settingsPage = null;
      this.flow = "install";
    }
    await this.updateComplete;
    await this.onboarding?.add(paths);
  }

  /** H6: name what a drop would do, then do it. A folder on the title bar opens as a project. */
  private async dragged(drag: Drag): Promise<void> {
    if (drag.type === "leave") {
      this.dragLabel = "";
      return;
    }
    const kinds = await Promise.all(drag.paths.map((p) => this.installer.classify(p)));
    const installs = drag.paths.filter((_, i) =>
      ["sprout", "dev", "field"].includes(kinds[i] ?? ""),
    );
    if (drag.type === "enter") {
      this.dragLabel = kinds.includes("field")
        ? "Set up a field from this file"
        : installs.length
          ? "Install sprout"
          : kinds.includes("folder") && this.hasSprouts
            ? "Drop on the title bar to open the folder"
            : "";
      return;
    }
    this.dragLabel = "";
    const folders = drag.paths.filter((_, i) => kinds[i] === "folder");
    if (installs.length) {
      if (kinds.includes("field") && !this.flow) this.flow = "new";
      await this.install(installs);
    } else if (folders.length && drag.y <= 36 && this.hasSprouts && !this.flow) {
      await this.titleBar.openDropped(folders);
    } else if (kinds.includes("other")) {
      if (this.onboarding) await this.onboarding.add(drag.paths);
      else await this.notices.post("warning", "This isn’t a Croft sprout or field.");
    }
  }

  private async choose(choice: PaletteChoice): Promise<void> {
    if (choice.kind === "field") await this.titleBar.switchField(choice.id);
    else if (choice.kind === "project") await this.titleBar.openProject({ id: choice.id });
    else if (choice.kind === "recent") await this.titleBar.openProject({ path: choice.path });
    else if (choice.kind === "file") await this.tree?.reveal(choice.path);
    else if (!(await this.titleBar.runCommand(choice.id))) {
      if (choice.id === "croft.settings.memory") this.settingsPage = "memory";
      else if (choice.id === "croft.settings.open") this.settingsPage = "look";
      else if (choice.id === "croft.sprout.add") await this.install(await this.installer.pick());
      else await this.notices.post("info", "The sprout installer isn’t built yet.", "Sprouts");
    }
  }

  /** H7: what an empty field, or one with no project open, offers. */
  private welcomeTab() {
    if (!this.field) return html`<p>Pick a field from the menu, or make one with New Field…</p>`;
    if (!this.hasSprouts) {
      return html`<div class="welcome">
        <p>This field has no sprouts yet.</p>
        <camo-button
          text="Add your first sprout"
          @click=${async () => this.install(await this.installer.pick())}
        ></camo-button>
        <p>Or drop a .sprout file on the window.</p>
      </div>`;
    }
    if (this.projectsState.active) return html`<p>No sprout focused.</p>`;
    return html`<div class="welcome">
      <p>No project open.</p>
      <camo-button
        text="Open Folder…"
        @click=${() => void this.titleBar.runCommand("croft.project.open")}
      ></camo-button>
      ${this.projectsState.recent.map(
        (r) => html`<camo-button
          appearance="ghost"
          text=${r.name}
          @click=${() => void this.titleBar.openProject({ path: r.path })}
        ></camo-button>`,
      )}
      <p>Sprouts in this field: ${this.sprouts.map((s) => s.name).join(", ")}.</p>
    </div>`;
  }

  /** The main area: onboarding or an install, the Settings tab, or the workbench. */
  private workbench() {
    return html`<main data-region="main" tabindex="-1" aria-label="Workbench">
      ${
        this.flow
          ? html`<croft-onboarding
              .core=${this.core}
              .installer=${this.installer}
              .projects=${this.projects}
              .mode=${this.flow}
              .field=${this.field}
              @croft-onboarding-done=${() => void this.finishFlow()}
            ></croft-onboarding>`
          : this.settingsPage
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
            : this.welcomeTab()
      }
    </main>`;
  }

  /**
   * The file tree beside the workbench, once a project is open, with a divider to drag or move
   * with the arrow keys. Sprouts choose the tree's mode from L1-12 on.
   */
  private body() {
    const project = this.projectsState.open.find((p) => p.id === this.projectsState.active);
    if (!project || !this.hasSprouts || this.flow === "first") return this.workbench();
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
          ?bare=${this.flow === "first"}
          .showProjects=${this.hasSprouts}
          @croft-new-field=${() => {
            this.settingsPage = null;
            this.flow = "new";
          }}
          @croft-field-changed=${(e: CustomEvent<FieldDto | null>) => {
            this.field = e.detail;
            void this.refreshSprouts();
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
        <croft-drop-overlay .label=${this.dragLabel}></croft-drop-overlay>
        <croft-palette
          .core=${this.core}
          .projects=${this.projects}
          .commands=${inApp ? appCommands : fakeCommands}
          .mac=${this.chrome.mac}
          .showProjects=${this.hasSprouts}
          @croft-palette-choice=${(e: CustomEvent<PaletteChoice>) => void this.choose(e.detail)}
        ></croft-palette>
      </div>
    </camo-provider>`;
  }
}
