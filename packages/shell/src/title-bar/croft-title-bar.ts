// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The 36 px title bar (H10, H11, H13): project tabs, then at the right notifications, the field
 * menu and, on Windows and Linux, the window buttons. On macOS it sits under the overlay title bar, beside the traffic lights; in full
 * screen macOS hides those (they return with the pointer at the top), so the bar takes their space.
 */

import { css, html, LitElement, nothing } from "lit";
import { customElement, property, query, state } from "lit/decorators.js";
import type { CommandError, Core, FieldDto } from "../core.ts";
import { keepMenuOpen } from "../dock/keep-menu-open.ts";
import type { DockPrefs } from "../dock.ts";
import type { Notices } from "../notices.ts";
import { noProjects, type Projects, type ProjectsState } from "../projects.ts";
import type { WindowChrome } from "../window-chrome.ts";
import type { CroftFieldDialog, FieldDialogMode, FieldDialogResult } from "./croft-field-dialog.ts";
import type { CroftFieldMenu, FieldAction } from "./croft-field-menu.ts";
import type { CroftProjectMenu, ProjectAction } from "./croft-project-menu.ts";
import { nextProject, type Shortcut, shortcutFor } from "./model.ts";
import "./croft-field-dialog.ts";
import "./croft-field-menu.ts";
import "./croft-project-chips.ts";
import "./croft-project-menu.ts";
import "../notifications/croft-notification-center.ts";

/** The two things the dock options button changes. */
export type DockView = Pick<DockPrefs, "expanded" | "floating">;

@customElement("croft-title-bar")
export class CroftTitleBar extends LitElement {
  static override styles = css`
    :host {
      display: block;
    }
    /* The bar is the window's frame; the strip along its foot is the content the tab grows from. */
    header {
      position: relative;
      display: flex;
      align-items: center;
      gap: 10px;
      height: 36px;
      padding: 0 8px 4px 0; /* the first tab brings its own space */
      box-sizing: border-box;
      background: var(--camo-color-outline-variant);
      color: var(--camo-color-on-surface);
      user-select: none;
      -webkit-user-select: none;
    }
    header::after {
      content: "";
      position: absolute;
      inset: auto 0 0;
      height: 4px;
      background: var(--camo-color-surface-container-high);
    }
    croft-project-chips {
      align-self: flex-end;
    }
    .dock-button {
      display: inline-flex;
      flex: none;
      margin: 4px 0 0 8px; /* level with the tabs */
    }
    .dock-button button {
      all: unset;
      box-sizing: border-box;
      display: grid;
      place-items: center;
      width: 28px;
      height: 28px;
      border-radius: 50%;
      color: var(--camo-color-on-surface-variant);
      cursor: pointer;
    }
    .dock-button button:hover {
      background: color-mix(in srgb, var(--camo-color-on-surface) 8%, transparent);
    }
    .dock-button button:focus-visible {
      outline: 2px solid var(--camo-color-primary);
      outline-offset: -2px;
    }
    header[data-mac]:not([data-fullscreen]) {
      padding-left: 72px; /* the traffic lights */
    }
    .end {
      display: flex;
      align-items: center;
      margin-left: auto;
    }
    .window-buttons {
      display: flex;
    }
  `;

  @property({ attribute: false }) core!: Core;
  @property({ attribute: false }) projects: Projects = noProjects;
  @property({ attribute: false }) chrome!: WindowChrome;
  @property({ attribute: false }) notices!: Notices;
  /** During first start the bar holds nothing but the window's own buttons (ADR-36). */
  @property({ type: Boolean }) bare = false;
  /** The project switcher exists to serve sprouts: it appears once the field has one. */
  @property({ type: Boolean }) showProjects = true;
  /** How the sprout dock is shown; `null` while there is no dock. */
  @property({ attribute: false }) dock: DockView | null = null;
  @state() private fields: readonly FieldDto[] = [];
  @state() private fullscreen = false;
  @state() private field: FieldDto | null = null;
  @state() private projectsState: ProjectsState = { open: [], active: null, recent: [] };

  @query("croft-field-menu") fieldMenu!: CroftFieldMenu | null;
  @query("croft-notification-center") center!: HTMLElement & {
    refresh(): Promise<void>;
    show(): Promise<void>;
  };
  @query("croft-field-dialog") private dialog!: CroftFieldDialog;
  @query("croft-project-menu") private projectMenu!: CroftProjectMenu;

  private readonly onKeyDown = (event: KeyboardEvent): void => {
    const shortcut = shortcutFor(event, this.chrome.mac);
    if (shortcut && this.run(shortcut)) {
      event.preventDefault();
      event.stopPropagation();
    }
  };
  private readonly onFocus = (): void => void this.refresh();

  override connectedCallback(): void {
    super.connectedCallback();
    window.addEventListener("keydown", this.onKeyDown, true);
    // Another window may have changed fields since this one was last looked at.
    window.addEventListener("focus", this.onFocus);
    void this.refresh();
    void this.chrome.watchFullscreen((value) => {
      this.fullscreen = value;
    });
  }

  override disconnectedCallback(): void {
    window.removeEventListener("keydown", this.onKeyDown, true);
    window.removeEventListener("focus", this.onFocus);
    super.disconnectedCallback();
  }

  async refresh(): Promise<void> {
    this.fields = await this.core.fieldsList();
    this.field = await this.core.windowField();
    this.dispatchEvent(new CustomEvent("croft-field-changed", { detail: this.field }));
    await this.refreshProjects();
  }

  private async refreshProjects(): Promise<void> {
    this.projectsState = await this.projects.state();
    this.dispatchEvent(new CustomEvent("croft-projects-changed", { detail: this.projectsState }));
  }

  /** Folders dropped from the OS onto the bar; a file that isn't one is left alone. */
  async openDropped(paths: readonly string[]): Promise<void> {
    for (const path of paths) {
      if (path.endsWith(".sprout")) continue;
      await this.project({ kind: "open", path });
    }
  }

  /** Region shortcuts belong to the app; everything else the bar handles is its own. */
  private run(shortcut: Shortcut): boolean {
    const { open, active } = this.projectsState;
    switch (shortcut) {
      case "settings":
        this.dispatchEvent(
          new CustomEvent("croft-open-settings", { detail: "look", bubbles: true, composed: true }),
        );
        return true;
      case "commandPalette":
        this.dispatchEvent(new CustomEvent("croft-open-palette"));
        return true;
      case "quickSwitch":
        if (!this.showProjects || this.bare) return false;
        void this.projectMenu.show();
        return true;
      case "nextProject":
      case "previousProject": {
        if (!this.showProjects || this.bare) return false;
        const id = nextProject(open, active, shortcut === "nextProject" ? 1 : -1);
        if (id) void this.project({ kind: "activate", id });
        return true;
      }
      case "fieldSwitcher":
        this.fieldMenu?.show();
        return true;
      case "newField":
        this.newField();
        return true;
      case "newWindowWithField":
        if (this.field) this.openDialog("newWindow", this.field);
        return true;
      default:
        return false;
    }
  }

  /** Switches this window to another field. */
  async switchField(id: string): Promise<void> {
    await this.fieldAction({ kind: "switch", id });
  }

  /** A project, field or notification command from the palette; `false` if it isn't one. */
  async runCommand(id: string): Promise<boolean> {
    const { open, active } = this.projectsState;
    const [, area, verb] = id.split(".");
    if (area === "project") {
      const next = verb === "next" ? nextProject(open, active, 1) : null;
      if (verb === "open") await this.project({ kind: "open" });
      else if (next) await this.project({ kind: "activate", id: next });
      else if (active && (verb === "close" || verb === "move" || verb === "reveal")) {
        await this.project({ kind: verb, id: active });
      }
    } else if (area === "field") {
      await this.fieldAction({
        kind: verb as "new" | "newWindow" | "duplicate" | "edit" | "delete",
      });
    } else if (area === "notifications") {
      await this.center.show();
    } else return false;
    return true;
  }

  /** Opens a project that is open here, or a recent folder. */
  async openProject(target: { id: string } | { path: string }): Promise<void> {
    await this.project(
      "id" in target ? { kind: "activate", id: target.id } : { kind: "open", path: target.path },
    );
  }

  private async project(action: ProjectAction): Promise<void> {
    try {
      if (action.kind === "open") await this.projects.openFolder(action.path);
      else if (action.kind === "activate") await this.projects.activate(action.id);
      else if (action.kind === "close") await this.projects.close(action.id);
      else if (action.kind === "move") await this.projects.moveToNewWindow(action.id);
      else await this.projects.reveal(action.id);
    } catch (error) {
      const message = (error as CommandError).message ?? String(error);
      await this.notices.post("error", message, "Project");
    }
    await this.refreshProjects();
  }

  private async fieldAction(action: FieldAction): Promise<void> {
    if (action.kind === "switch") {
      await this.core.windowSwitchField(action.id);
      await this.refresh();
    } else if (action.kind === "new") this.newField();
    else this.openDialog(action.kind, this.field);
  }

  /** New Field… is onboarding from step 2 (Container › Startup). */
  private newField(): void {
    this.fieldMenu?.close();
    this.dispatchEvent(new CustomEvent("croft-new-field"));
  }

  private openDialog(mode: FieldDialogMode, field: FieldDto | null): void {
    this.fieldMenu?.close();
    this.dialog.open(mode, field);
  }

  private async submit({ mode, spec, fieldId }: FieldDialogResult): Promise<void> {
    try {
      if (mode === "new") {
        const created = await this.core.fieldsCreate(spec);
        await this.core.windowSwitchField(created.id);
      } else if (mode === "edit") {
        await this.core.fieldsEdit(fieldId, spec);
      } else if (mode === "duplicate") {
        const copy = await this.core.fieldsDuplicate(fieldId, spec.name);
        await this.core.windowSwitchField(copy.id);
      } else if (mode === "newWindow") {
        await this.core.windowNewWithField(fieldId);
      } else {
        const other = this.fields.find((f) => f.id !== fieldId);
        if (!other) return;
        await this.core.windowSwitchField(other.id);
        await this.core.fieldsDelete(fieldId);
      }
      this.dialog.close();
    } catch (error) {
      this.dialog.error = (error as CommandError).message ?? String(error);
    }
    await this.refresh();
  }

  private dropFolder(event: DragEvent): void {
    const file = event.dataTransfer?.files[0];
    if (!file || !this.projects.available || file.name.endsWith(".sprout")) return;
    event.preventDefault();
    void this.project({ kind: "open", path: file.name });
  }

  /** A click expands or collapses the dock; a right click offers that and docked or floating. */
  private dockButton() {
    const dock = this.dock;
    if (this.bare || dock === null) return nothing;
    const set = (change: Partial<DockView>) =>
      this.dispatchEvent(new CustomEvent("croft-dock-view", { detail: change }));
    const option = (text: string, checked: boolean, change: Partial<DockView>) =>
      html`<camo-menu-item
        slot="items"
        text=${text}
        checkable
        ?checked=${checked}
        @click=${() => set(change)}
      ></camo-menu-item>`;
    const label = dock.expanded ? "Collapse dock" : "Expand dock";
    return html`<camo-context-menu-area
      class="dock-button"
      data-tauri-drag-region="false"
      @pointerup=${keepMenuOpen}
    >
      <button
        type="button"
        aria-label=${label}
        title=${`${label} (right-click for options)`}
        aria-expanded=${dock.expanded}
        @click=${() => set({ expanded: !dock.expanded })}
      >
        <camo-icon name=${dock.expanded ? "left_panel_close" : "left_panel_open"}></camo-icon>
      </button>
      ${option("Expanded", dock.expanded, { expanded: true })}
      ${option("Collapsed", !dock.expanded, { expanded: false })}
      <camo-menu-divider slot="items"></camo-menu-divider>
      ${option("Docked", !dock.floating, { floating: false })}
      ${option("Floating", dock.floating, { floating: true })}
    </camo-context-menu-area>`;
  }

  private windowButtons() {
    if (this.chrome.mac) return nothing;
    return html`<div class="window-buttons" data-tauri-drag-region="false">
      <camo-icon-button label="Minimize" @click=${() => this.chrome.minimize()}>
        <camo-icon name="minimize"></camo-icon>
      </camo-icon-button>
      <camo-icon-button label="Maximize" @click=${() => this.chrome.toggleMaximize()}>
        <camo-icon name="crop_square"></camo-icon>
      </camo-icon-button>
      <camo-icon-button label="Close window" @click=${() => this.chrome.close()}>
        <camo-icon name="close"></camo-icon>
      </camo-icon-button>
    </div>`;
  }

  override render() {
    const { open, active } = this.projectsState;
    return html`<header
        data-region="title-bar"
        data-tauri-drag-region="deep"
        ?data-mac=${this.chrome.mac}
        ?data-fullscreen=${this.fullscreen}
        tabindex="-1"
        @dragover=${(e: DragEvent) => e.preventDefault()}
        @drop=${this.dropFolder}
      >
        ${this.dockButton()}
        ${
          this.bare || !this.showProjects
            ? nothing
            : html`<croft-project-chips
                .projects=${open}
                .active=${active}
                .available=${this.projects.available && this.field !== null}
                @croft-project-activate=${(e: CustomEvent<string>) =>
                  void this.project({ kind: "activate", id: e.detail })}
                @croft-project-menu=${() => void this.projectMenu.show()}
                @croft-project-open=${() => void this.project({ kind: "open" })}
                @croft-project-move=${async (e: CustomEvent<{ id: string; index: number }>) => {
                  await this.projects.move(e.detail.id, e.detail.index);
                  await this.refreshProjects();
                }}
              ></croft-project-chips>`
        }
        <div class="end" data-tauri-drag-region="false">
          <croft-notification-center .notices=${this.notices}></croft-notification-center>
          ${
            this.bare
              ? nothing
              : html`<croft-field-menu
                  data-tauri-drag-region="false"
                  .fields=${this.fields}
                  .current=${this.field}
                  .windowLabel=${this.chrome.label}
                  @croft-field-action=${(e: CustomEvent<FieldAction>) => void this.fieldAction(e.detail)}
                ></croft-field-menu>`
          }
          ${this.windowButtons()}
        </div>
      </header>
      <croft-project-menu
        .projects=${this.projectsState}
        .available=${this.projects.available && this.field !== null}
        @croft-project-action=${(e: CustomEvent<ProjectAction>) => void this.project(e.detail)}
      ></croft-project-menu>
      <croft-field-dialog
        .fields=${this.fields}
        @croft-field-submit=${(e: CustomEvent<FieldDialogResult>) => void this.submit(e.detail)}
      ></croft-field-dialog>`;
  }
}
