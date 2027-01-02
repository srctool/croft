// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** Croft's shell UI: Lit 3 on Camouflage Web's Material skin (ADR-3, ADR-37). */

import "@srctool/camouflage-core/define";
import "@srctool/camouflage-skin-material/register";
import { css, html, LitElement, nothing } from "lit";
import { customElement, query, state } from "lit/decorators.js";
import { appProjects } from "./app-projects.ts";
import { BadgeStore } from "./badges.ts";
import { appCalls, type Calls } from "./calls.ts";
import { appCommands } from "./commands.ts";
import { type Core, type FieldDto, getCore } from "./core.ts";
import type { CroftSproutButton, DockAction } from "./dock/croft-sprout-button.ts";
import { appDock, type Dock, type DockPrefs, type DockState, emptyDock } from "./dock.ts";
import "./dock/croft-sprout-button.ts";
import "./switcher/croft-switcher-bar.ts";
import { neighbour, showsSproutButton } from "./dock/model.ts";
import { createFakeCalls } from "./fake-core/calls.ts";
import { fakeCommands } from "./fake-core/commands.ts";
import { demoProjects } from "./fake-core/demo.ts";
import { createFakeDock } from "./fake-core/dock.ts";
import { createFakeNotices } from "./fake-core/notices.ts";
import { createFakeProjects } from "./fake-core/projects.ts";
import { createFakeSprouts } from "./fake-core/sprouts.ts";
import { escContext, escLeavesPage } from "./page-header/model.ts";
import type { CroftPalette, PaletteChoice } from "./palette/croft-palette.ts";
import type { CroftSwitcherBar } from "./switcher/croft-switcher-bar.ts";
import "./palette/croft-palette.ts";
import { type Agents, appAgents, createFakeAgents } from "./agents.ts";
import {
  appCompanions,
  type Companions,
  type CompanionsView,
  createFakeCompanions,
  NONE as NO_COMPANIONS,
} from "./companions.ts";
import { createFakeInstaller } from "./fake-core/install.ts";
import { createFakeKeymap } from "./fake-core/keymap.ts";
import { createFakeLifecycle } from "./fake-core/lifecycle.ts";
import { createFakeLogin } from "./fake-core/login.ts";
import { createFakePermissions } from "./fake-core/permissions.ts";
import { createFakeSettingsButtons } from "./fake-core/settings-buttons.ts";
import { createFakeSidecarItems } from "./fake-core/sidecar-items.ts";
import { createFakeSidecars } from "./fake-core/sidecars.ts";
import { createFakeUsage } from "./fake-core/usage.ts";
import { appInstaller, type InstalledSprout, type Installer } from "./install.ts";
import type { SproutsAction } from "./installer/croft-sprouts-page.ts";
import { uninstallText } from "./installer/model.ts";
import { appKeymap, type Keymap } from "./keymap.ts";
import { createDoubleShift } from "./keys/double-shift.ts";
import { type AppMenu, appMenu, createFakeMenu, type Menu } from "./menu.ts";
import "./installer/croft-configure.ts";
import "./installer/croft-sprouts-page.ts";
import type { CroftOnboarding, FlowMode } from "./onboarding/croft-onboarding.ts";
import { appSprouts, type Sprouts } from "./sprouts.ts";
import "./onboarding/croft-drop-overlay.ts";
import "./onboarding/croft-onboarding.ts";
import {
  appPermissions,
  type PermissionAnswer,
  type PermissionAsk,
  type Permissions,
} from "./permissions.ts";
import { parseSettingsLink, type RunningSprout, type SettingsPage } from "./settings/model.ts";
import "./permissions/croft-permission-prompt.ts";
import { type Api, appApi, noApi } from "./api.ts";
import { appOpeners, noOpeners, type Openers } from "./openers.ts";
import { appSettingsButtons, type SettingsButtons } from "./settings-buttons.ts";
import { appUi, noUi, type Ui, type UiAsk, type UiShown } from "./ui.ts";
import "./ui/croft-ui-ask.ts";
import { readTabs, type SproutTabs, tabsInFront, tabsKey } from "./sprout-tabs/model.ts";
import { emptyStatus, type StatusData, statusFor } from "./status-bar/model.ts";
import "./status-bar/croft-status-bar.ts";
import { appLogin, type Login } from "./login.ts";
import { appSidecarItems, type SidecarItems } from "./sidecar-items.ts";
import { appSidecars, type RecoveryAction, type Sidecars } from "./sidecars.ts";
import "./settings/croft-settings.ts";
import type { CroftCompanionArea } from "./companion/croft-companion.ts";
import type { CompanionChange } from "./companions.ts";
import { createFakeLooks } from "./fake-core/look.ts";
import { getLayout, type Layout } from "./layout.ts";
import { Controller, keyOf } from "./lifecycle/controller.ts";
import type { CroftStage } from "./lifecycle/croft-stage.ts";
import type { StageArea } from "./lifecycle/divider.ts";
import { sproutToShow } from "./lifecycle/restore.ts";
import { appLifecycle, type Lifecycle, type Opening } from "./lifecycle.ts";
import { appLooks, defaultLook, type IconLook, type Looks } from "./look.ts";
import "./companion/croft-companion.ts";
import "./lifecycle/croft-stage.ts";
import { appNotices, type Notices } from "./notices.ts";
import type { CroftToasts } from "./notifications/croft-toasts.ts";
import { appUsage, type Usage } from "./usage.ts";
import "./notifications/croft-toasts.ts";
import { noProjects, type Projects, type ProjectsState } from "./projects.ts";
import { fontStack, schemeFor, themeFor } from "./theme/compact.ts";
import type { CroftTitleBar } from "./title-bar/croft-title-bar.ts";
import { registerTitleBarIcons } from "./title-bar/icons.ts";
import { nextRegion, type Shortcut, shortcutFor } from "./title-bar/model.ts";
import { type Drag, getWindowChrome, type WindowChrome } from "./window-chrome.ts";
import "./title-bar/croft-title-bar.ts";
// A file, not an inline <style>: Tauri would add a CSP nonce for it, which blocks the components'.
import "./shell.css";

registerTitleBarIcons();

const inApp = "__TAURI_INTERNALS__" in window;
/** How long closing a window waits for sprouts to hand over their state. */
const CLOSE_WAIT_MS = 3000;
/** `?first` shows a browser the first start; `?empty` a field with no sprouts, `?areas` side and bottom views. */
const flags = new URLSearchParams(location.search);

/** The companion rail's width and gaps, which the floating button stays clear of. */
const RAIL_RESERVE = 56;

@customElement("croft-app")
export class CroftApp extends LitElement {
  static override styles = css`
    .window {
      /* Panels (UI Specification): inherited by every component inside. */
      --croft-panel-radius: 10px;
      --croft-panel-gap: 6px;
      display: flex;
      flex-direction: column;
      height: 100vh;
      background: var(--camo-color-surface);
      color: var(--camo-color-on-surface);
      font-family: system-ui, sans-serif;
      font-size: 13px;
    }
    /* The frame: its color shows in the gap between the panels. */
    .body {
      flex: 1;
      display: flex;
      gap: var(--croft-panel-gap);
      padding: var(--croft-panel-gap);
      min-height: 0;
      background: var(--camo-color-surface-container-high);
    }
    .body > * {
      flex: 1;
      min-width: 0;
    }
    /* The workbench, then the companion area and its rail at the right edge (ADR-54). */
    .beside {
      display: flex;
      gap: var(--croft-panel-gap);
      height: 100%;
      min-width: 0;
    }
    .beside > main {
      flex: 1;
      min-width: 0;
    }
    .beside > croft-companion-area,
    .beside > croft-companion-rail {
      flex: none;
    }
    .focused {
      text-align: center;
    }
    main {
      position: relative;
      flex: 1;
      height: 100%;
      display: grid;
      place-content: center;
      overflow: hidden;
      border-radius: var(--croft-panel-radius);
      background: var(--camo-color-surface);
    }
    /* A workbench and the settings draw their own panels. */
    main[data-sprout],
    main:has(croft-settings) {
      background: transparent;
    }
    .welcome {
      display: flex;
      flex-direction: column;
      align-items: center;
      gap: 8px;
    }
    main[data-sprout] {
      place-content: stretch;
      grid-template: minmax(0, 1fr) / minmax(0, 1fr);
    }
    /* The dialog has its own padding, and a long review scrolls inside it. */
    camo-dialog croft-onboarding {
      width: min(440px, 80vw);
      max-height: 70vh;
      padding: 0;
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
  @state() private stageSizes: Record<StageArea, number | null> = { side: null, bottom: null };
  @state() private settingsPage: SettingsPage | null = null;
  @state() private version = "";
  /** The onboarding or install flow in the main area, or `null`. */
  @state() private flow: FlowMode | null = null;
  @state() private sprouts: readonly InstalledSprout[] = [];
  @state() private dragLabel = "";
  @state() private dock: DockState = emptyDock;
  /** Sprouts with a live view, for Settings › About. */
  @state() private liveSprouts = 0;
  /** The sprout whose workbench fills the main area. */
  @state() private focused: string | null = null;
  /** The sprout Croft asks a folder for, when it needs one and none is open (FR-62). */
  @state() private folderSheet: string | null = null;
  @state() private uninstalling: { id: string; name: string; dev: boolean } | null = null;
  @state() private running: readonly RunningSprout[] = [];
  @query("croft-stage") private stage!: CroftStage;
  @query("croft-companion-area") private companionArea!: CroftCompanionArea | null;
  private lifecycle: Lifecycle = appLifecycle;
  private sproutsPort: Sprouts = appSprouts;
  private calls: Calls = appCalls;
  private permissions!: Permissions;
  private settingsButtons!: SettingsButtons;
  /** Counts what sprouts' settings did, so Settings reads their buttons' status text again. */
  @state() private settingsTick = 0;
  private sidecars: Sidecars = appSidecars;
  /** The helpers sprouts show in the status bar, with Start and Stop. */
  private sidecarItems: SidecarItems = appSidecarItems;
  private api: Api = appApi;
  @state() private status: StatusData = emptyStatus;
  /** Whether the status bar is shown (Settings › General). */
  @state() private statusBarShown = true;
  /** The sprout switcher: the round button or the floating bar (FR-66). */
  @state() private switcherKind: "button" | "bar" = "button";
  @state() private companionNames = false;
  @query("croft-switcher-bar") private switcherBar!: CroftSwitcherBar | null;
  private login: Login = appLogin;
  /** "Start Croft at login" (Settings › General): what the user chose, and whether it's offered. */
  @state() private startAtLogin = false;
  @state() private startAtLoginSupported = false;
  /** Questions waiting for an answer; the first is on screen. */
  @state() private asks: readonly PermissionAsk[] = [];
  private openers: Openers = noOpeners;
  private ui: Ui = noUi;
  /** The tab strips sprouts sent (`ui.setTabs`), by `field\nsprout`. */
  @state() private sproutTabs: ReadonlyMap<string, SproutTabs> = new Map();
  @state() private uiAsks: readonly UiAsk[] = [];
  @state() private fullScreen = false;
  /** Jobs the API runs and progress items sprouts show, which the status bar lists together. */
  private apiJobs: StatusData["jobs"] = [];
  private readonly progress = new Map<string, StatusData["jobs"][number]>();
  private readonly statusItems = new Map<string, StatusData["items"][number]>();
  /** The sprout whose parts are being configured. */
  @state() private configuring: string | null = null;
  /** Bumped when sprouts change, for the Sprouts page. */
  @state() private revision = 0;
  private controller!: Controller;
  /** The field and project the stage was last asked for. */
  private stageAt = { field: "", project: null as string | null, sprout: null as string | null };
  /** Each dock sprout's version and parts, so the stage can tell when its views are stale. */
  private shapes: ReadonlyMap<string, string> = new Map();
  /** The field whose dock has been read. */
  private dockField = "";
  @query("croft-sprout-button") private sproutButton!: CroftSproutButton | null;
  private dockPort: Dock = appDock;
  private readonly badges = new BadgeStore();
  private lastFocused: string | null = null;
  @query("croft-onboarding") private onboarding!: CroftOnboarding | null;
  @query("croft-toasts") private toasts!: CroftToasts;
  @query("croft-palette") private palette!: CroftPalette;
  private notices!: Notices;
  @query("croft-title-bar") private titleBar!: CroftTitleBar;

  private readonly core: Core = getCore();
  private readonly usage: Usage = inApp ? appUsage : createFakeUsage();
  private installer: Installer = appInstaller;
  private readonly layout: Layout = getLayout();
  private readonly looks: Looks = inApp ? appLooks : createFakeLooks();
  @state() private iconLook: IconLook = defaultLook;
  private projects: Projects = inApp ? appProjects : noProjects;
  private readonly keymapPort: Keymap = inApp ? appKeymap : createFakeKeymap();
  private readonly agentsPort: Agents = inApp ? appAgents : createFakeAgents();
  private readonly companionsPort: Companions = inApp ? appCompanions : createFakeCompanions();
  @state() private companions: CompanionsView = NO_COMPANIONS;
  private readonly menuPort: AppMenu = inApp ? appMenu : createFakeMenu();
  @state() private menus: readonly Menu[] = [];

  private readonly doubleShift = createDoubleShift();

  /** Shift pressed twice with the focus outside the sprout's views: the sprout hears it (FR-71). */
  private readonly onKeyUp = (event: KeyboardEvent): void => {
    this.doubleShift.up(event, performance.now());
  };

  private readonly onKeyDown = (event: KeyboardEvent): void => {
    if (
      this.doubleShift.down(event, performance.now()) &&
      !this.settingsWindow &&
      !this.toolWindow &&
      this.focused &&
      this.field
    ) {
      void this.ui.doubleShift(this.field.id, this.focused).catch(() => {});
    }
    if (event.key === "Escape" && this.fullScreen) {
      event.preventDefault();
      void this.ui.exitFullScreen();
      return;
    }
    if (this.settingsWindow) {
      if (event.key === "Escape" && escLeavesPage(escContext(event))) {
        event.preventDefault();
        void this.chrome?.close();
      }
      return;
    }
    // Esc leaves a full page the way Back does, unless something inside has the key (#302).
    if (this.settingsPage && !this.takeover && escLeavesPage(escContext(event))) {
      event.preventDefault();
      this.settingsPage = null;
      return;
    }
    const shortcut = shortcutFor(event, this.chrome?.mac ?? false);
    if (shortcut && this.dockShortcut(shortcut)) {
      event.preventDefault();
      return;
    }
    if (shortcut !== "nextRegion" && shortcut !== "previousRegion") return;
    const regions = new Map<string, HTMLElement>();
    const button = this.sproutButton?.shadowRoot;
    for (const root of [this.renderRoot, this.titleBar.renderRoot, button]) {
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
    window.addEventListener("keyup", this.onKeyUp);
    window.addEventListener("blur", () => this.doubleShift.reset());
    window.addEventListener("pointerdown", () => this.doubleShift.reset());
    if (!inApp) {
      const installed: Record<string, InstalledSprout[]> = {};
      if (!flags.has("first")) {
        this.projects = await demoProjects(this.core);
        if (flags.has("samples")) {
          installed.software = [
            ["srctool.sample-notes", "Notes", "list", "preview"],
            ["srctool.sample-clock", "Clock", "clock"],
          ].map(([id = "", name = "", ...parts]) => ({
            id,
            name,
            version: "0.0.0",
            dev: false,
            parts,
          }));
        } else if (!flags.has("empty")) {
          installed.software = ["Graft", "Pollen", "Tend"].map((name) => ({
            id: `acme.${name.toLowerCase()}`,
            name,
            version: "0.2.0",
            dev: false,
            parts: ["main"],
          }));
        }
      } else this.projects = createFakeProjects();
      this.installer = createFakeInstaller(installed);
      this.lifecycle = createFakeLifecycle(
        {
          "acme.tend": { hooks: false },
          "srctool.sample-notes": { folder: "sample-notes" },
          "srctool.sample-clock": { folder: "sample-clock", scope: "field" },
        },
        600,
        (field, sprout) => [
          ...(installed[field]?.find((s) => s.id === sprout)?.parts ?? []),
          ...(flags.has("areas") ? ["history", "sync"] : []),
        ],
      );
      const fakeDock = createFakeDock(installed);
      this.dockPort = fakeDock;
      const fakeSprouts = createFakeSprouts(installed, () => fakeDock.changed());
      fakeDock.onUninstall(fakeSprouts.forget);
      this.sproutsPort = fakeSprouts;
      this.calls = createFakeCalls();
      Object.assign(window, {
        croftInstaller: this.installer,
        croftBadges: this.badges,
        croftLifecycle: this.lifecycle,
      });
    }
    this.flow = (await this.core.fieldsList()).length === 0 ? "first" : null;
    this.stageSizes = await this.layout.stageSizes();
    this.statusBarShown = await this.layout.statusBar();
    this.switcherKind = await this.layout.switcher();
    this.companionNames = await this.layout.companionNames();
    await this.looks.watch((look) => {
      this.iconLook = look;
    });
    // A settings file that can't be read must not stop the window: the default look stays.
    this.iconLook = await this.looks.get().catch(() => defaultLook);
    if (!inApp) this.login = createFakeLogin();
    try {
      const login = await this.login.state();
      this.startAtLogin = login.on;
      this.startAtLoginSupported = login.supported;
    } catch {
      this.startAtLoginSupported = false;
    }
    const chrome = await getWindowChrome();
    this.version = (await this.core.appInfo()).version;
    this.notices = inApp ? appNotices(chrome.label) : createFakeNotices();
    // Lets `pnpm shell:dev` and the browser tests play a sprout or the host posting.
    if (!inApp) Object.assign(window, { croftNotices: this.notices });
    this.settingsButtons = inApp ? appSettingsButtons : createFakeSettingsButtons();
    if (!inApp) {
      const fake = createFakeSidecarItems();
      this.sidecarItems = fake;
      Object.assign(window, { croftSidecarItems: fake });
    }
    if (chrome.label === "setup") this.isSetup = true;
    if (inApp) this.permissions = appPermissions(chrome.label);
    else {
      const fake = createFakePermissions();
      this.permissions = fake;
      Object.assign(window, { croftPermissions: fake });
    }
    await this.menuPort.watch((id) => void this.hostCommand(id));
    if (inApp) {
      const { events } = await import("./bindings.ts");
      await events.keymapChanged.listen(() => void this.syncMenu());
      // A sprout showed or hid its companion (`companions.show`): read what shows beside it again.
      await events.companionsChanged.listen(({ payload }) => {
        if (payload.field !== this.field?.id) return;
        // A sprout moved itself to its companion or back (`companions.dock`, `openWorkbench`).
        if (payload.focus_previous) this.focusSprout(this.lastFocused);
        else if (payload.focus_sprout) this.focusSprout(payload.focus_sprout);
        void this.syncCompanions();
      });
      // A dev sprout was saved: its views are made again from the folder (L2-21).
      await events.sproutDevChanged.listen(
        ({ payload }) => void this.controller?.reload(payload.sprout),
      );
    }
    await this.permissions.watch((ask) => {
      this.asks = [...this.asks, ask];
    });
    if (!inApp) {
      const fake = createFakeSidecars();
      this.sidecars = fake;
      Object.assign(window, { croftSidecars: fake });
      this.api = noApi;
    }
    await this.watchSidecars();
    await this.watchApi();
    await this.watchOpeners(chrome.label);
    await this.watchUi(chrome.label);
    this.chrome = chrome;
    await this.updateComplete;
    if (this.settingsWindow) {
      await this.startSettingsWindow();
      return;
    }
    if (this.toolWindow) {
      await this.startToolWindow();
      return;
    }
    if (inApp) await this.serveSettings();
    await this.notices.watch((toast) => {
      if (toast) this.toasts.show(toast);
      void this.titleBar.center.refresh();
    });
    await chrome.onDrag((drag) => void this.dragged(drag));
    await this.dockPort.watch(() => void this.refreshSprouts());
    await chrome.onClose(() =>
      // A sprout that doesn't answer can't keep the window open.
      Promise.race([
        this.controller?.saveAll().catch(() => {}) ?? Promise.resolve(),
        new Promise<void>((done) => setTimeout(done, CLOSE_WAIT_MS)),
      ]),
    );
    // Smoke tests wait for this, so only say it when a Camouflage component really drew itself
    // in this webview (the open Camouflage check on WebView2 and WebKitGTK, Overview > Risks).
    if (await this.camoRendered()) await this.core.shellReady();
    else console.error("croft: a Camouflage component did not render");
  }

  override disconnectedCallback(): void {
    window.removeEventListener("keydown", this.onKeyDown);
    window.removeEventListener("keyup", this.onKeyUp);
    super.disconnectedCallback();
  }

  private async camoRendered(): Promise<boolean> {
    await this.titleBar.updateComplete;
    // The first start has no field menu; onboarding's own button stands in for it.
    const owner: LitElement | null = this.titleBar.fieldMenu ?? this.onboarding;
    await owner?.updateComplete;
    const button = owner?.renderRoot.querySelector("camo-icon-button, camo-button") as
      | (HTMLElement & { updateComplete?: Promise<unknown> })
      | null;
    if (!button || !customElements.get(button.localName)) return false;
    // No requestAnimationFrame here: it never fires in an occluded window, and
    // getBoundingClientRect forces the layout it needs.
    await button.updateComplete;
    const box = button.getBoundingClientRect();
    return box.width > 0 && box.height > 0;
  }

  private async refreshSprouts(): Promise<void> {
    const field = this.field?.id;
    const sprouts = field ? await this.installer.inField(field) : [];
    const dock = field ? await this.dockPort.state(field) : emptyDock;
    // The window moved to another field while these were read.
    if (field !== this.field?.id) return;
    this.sprouts = sprouts;
    this.dockField = field ?? "";
    this.dock = dock;
    if (
      !dock.items.some((i) => i.id === this.focused) &&
      this.focused !== this.controller?.focusedWindowSprout
    ) {
      this.focused = null;
    }
    this.revision += 1;
    this.shapes = new Map(
      sprouts
        .filter((s) => dock.items.some((i) => i.id === s.id))
        .map((s) => [s.id, `${s.version}:${s.parts.join(",")}`]),
    );
    await this.controller?.sync(this.shapes);
  }

  /** Makes the frames follow the field, the project and the focused sprout. */
  private async syncStage(): Promise<void> {
    if (!this.stage) return;
    if (!this.controller) {
      this.controller = new Controller(this.lifecycle, this.stage, () => void this.stageChanged());
      void this.controller.sync(this.shapes);
    }
    const field = this.field?.id ?? "";
    const project = this.projectsState.active;
    const before = this.stageAt;
    if (!field) return;
    const moved = field !== before.field || project !== before.project;
    // A project isn't arrived at until the dock is read: only then can its sprout be focused.
    const arrived = this.dockField === field;
    // A field whose dock was read after the window moved still has to choose its sprout.
    const unchosen =
      arrived && this.focused === null && this.folderSheet === null && this.dock.items.length > 0;
    if (!moved && this.focused === before.sprout && !unchosen) return;
    this.stageAt = { field, project: arrived ? project : null, sprout: this.focused };
    // NFR-3: from the project changing to its focused sprout's view being shown.
    const switching = arrived && project !== null && project !== before.project;
    if (switching) performance.mark("croft:project-switch");
    // Opening a field or a project always shows a sprout (FR-62): the one that was on, else the
    // first; with no project a sprout that needs one gives way to one that needs none.
    if (arrived && (moved || this.focused === null)) {
      const remembered = (await this.lifecycle.remembered(field, project)) ?? this.focused;
      const pick = sproutToShow(remembered, this.dock.items, project !== null);
      this.folderSheet = pick.sheet;
      if (pick.sprout && pick.sprout !== this.focused) {
        this.focused = pick.sprout;
        this.stageAt = { field, project, sprout: pick.sprout };
      }
    }
    await this.controller.show(field, project, this.focused);
    if (switching) performance.measure("croft:project-restored", "croft:project-switch");
  }

  private get liveMemory(): ReadonlyMap<string, number> {
    return new Map(
      this.running.filter((r) => r.state === "live").map((r) => [r.id.split("\n")[0] ?? "", r.mb]),
    );
  }

  /** Helpers stopping and starting, and what their sprouts publish, go to the stage (FR-12). */
  private async watchSidecars(): Promise<void> {
    await this.sidecars.watch(
      (status) => {
        this.stage?.sidecarChanged(status);
        void this.loadSidecarItems();
      },
      ({ field, sprout, topic, payload }) => this.deliver(field, sprout, topic, payload),
    );
    // A window that opens late still shows a helper that is already down.
    for (const status of await this.sidecars.state()) this.stage?.sidecarChanged(status);
  }

  /** The user ticked or cleared "Start Croft at login": the system follows, or the box goes back. */
  private async chooseStartAtLogin(on: boolean): Promise<void> {
    try {
      await this.login.setStartAtLogin(on);
      this.startAtLogin = on;
    } catch (error) {
      console.error("croft: couldn't change the login item", error);
      void this.notices.post("error", "Croft couldn’t change whether it starts at login.");
      this.startAtLogin = !on;
      // The box already changed on screen: show the real state again.
      this.requestUpdate();
    }
  }

  /** The status bar's helper rows: read again when the field, a sprout's settings or a helper changes. */
  private async loadSidecarItems(): Promise<void> {
    const field = this.field?.id;
    const sidecars = field ? await this.sidecarItems.list(field).catch(() => []) : [];
    if (this.field?.id !== field) return;
    this.status = { ...this.status, sidecars };
  }

  /** Start or Stop on a helper row. */
  private async actOnSidecar(action: "start" | "stop", sprout: string): Promise<void> {
    const field = this.field?.id;
    if (!field) return;
    try {
      await this.sidecarItems[action](field, sprout);
    } catch (error) {
      console.error(`croft: couldn't ${action} a helper`, error);
      void this.notices.post("error", `Croft couldn’t ${action} that helper.`);
    }
    await this.loadSidecarItems();
  }

  /** `openers.open` ends here: the chosen sprout is shown and handed the resource (ADR-67). */
  private async watchOpeners(label: string): Promise<void> {
    this.openers = inApp ? appOpeners(label) : noOpeners;
    await this.openers.watch((handoff) => {
      void (async () => {
        let handled = false;
        try {
          if (
            handoff.field === this.field?.id &&
            this.dock.items.some((i) => i.id === handoff.sprout)
          ) {
            this.focusSprout(handoff.sprout);
            handled =
              (await this.stage?.handle(handoff.field, handoff.sprout, handoff.params)) ?? false;
          }
        } catch (error) {
          console.error("croft: couldn't hand a resource to a sprout", error);
        }
        if (!handled) void this.notices.post("warning", "That sprout couldn’t open the file.");
        await this.openers.answer(handoff.id, handled);
      })();
    });
  }

  /** The user used the strip of the sprout in front: it is told, and decides what changes. */
  private tabEvent(kind: "activated" | "closed" | "requested", id?: string): void {
    const field = this.field?.id;
    if (!field || !this.focused) return;
    void this.ui.tabEvent(field, this.focused, kind, id).catch(() => {});
  }

  /** What the bar shows: the sprout in front and the companion beside it (FR-63). */
  private statusInFront(): StatusData {
    const shown = this.companions.rail.find((c) => c.key === this.companions.shown);
    return statusFor(this.status, this.field?.id, [this.focused, shown?.sprout]);
  }

  /** The status bar lists API jobs, sprouts' progress items and their status items. */
  private showStatus(): void {
    this.status = {
      ...this.status,
      items: [...this.statusItems.values()],
      jobs: [...this.apiJobs, ...this.progress.values()],
    };
  }

  /** `ui` (L2-4e): toasts, badges, progress and status items arrive; questions wait for the user. */
  private async watchUi(label: string): Promise<void> {
    this.ui = inApp ? appUi(label) : noUi;
    await this.ui.watch(
      (ask) => {
        if (ask.kind !== "fullScreen") {
          this.uiAsks = [...this.uiAsks, ask];
          return;
        }
        // The view must be the one on screen and in focus.
        const here = this.stageAt;
        const may =
          ask.params.on === false
            ? this.fullScreen
            : here.field === ask.field && this.focused === ask.sprout && !document.hidden;
        void this.ui.answer(ask.id, may ? {} : null);
      },
      (shown) => this.uiShown(shown),
      (on) => {
        this.fullScreen = on;
      },
    );
  }

  private uiShown({ field, sprout, kind, params }: UiShown): void {
    const text = (key: string): string | undefined =>
      typeof params[key] === "string" ? (params[key] as string) : undefined;
    if (kind === "tabs") {
      this.sproutTabs = new Map(this.sproutTabs).set(tabsKey(field, sprout), readTabs(params));
    } else if (kind === "notify") {
      const level = text("level") as "info" | "success" | "warning" | "error";
      void this.notices.post(level, text("message") ?? "", text("title"));
    } else if (kind === "badge") {
      const count = typeof params.count === "number" ? params.count : undefined;
      this.badges.set(sprout, {
        ...(count === undefined ? {} : { count }),
        ...(params.dot === true ? { dot: true } : {}),
      });
    } else if (kind === "progress") {
      const key = `${field}\n${sprout}\n${text("id") ?? ""}`;
      if (params.done === true) this.progress.delete(key);
      else {
        this.progress.set(key, {
          id: key,
          title: text("title") ?? "",
          ...(typeof params.fraction === "number" ? { fraction: params.fraction } : {}),
        });
      }
      this.showStatus();
    } else {
      const key = `${field}\n${sprout}\n${text("id") ?? ""}`;
      if (params.hidden === true || !text("text")) this.statusItems.delete(key);
      else {
        const tooltip = text("tooltip");
        this.statusItems.set(key, {
          id: key,
          text: text("text") ?? "",
          ...(tooltip === undefined ? {} : { tooltip }),
        });
      }
      this.showStatus();
    }
  }

  /** What a sprout published goes to its workbench views and to its companions. */
  private deliver(field: string, sprout: string, topic: string, payload: unknown): void {
    this.stage?.deliver(field, sprout, topic, payload);
    this.companionArea?.deliver(field, sprout, topic, payload);
  }

  /** What the plugin API tells sprouts, and the jobs it runs, which the status bar shows. */
  private async watchApi(): Promise<void> {
    const showJobs = async (): Promise<void> => {
      const jobs = await this.api.running();
      this.apiJobs = jobs.map((job) => ({
        id: job.token,
        title: job.title,
        cancellable: job.cancellable,
        ...(job.fraction === null ? {} : { fraction: job.fraction }),
      }));
      this.showStatus();
    };
    await this.api.watch(
      ({ field, sprout, method, params, from }) => {
        if (method === "events.event") {
          // The publisher's own views were told when it published.
          if (from === sprout) return;
          const { topic, payload } = params as { topic: string; payload: unknown };
          this.deliver(field, sprout, topic, payload);
        } else {
          if (method === "settings.changed") this.settingsTick++;
          this.stage?.notify(field, sprout, method, params);
          // A companion's frame is the companion area's, not the stage's (#249).
          this.companionArea?.notify(field, sprout, method, params);
        }
      },
      () => void showJobs().catch(() => {}),
    );
    await showJobs();
  }

  private recover(action: RecoveryAction, field: string, sprout: string): void {
    this.sidecars.act(action, field, sprout).catch((error: unknown) => {
      console.error("croft: couldn't recover the helper", error);
      void this.notices.post("error", "Croft couldn’t do that to the helper.");
    });
  }

  private async stageChanged(): Promise<void> {
    this.liveSprouts = this.controller.liveCount;
    const focused = this.controller.focused;
    this.running = (await this.lifecycle.running()).map((row) => {
      const companion = row.instance.companion
        ? this.companions.rail.find(
            (c) => c.key === `${row.instance.sprout}/${row.instance.companion}`,
          )
        : undefined;
      return {
        id: keyOf(row.instance),
        // A companion is its own row: the sprout's name and the companion's title.
        name: row.instance.companion
          ? `${companion?.sprout_name ?? row.instance.sprout}: ${companion?.title ?? row.instance.companion}`
          : this.controller.nameOf(row.instance),
        state: row.state === "frozen" ? "frozen" : "live",
        mb: row.mb,
        alwaysLive: row.always_live,
        // The shown companion can't be frozen or stopped from here, like the focused sprout.
        focused: row.instance.companion
          ? row.state === "active"
          : focused !== null && keyOf(focused.instance) === keyOf(row.instance),
      };
    });
    if (inApp && !this.settingsWindow) {
      await this.relay("running", { live: this.liveSprouts, running: this.running });
    }
  }

  override updated(changed: Map<PropertyKey, unknown>): void {
    void this.syncStage().catch((error) => {
      console.error("croft: couldn't show the sprout", error);
      void this.notices.post("error", "This sprout couldn’t be opened.");
    });
    // The look is applied by now, so the frames read the new tokens.
    if (changed.has("field") || changed.has("settingsTick")) void this.loadSidecarItems();
    if (changed.has("field")) {
      this.stage?.themeChanged();
      this.companionArea?.themeChanged();
    }
    if (["field", "focused", "projectsState", "dock"].some((k) => changed.has(k))) {
      void this.syncCompanions();
    }
    if (["field", "focused", "projectsState", "dock", "flow"].some((k) => changed.has(k))) {
      void this.syncMenu();
    }
  }

  /** The menu follows the field, the focused sprout and whether a project is open (ADR-51). */
  private async syncMenu(): Promise<void> {
    if (!this.field || this.flow === "first") {
      this.menus = [];
      return;
    }
    try {
      this.menus = await this.menuPort.sync(
        this.field.id,
        this.focused,
        this.projectsState.active !== null,
      );
    } catch (error) {
      console.error("croft: couldn't build the menu", error);
    }
  }

  /** An item of the app menu: the host delivers a sprout's, and answers Croft's own here. */
  private async runMenu(id: string): Promise<void> {
    if (this.field) await this.menuPort.run(this.field.id, id);
  }

  /** Croft's own menu commands that the palette doesn't already run. */
  private async hostCommand(id: string): Promise<void> {
    if (this.settingsWindow) return;
    const [, area, rest] = id.split(".");
    const target = id.split(":").slice(1).join(":");
    if (id === "croft.palette.open") await this.palette.show();
    else if (id === "croft.project.quickSwitch") this.titleBar.trigger("quickSwitch");
    else if (id === "croft.field.switch") this.titleBar.trigger("fieldSwitcher");
    else if (id === "croft.settings.keymap") this.openSettings("keymap");
    else if (id === "croft.app.quit" || id === "croft.window.close") await this.chrome?.close();
    else if (id === "croft.sprout.next") this.dockShortcut("nextSprout");
    else if (id === "croft.sprout.previous") this.dockShortcut("previousSprout");
    else if (id === "croft.sprout.last") this.dockShortcut("lastSprout");
    else if (area === "sprout" && rest?.startsWith("focus:")) this.focusSprout(target);
    else if (area === "sprout" && rest?.startsWith("settings:")) this.openSettings("sprouts");
    else if (area === "sprout" && rest?.startsWith("configure:")) this.configuring = target;
    else if (area === "sprout" && rest?.startsWith("restart:") && this.field) {
      await (await import("./bindings.ts")).commands.sidecarRestart(this.field.id, target);
    } else await this.choose({ kind: "command", id });
  }

  private focusSprout(id: string | null | undefined): void {
    if (!id || this.flow || !this.dock.items.some((i) => i.id === id)) return;
    if (id !== this.focused) this.lastFocused = this.focused;
    this.focused = id;
    this.settingsPage = null;
  }

  /** `mod+1…9`, `mod+alt+]`, `[` and `;`, and `mod+shift+D` for the picker (Keymap). */
  private dockShortcut(shortcut: Shortcut): boolean {
    const ids = this.dock.items.map((i) => i.id);
    if (!ids.length || this.flow === "first") return false;
    if (shortcut === "showSprouts") {
      if (this.switcherKind === "bar") this.switcherBar?.summon();
      else void this.sproutButton?.show(); // null while the button is hidden
    } else if (shortcut === "nextSprout") this.focusSprout(neighbour(ids, this.focused, 1));
    else if (shortcut === "previousSprout") this.focusSprout(neighbour(ids, this.focused, -1));
    else if (shortcut === "lastSprout") this.focusSprout(this.lastFocused);
    else if (shortcut.startsWith("sprout:")) this.focusSprout(ids[Number(shortcut.slice(7)) - 1]);
    else return false;
    return true;
  }

  private async saveDock(prefs: DockPrefs): Promise<void> {
    if (!this.field) return;
    const place = (id: string): number => prefs.order.indexOf(id);
    // Show the change at once; the core applies the same order when it is read again.
    this.dock = {
      prefs,
      items: prefs.order.length
        ? [...this.dock.items].sort((a, b) => place(a.id) - place(b.id))
        : this.dock.items,
    };
    await this.dockPort.save(this.field.id, prefs);
  }

  private async dockAction(action: DockAction): Promise<void> {
    if (action.kind === "add") await this.install(await this.installer.pick());
    else if (action.kind === "focus") this.focusSprout(action.id);
    else if (action.kind === "show") this.openSettings("sprouts");
    else if (action.kind === "configure") this.configuring = action.id;
    else if (action.kind === "disable") {
      if (this.field) await this.dockPort.disable(this.field.id, action.id);
    } else this.uninstalling = this.dock.items.find((i) => i.id === action.id) ?? null;
  }

  private async sproutsAction(action: SproutsAction): Promise<void> {
    if (action.kind === "install") await this.install(await this.installer.pick());
    else if (action.kind === "installFolder") await this.install(await this.installer.pickFolder());
    else if (action.kind === "configure") this.configuring = action.id;
    else if (action.kind === "reload") await this.controller?.reload(action.id);
    else if (action.kind === "uninstall") this.uninstalling = action;
    else if (this.field) await this.dockPort.disable(this.field.id, action.id);
  }

  private configureDialog() {
    if (!this.configuring || !this.field) return nothing;
    return html`<croft-configure
      .sprouts=${this.sproutsPort}
      field=${this.field.id}
      sprout=${this.configuring}
      @croft-configure-close=${() => {
        this.configuring = null;
      }}
    ></croft-configure>`;
  }

  /** H18, over whatever the window shows. */
  private permissionPrompt() {
    const [ask] = this.asks;
    if (!ask) return nothing;
    return html`<croft-permission-prompt
      .ask=${ask}
      @croft-permission-answer=${(e: CustomEvent<{ id: number; answer: PermissionAnswer }>) => {
        this.asks = this.asks.filter((a) => a.id !== e.detail.id);
        void this.permissions.answer(e.detail.id, e.detail.answer);
      }}
    ></croft-permission-prompt>`;
  }

  /** What a sprout asked the host to draw and wait on (L2-4e). */
  private uiPrompt() {
    const [ask] = this.uiAsks;
    if (!ask) return nothing;
    return html`<croft-ui-ask
      .ask=${ask}
      @croft-ui-answer=${(e: CustomEvent<{ id: number; answer: unknown }>) => {
        this.uiAsks = this.uiAsks.filter((a) => a.id !== e.detail.id);
        void this.ui.answer(e.detail.id, e.detail.answer);
      }}
    ></croft-ui-ask>`;
  }

  /** The way out of full screen, drawn by the host, never by the view. */
  private fullScreenHint() {
    if (!this.fullScreen) return nothing;
    return html`<button
      type="button"
      style="position:fixed;top:8px;left:50%;translate:-50% 0;z-index:2000;padding:4px 12px;border-radius:12px;border:0;font:inherit;font-size:12px;opacity:0.85;cursor:pointer"
      @click=${() => void this.ui.exitFullScreen()}
    >
      Esc to exit full screen
    </button>`;
  }

  /** H15: installing into the field on screen is a dialog over it, not a page. */
  private installDialog() {
    if (this.flow !== "install") return nothing;
    return html`<camo-dialog open aria-label="Install a sprout" @camo-close=${() => void this.finishFlow()}>
      ${this.onboardingFlow()}
    </camo-dialog>`;
  }

  private onboardingFlow() {
    return html`<croft-onboarding
      .core=${this.core}
      .installer=${this.installer}
      .projects=${this.projects}
      .mode=${this.flow}
      .setup=${this.isSetup}
      .backTo=${this.dock.items.find((i) => i.id === this.focused)?.name ?? ""}
      .field=${this.field}
      @croft-onboarding-done=${() => void this.finishFlow()}
    ></croft-onboarding>`;
  }

  /** A flow that takes the whole workbench: onboarding or a new field. */
  private get takeover(): boolean {
    return this.flow !== null && this.flow !== "install";
  }

  private async uninstall(sprout: { id: string }): Promise<void> {
    this.uninstalling = null;
    try {
      await this.dockPort.uninstall(sprout.id);
    } catch (error) {
      await this.notices.post("error", (error as { message: string }).message, "Uninstall");
    }
  }

  private uninstallDialog() {
    const sprout = this.uninstalling;
    if (!sprout) return nothing;
    const cancel = (): void => {
      this.uninstalling = null;
    };
    const say = uninstallText(sprout);
    return html`<camo-dialog open title=${say.title} message=${say.message} @camo-close=${cancel}>
      <camo-button
        slot="dismiss"
        appearance="ghost"
        text="Cancel"
        autofocus
        @click=${cancel}
      ></camo-button>
      <camo-button
        slot="confirm"
        tone="error"
        text=${say.confirm}
        @click=${() => void this.uninstall(sprout)}
      ></camo-button>
    </camo-dialog>`;
  }

  /** The button appears once the field has two or more sprouts with a workbench (Container, #301). */
  private dockView() {
    if (!showsSproutButton(this.dock.items.length) || this.flow === "first") return nothing;
    if (this.switcherKind === "bar") return nothing;
    return html`<croft-sprout-button
      .items=${this.dock.items}
      .prefs=${this.dock.prefs}
      .focused=${this.takeover || this.settingsPage ? null : this.focused}
      .badges=${this.badges}
      .look=${this.iconLook}
      .reserveRight=${this.companions.rail.length && this.field ? RAIL_RESERVE : 0}
      @croft-dock-action=${(e: CustomEvent<DockAction>) => void this.dockAction(e.detail)}
      @croft-dock-prefs=${(e: CustomEvent<DockPrefs>) => void this.saveDock(e.detail)}
    ></croft-sprout-button>`;
  }

  /** The project switcher and tree exist to serve sprouts (Container). */
  private get hasSprouts(): boolean {
    return this.sprouts.length > 0;
  }

  /** Whether Croft's projects show: not while the sprout in front says it needs none. */
  private get projectsShown(): boolean {
    return this.dock.items.find((i) => i.id === this.focused)?.needsProject !== false;
  }

  /** The window is the first-setup wizard (FR-64): only the wizard shows until it is done. */
  private isSetup = flags.has("setup");
  /** This window is Settings (FR-65): only the settings page, for the field it was opened from. */
  private settingsWindow = flags.has("settings");
  /** This window is a sprout's tool window (FR-68): one view of one sprout, nothing else of Croft. */
  private toolWindow = flags.has("tool");

  private async finishFlow(): Promise<void> {
    if (this.isSetup && inApp) {
      // The host shows the main window on the field this one made, and closes this one.
      await (await import("./bindings.ts")).commands.setupFinish();
      return;
    }
    this.flow = null;
    await this.titleBar.refresh();
    await this.refreshSprouts();
    // Onboarding ends on the first sprout, once there is a project for it to work on.
    if (this.projectsState.active && !this.settingsPage) {
      this.focusSprout(this.focused ?? this.dock.items[0]?.id);
    }
  }

  /** Starts a flow with these files, or adds them to the one on screen. */
  private async install(paths: readonly string[]): Promise<void> {
    if (!paths.length) return;
    if (!this.flow) {
      if (!this.field) {
        await this.notices.post("info", "Make or pick a field first, then install into it.");
        return;
      }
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
          : kinds.includes("folder") && this.hasSprouts && this.projectsShown
            ? "Drop on the title bar to open the folder"
            : "";
      return;
    }
    this.dragLabel = "";
    const folders = drag.paths.filter((_, i) => kinds[i] === "folder");
    if (installs.length) {
      if (kinds.includes("field") && !this.flow) this.flow = "new";
      await this.install(installs);
    } else if (
      folders.length &&
      drag.y <= 36 &&
      this.hasSprouts &&
      this.projectsShown &&
      !this.flow
    ) {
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
    else if (!(await this.titleBar.runCommand(choice.id))) {
      if (choice.id === "croft.settings.memory") this.openSettings("memory");
      else if (choice.id === "croft.settings.open") this.openSettings("look");
      else if (choice.id === "croft.sprout.add") await this.install(await this.installer.pick());
      else if (choice.id === "croft.sprout.manage") this.openSettings("sprouts");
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
    // A sprout that needs a folder and none is open: Croft asks for one (FR-62).
    const asking = this.dock.items.find((i) => i.id === this.folderSheet);
    if (asking) {
      return html`<div class="welcome" data-folder-sheet>
        <p>Open a folder to use ${asking.name}.</p>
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
      </div>`;
    }
    return html`<p>No sprout focused.</p>`;
  }

  /** Whether the focused sprout's views are what the main area shows. */
  private get showingSprout(): boolean {
    return this.focused !== null && !this.takeover && !this.settingsPage;
  }

  /** The workbench with the companion area and rail beside it (FR-48, ADR-54). */
  private beside() {
    const shown = this.companions.rail.find((c) => c.key === this.companions.shown) ?? null;
    const ready = this.field !== null && !this.takeover && !this.settingsPage;
    return html`<div class="beside">
      ${this.workbench()}
      ${
        ready
          ? html`<croft-companion-area
                .shown=${shown}
                .field=${this.field?.id ?? ""}
                .project=${this.projectsState.active}
                .collapsed=${this.companions.mode === "collapsed"}
                .keepOpen=${this.companions.keep_open}
                .lifecycle=${this.controller ?? null}
                .width=${this.companions.width}
                .calls=${this.calls}
                @croft-companion-change=${(e: CustomEvent<CompanionChange>) =>
                  void this.changeCompanion(e.detail)}
              ></croft-companion-area>
              <croft-companion-rail
                .look=${this.iconLook}
                .names=${this.companionNames}
                .rail=${this.companions.rail}
                .shown=${this.companions.shown}
                @croft-companion-change=${(e: CustomEvent<CompanionChange>) =>
                  void this.changeCompanion(e.detail)}
              ></croft-companion-rail>`
          : nothing
      }
    </div>`;
  }

  /** What shows beside the focused sprout follows the integrations and what the project kept. */
  private async syncCompanions(): Promise<void> {
    if (!this.field) {
      this.companions = NO_COMPANIONS;
      return;
    }
    try {
      this.companions = await this.companionsPort.view(
        this.field.id,
        this.projectsState.active,
        this.focused,
      );
      this.companionArea?.forget(new Set(this.companions.rail.map((c) => c.key)));
    } catch (error) {
      console.error("croft: couldn't read the companions", error);
    }
  }

  private async changeCompanion(change: CompanionChange): Promise<void> {
    if (!this.field) return;
    try {
      this.companions = await this.companionsPort.change(
        this.field.id,
        this.projectsState.active,
        this.focused,
        change,
      );
    } catch (error) {
      console.error("croft: couldn't change the companion", error);
    }
  }

  /**
   * The main area: onboarding or an install, the Settings tab, or the focused sprout. The stage
   * is always there, hidden or not, so its frames are never made again.
   */
  private workbench() {
    return html`<main
      data-region="main"
      tabindex="-1"
      aria-label="Workbench"
      ?data-sprout=${this.showingSprout}
    >
      ${
        this.switcherKind === "bar" && this.showingSprout
          ? html`<croft-switcher-bar
              .items=${this.dock.items}
              .focused=${this.focused}
              .badges=${this.badges}
              .look=${this.iconLook}
              ?fullScreen=${this.fullScreen}
              @croft-dock-action=${(e: CustomEvent<DockAction>) => void this.dockAction(e.detail)}
            ></croft-switcher-bar>`
          : nothing
      }
      <croft-stage
        .sizes=${this.stageSizes}
        @croft-stage-resize=${(e: CustomEvent<{ area: StageArea; size: number }>) => {
          this.stageSizes = { ...this.stageSizes, [e.detail.area]: e.detail.size };
          void this.layout.setStageSize(e.detail.area, e.detail.size);
        }}
        ?hidden=${!this.showingSprout}
        .calls=${this.calls}
        .activeProject=${this.projectsState.active}
        @croft-sidecar-action=${(
          e: CustomEvent<{ action: RecoveryAction; field: string; sprout: string }>,
        ) => this.recover(e.detail.action, e.detail.field, e.detail.sprout)}
      ></croft-stage>
      ${
        this.takeover
          ? this.onboardingFlow()
          : this.settingsPage
            ? this.settingsView()
            : this.showingSprout
              ? nothing
              : this.welcomeTab()
      }
    </main>`;
  }

  /** The Settings page, in the main window or, for the app, in its own window (FR-65). */
  private settingsView() {
    return html`<croft-settings
                .core=${this.core}
                .looks=${this.looks}
                .iconLook=${this.iconLook}
                .usage=${this.usage}
                .permissions=${this.permissions}
                .settingsButtons=${this.settingsButtons}
                .settingsTick=${this.settingsTick}
                .backTo=${this.dock.items.find((i) => i.id === this.focused)?.name ?? ""}
                .keymap=${this.keymapPort}
                .agents=${this.agentsPort}
                .companions=${this.companionsPort}
                @croft-integrations-changed=${() => void this.syncCompanions()}
                .mac=${this.chrome?.mac ?? false}
                .project=${
                  this.projectsState.open.find((p) => p.id === this.projectsState.active) ?? null
                }
                .field=${this.field}
                .liveSprouts=${this.liveSprouts}
                .statusBar=${this.statusBarShown}
                .switcher=${this.switcherKind}
                .companionNames=${this.companionNames}
                @croft-companion-names-changed=${(e: CustomEvent<boolean>) => {
                  this.companionNames = e.detail;
                  void this.layout.setCompanionNames(e.detail);
                }}
                @croft-switcher-changed=${(e: CustomEvent<"button" | "bar">) => {
                  this.switcherKind = e.detail;
                  void this.layout.setSwitcher(e.detail);
                }}
                .startAtLogin=${this.startAtLogin}
                .startAtLoginSupported=${this.startAtLoginSupported}
                @croft-start-at-login-changed=${(e: CustomEvent<boolean>) =>
                  void this.chooseStartAtLogin(e.detail)}
                @croft-status-bar-changed=${(e: CustomEvent<boolean>) => {
                  this.statusBarShown = e.detail;
                  void this.layout.setStatusBar(e.detail);
                }}
                .page=${this.settingsPage}
                .version=${this.version}
                .running=${this.running}
                @croft-sprout-freeze=${(e: CustomEvent<string>) =>
                  this.sproutControl("freeze", e.detail)}
                @croft-sprout-stop=${(e: CustomEvent<string>) =>
                  this.sproutControl("stop", e.detail)}
                @croft-settings-page=${(e: CustomEvent<SettingsPage>) => {
                  this.settingsPage = e.detail;
                }}
                @croft-settings-close=${() => {
                  if (this.settingsWindow) void this.chrome?.close();
                  else this.settingsPage = null;
                }}
                @croft-look-changed=${() => void this.lookChanged()}
              >
                ${
                  this.settingsPage === "sprouts"
                    ? html`<croft-sprouts-page
                        slot="sprouts"
                        .sprouts=${this.sproutsPort}
                        field=${this.field?.id ?? ""}
                        revision=${this.revision}
                        .memory=${this.liveMemory}
                        .look=${this.iconLook}
                        @croft-sprouts-action=${(e: CustomEvent<SproutsAction>) =>
                          void this.sproutsAction(e.detail)}
                      ></croft-sprouts-page>`
                    : nothing
                }
              </croft-settings>`;
  }

  /** A note to the other windows, through the typed relay (FR-80). */
  private async relay(topic: string, payload: unknown): Promise<void> {
    const { commands } = await import("./bindings.ts");
    await commands.shellRelay(topic, JSON.stringify(payload));
  }

  private async listenRelay(handle: (topic: string, payload: string) => void): Promise<void> {
    const { events } = await import("./bindings.ts");
    await events.shellRelay.listen(({ payload }) => handle(payload.topic, payload.payload));
  }

  /** Freeze or stop a sprout: the frames are in the main window, so Settings asks it to. */
  private sproutControl(action: "freeze" | "stop", id: string): void {
    if (!this.settingsWindow) {
      void (action === "freeze" ? this.controller.freeze(id) : this.controller.stop(id));
      return;
    }
    void this.relay("sprout-control", { action, id });
  }

  /** The look changed in this window: the title bar reads it, and the other windows on focus. */
  private async lookChanged(): Promise<void> {
    if (this.settingsWindow) {
      this.field = await this.core.windowField();
    } else {
      await this.titleBar.refresh();
    }
  }

  /** Settings (FR-65): the field it was opened for, the page asked for, and what the main window runs. */
  private async startSettingsWindow(): Promise<void> {
    const load = async () => {
      this.field = await this.core.windowField();
      await this.refreshSprouts();
    };
    await load();
    this.settingsPage = parseSettingsLink(flags.get("settings") ?? "") ?? "look";
    if (!inApp) return;
    await this.listenRelay((topic, payload) => {
      if (topic === "settings-open") {
        void load();
        this.settingsPage = parseSettingsLink(payload) ?? this.settingsPage;
      } else if (topic === "running") {
        const { live, running } = JSON.parse(payload) as { live: number; running: RunningSprout[] };
        this.liveSprouts = live;
        this.running = running;
      }
    });
    await this.relay("running-request", null);
  }

  /** The main window answers Settings: what runs, and freeze or stop. */
  private async serveSettings(): Promise<void> {
    await this.listenRelay((topic, payload) => {
      if (topic === "running-request") void this.stageChanged();
      else if (topic === "sprout-control") {
        const { action, id } = JSON.parse(payload) as { action: "freeze" | "stop"; id: string };
        this.sproutControl(action, id);
      }
    });
    // Settings changed the look or the field's files: read them again when this window is used.
    window.addEventListener("focus", () => {
      void this.titleBar?.refresh();
      void this.layout.statusBar().then((on) => {
        this.statusBarShown = on;
      });
      void this.layout.switcher().then((kind) => {
        this.switcherKind = kind;
      });
      void this.layout.companionNames().then((on) => {
        this.companionNames = on;
      });
    });
  }

  /** The tool window shows only the sprout's view: no dock, tabs, companions or bars. */
  private toolWindowView() {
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
        <main data-sprout>
          <croft-stage .calls=${this.calls} .sizes=${this.stageSizes}></croft-stage>
        </main>
      </div>
    </camo-provider>`;
  }

  /** Shows the view the window is for, tells the host when it is up, and goes when its sprout does. */
  private async startToolWindow(): Promise<void> {
    if (!inApp) return;
    const { commands } = await import("./bindings.ts");
    const info = await commands.toolWindowInfo();
    this.field = await this.core.windowField();
    await this.updateComplete;
    const opening: Opening = {
      instance: { sprout: info.sprout, project: null },
      name: info.name,
      version: info.version,
      picture_in_picture: false,
      views: [{ id: info.view, entry: info.entry, area: "main" }],
      layouts: [],
      layout: null,
      was: "new",
      state: null,
    };
    this.stage.open("tool", opening, info.field);
    this.stage.show("tool");
    if (await this.stage.whenReady("tool")) await commands.toolWindowReady();
    // The sprout is turned off or removed in this field: its window goes with it.
    await this.dockPort.watch(() => {
      void this.installer.inField(info.field).then((sprouts) => {
        if (!sprouts.some((s) => s.id === info.sprout)) void commands.toolWindowClose();
      });
    });
  }

  private settingsWindowView() {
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
        ${this.settingsPage ? this.settingsView() : nothing}
      </div>
    </camo-provider>`;
  }

  /** Opens Settings: its own window in the app, the page itself in a browser. */
  private openSettings(page: SettingsPage): void {
    if (inApp && !this.settingsWindow) {
      void import("./bindings.ts").then(({ commands }) => commands.settingsOpen(page));
    } else {
      this.settingsPage = page;
    }
  }

  override render() {
    if (!this.chrome) return html``;
    if (this.settingsWindow) return this.settingsWindowView();
    if (this.toolWindow) return this.toolWindowView();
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
          .menus=${this.menus}
          ?bare=${this.flow === "first"}
          .showProjects=${this.hasSprouts && this.projectsShown}
          .sproutTabs=${tabsInFront(this.sproutTabs, this.field?.id, this.focused)}
          @croft-tab-activate=${(e: CustomEvent<string>) => this.tabEvent("activated", e.detail)}
          @croft-tab-close=${(e: CustomEvent<string>) => this.tabEvent("closed", e.detail)}
          @croft-tab-request=${() => this.tabEvent("requested")}
          @croft-menu-run=${(e: CustomEvent<string>) => void this.runMenu(e.detail)}
          @croft-new-field=${() => {
            this.settingsPage = null;
            this.flow = "new";
          }}
          @croft-field-changed=${(e: CustomEvent<FieldDto | null>) => {
            if (e.detail?.id !== this.field?.id) {
              // A window-scoped sprout (ADR-62) keeps the focus across the switch.
              const stays = this.controller?.focusedWindowSprout ?? null;
              this.focused = stays;
              this.lastFocused = null;
              this.dock = emptyDock;
            }
            this.field = e.detail;
            void this.refreshSprouts();
          }}
          @croft-open-palette=${() => void this.palette.show()}
          @croft-open-settings=${(e: CustomEvent<SettingsPage>) => this.openSettings(e.detail)}
          @croft-projects-changed=${(e: CustomEvent<ProjectsState>) => {
            this.projectsState = e.detail;
          }}
        ></croft-title-bar>
        <div class="body">${this.beside()}</div>
        ${this.dockView()}
        ${this.uninstallDialog()} ${this.installDialog()} ${this.configureDialog()} ${this.permissionPrompt()} ${this.uiPrompt()} ${this.fullScreenHint()}
        ${
          this.statusBarShown
            ? html`<croft-status-bar
                .status=${this.statusInFront()}
                @croft-cancel-job=${(e: CustomEvent<string>) =>
                  void this.api.cancel(e.detail).catch(() => {})}
                @croft-sidecar-start=${(e: CustomEvent<string>) =>
                  void this.actOnSidecar("start", e.detail)}
                @croft-sidecar-stop=${(e: CustomEvent<string>) =>
                  void this.actOnSidecar("stop", e.detail)}
                @croft-sidecar-run=${(e: CustomEvent<string>) => {
                  const field = this.field?.id;
                  if (field) void this.sidecarItems.run(field, e.detail).catch(() => {});
                }}
              ></croft-status-bar>`
            : nothing
        }
        <croft-toasts></croft-toasts>
        <croft-drop-overlay .label=${this.dragLabel}></croft-drop-overlay>
        <croft-palette
          .core=${this.core}
          .projects=${this.projects}
          .commands=${inApp ? appCommands : fakeCommands}
          .mac=${this.chrome.mac}
          .showProjects=${this.hasSprouts && this.projectsShown}
          @croft-palette-choice=${(e: CustomEvent<PaletteChoice>) => void this.choose(e.detail)}
        ></croft-palette>
      </div>
    </camo-provider>`;
  }
}
