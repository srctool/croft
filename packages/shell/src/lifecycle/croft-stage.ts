// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Where the focused sprout's workbench is drawn (H8). Every live sprout keeps its frames here,
 * hidden unless focused: a frame that is moved or removed loads again and loses what it had, so
 * the elements are made once and only shown or hidden.
 */

import { css, html, LitElement } from "lit";
import { customElement, property } from "lit/decorators.js";
import type { Calls } from "../calls.ts";
import type { BridgedMessage, FrameTarget } from "../frames/bridge.ts";
import { FrameHost } from "../frames/host.ts";
import type { Opening, ViewInfo } from "../lifecycle.ts";
import { type RecoveryAction, recoveryPanel, type SidecarStatus, sidecarKey } from "../sidecars.ts";
import type { Saved, Stage } from "./controller.ts";
import {
  clampStageSize,
  createDivider,
  type DividerHost,
  STAGE_LIMITS,
  type StageArea,
} from "./divider.ts";
import { arrange, type Layout, placements } from "./layouts.ts";

/** The plugin API the shell speaks (`croft-protocol`). */
const API_VERSION = "0.11.0";
const START_TIMEOUT_MS = 5000;
/** How long a hand-off waits for the sprout to start and answer. */
const HANDOFF_WAIT_MS = 15_000;
const SAVE_TIMEOUT_MS = 2000;
const METHOD_NOT_FOUND = -32601;
const INVALID_PARAMS = -32602;
/** The API's "not available" (Plugin API › Errors). */
const NOT_AVAILABLE = -32004;

interface Frame {
  readonly view: ViewInfo;
  readonly target: FrameTarget;
  readonly element: HTMLIFrameElement;
  /** Settles `true` once the view answered `initialize`. */
  ready: Promise<boolean>;
}

interface Mounted {
  readonly box: HTMLElement;
  readonly sprout: string;
  /** What the recovery panel calls the sprout. */
  readonly name: string;
  readonly field: string;
  /** The instance's project; `null` for state that follows the field. */
  readonly project: string | null;
  readonly frames: Frame[];
  /** The topics each view listens to. */
  readonly topics: Map<FrameTarget, Set<string>>;
  /** The state it was opened with, so a view that never started keeps it. */
  readonly state: Record<string, unknown>;
  /** What it was opened with, to start a view again when a layout moves it to another area. */
  readonly opening: Opening;
  /** The layouts the manifest declares (ADR-68); none for a fixed workbench. */
  readonly layouts: readonly Layout[];
  /** The layout on screen. */
  layout: string | null;
  shown: boolean;
}

function parseState(text: string | null): Record<string, unknown> {
  if (!text) return {};
  try {
    const value: unknown = JSON.parse(text);
    return typeof value === "object" && value !== null ? (value as Record<string, unknown>) : {};
  } catch {
    return {};
  }
}

@customElement("croft-stage")
export class CroftStage extends LitElement implements Stage {
  static override styles = css`
    :host {
      display: block;
      position: relative;
      width: 100%;
      height: 100%;
      min-height: 0;
    }
    :host([hidden]) {
      display: none;
    }
    .instance {
      position: absolute;
      inset: 0;
      display: grid;
      grid-template:
        "side side-divider main" minmax(0, 1fr)
        "side side-divider bottom-divider" auto
        "side side-divider bottom" auto / auto auto minmax(0, 1fr);
    }
    .instance[hidden] {
      display: none;
    }
    .side,
    .main,
    .bottom {
      display: flex;
      flex-direction: column;
      min-width: 0;
      min-height: 0;
      overflow: hidden;
      border-radius: var(--croft-panel-radius, 10px);
      background: var(--camo-color-surface);
    }
    .side {
      grid-area: side;
      width: var(--croft-stage-side, 240px);
    }
    .main {
      grid-area: main;
    }
    .bottom {
      grid-area: bottom;
      height: var(--croft-stage-bottom, 200px);
    }
    .divider {
      border-radius: 3px;
      touch-action: none;
      outline: none;
    }
    .side-divider {
      grid-area: side-divider;
      width: var(--croft-panel-gap, 6px);
      cursor: col-resize;
    }
    .bottom-divider {
      grid-area: bottom-divider;
      height: var(--croft-panel-gap, 6px);
      cursor: row-resize;
    }
    .divider:hover,
    .divider:focus-visible,
    .divider[data-dragging] {
      background: var(--camo-color-primary);
    }
    /* A frame under the pointer would take it from the divider being dragged. */
    :host([data-resizing]) iframe,
    .instance:has(> .divider[data-dragging]) iframe {
      pointer-events: none;
    }
    /* An area with no view takes no space, and neither does its divider. */
    .side:empty,
    .side:empty + .divider,
    .instance[data-side-closed] > .side,
    .instance[data-side-closed] > .side-divider,
    .bottom:empty,
    .instance:has(> .bottom:empty) > .bottom-divider {
      display: none;
    }
    iframe {
      flex: 1;
      width: 100%;
      min-height: 0;
      border: 0;
    }
    h2 {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
      margin: 0;
    }
    .recovery {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: 8px 16px;
      padding: 8px 12px;
      border-bottom: 1px solid var(--camo-color-outline-variant);
      background: var(--camo-color-surface-container-high);
      color: var(--camo-color-on-surface);
      font: inherit;
    }
    .recovery p {
      flex: 1 1 16em;
      margin: 0;
    }
    .recovery[role="alert"] p {
      color: var(--camo-color-error);
    }
    .recovery button {
      font: inherit;
      color: var(--camo-color-primary);
      background: transparent;
      border: 1px solid var(--camo-color-outline);
      border-radius: 6px;
      padding: 4px 12px;
      cursor: pointer;
    }
    .note {
      position: absolute;
      inset: 0;
      display: grid;
      place-content: center;
      margin: 0;
      border-radius: var(--croft-panel-radius, 10px);
      background: var(--camo-color-surface);
    }
  `;

  @property({ attribute: false }) device = "local";
  /** The project on screen, for views whose state follows the field. */
  @property({ attribute: false }) activeProject: string | null = null;
  /** Answers what views ask of the host. */
  @property({ attribute: false }) calls: Calls = async () => {
    throw { code: METHOD_NOT_FOUND, message: "Not available yet" };
  };

  /** The side and bottom areas' sizes in px, shared by every sprout; `null` if never set. */
  @property({ attribute: false }) sizes: Record<StageArea, number | null> = {
    side: null,
    bottom: null,
  };

  private readonly dividers: DividerHost = {
    size: (area) => this.sizes[area] ?? STAGE_LIMITS[area].size,
    resize: (area, size) => {
      this.sizes = { ...this.sizes, [area]: clampStageSize(area, size) };
      this.applySizes();
      if (area === "side") this.tellSide();
    },
    keep: (area) => {
      this.dispatchEvent(
        new CustomEvent("croft-stage-resize", {
          detail: { area, size: this.dividers.size(area) },
          bubbles: true,
          composed: true,
        }),
      );
    },
  };

  private applySizes(): void {
    for (const area of ["side", "bottom"] as const) {
      const size = this.dividers.size(area);
      this.style.setProperty(`--croft-stage-${area}`, `${size}px`);
      for (const bar of this.shadowRoot?.querySelectorAll(`.${area}-divider`) ?? []) {
        bar.setAttribute("aria-valuenow", String(size));
      }
    }
  }

  override updated(): void {
    this.applySizes();
  }

  private readonly mounted = new Map<string, Mounted>();
  /** Where each sprout's helper stands (FR-12), by `sidecarKey`. */
  private readonly helpers = new Map<string, SidecarStatus>();
  private host_: FrameHost | null = null;

  private get frameHost(): FrameHost {
    this.host_ ??= new FrameHost({
      themeFrom: this,
      handler: (call) => this.answer(call),
    });
    return this.host_;
  }

  /**
   * A view's call. Events travel only between the views of one sprout instance until the host
   * serves them (L2); everything else goes to the core.
   */
  private answer({ frame, sproutId, message }: BridgedMessage): unknown {
    const mounted = [...this.mounted.values()].find((m) =>
      m.frames.some((f) => f.target === frame),
    );
    if (!mounted) throw { code: METHOD_NOT_FOUND, message: "Not available yet" };
    const { method, params } = message as { method: string; params?: unknown };
    const { topic, payload } = (params ?? {}) as { topic?: string; payload?: unknown };
    // The core keeps the topics too, so other sprouts hear what this one publishes; the views
    // of one sprout hear each other here, which is why the core's copy skips the publisher.
    const context = {
      field: mounted.field,
      project: mounted.project ?? this.activeProject,
      sprout: sproutId,
    };
    const tell = (): void =>
      void Promise.resolve(this.calls(context, method, params)).catch(() => {});
    if (method === "events.subscribe" && topic) {
      const topics = mounted.topics.get(frame) ?? new Set<string>();
      mounted.topics.set(frame, topics.add(topic));
      tell();
      return null;
    }
    if (method === "events.unsubscribe" && topic) {
      mounted.topics.get(frame)?.delete(topic);
      tell();
      return null;
    }
    if (method === "events.publish" && topic?.startsWith(`${sproutId}.`)) {
      for (const [target, topics] of mounted.topics) {
        if (target !== frame && topics.has(topic)) {
          target.post({ jsonrpc: "2.0", method: "events.event", params: { topic, payload } });
        }
      }
      tell();
      return null;
    }
    if (method === "ui.resourceMenu") {
      // `at` is in the view's own pixels; the host draws the menu over the window.
      const rect = mounted.frames.find((f) => f.target === frame)?.element.getBoundingClientRect();
      const at = (params as { at?: { x?: unknown; y?: unknown } } | null)?.at;
      if (rect && at && typeof at.x === "number" && typeof at.y === "number") {
        return this.calls(
          {
            field: mounted.field,
            project: mounted.project ?? this.activeProject,
            sprout: sproutId,
          },
          method,
          { ...(params as object), at: { x: at.x + rect.left, y: at.y + rect.top } },
        );
      }
    }
    if (method === "workbench.setSide") return this.setSide(mounted, params);
    if (method === "workbench.side") return this.sideOf(mounted);
    return this.calls(
      { field: mounted.field, project: mounted.project ?? this.activeProject, sprout: sproutId },
      method,
      params,
    );
  }

  /**
   * `workbench.setSide`: a sprout opens or closes the side area of its own workbench. The views in
   * it keep running; the area and its divider just take no space. The host answers it here until
   * the API router serves the `workbench` namespace (L2-12).
   */
  private setSide(mounted: Mounted, params: unknown): { open: boolean } {
    const { open } = (params ?? {}) as { open?: unknown };
    if (typeof open !== "boolean") {
      throw { code: INVALID_PARAMS, message: "`open` must be a boolean" };
    }
    if (!mounted.frames.some((frame) => frame.view.area === "side")) {
      throw { code: NOT_AVAILABLE, message: "This sprout has no view in the side area." };
    }
    mounted.box.toggleAttribute("data-side-closed", !open);
    this.tellSide(mounted);
    return { open };
  }

  /**
   * `workbench.side`: whether the sprout's side area is open and how wide it is, in CSS px. The
   * width stays what the area has when open while it is closed, so a view can lay itself out for
   * the width it will get back.
   */
  private sideOf(mounted: Mounted): { open: boolean; width: number } {
    if (!mounted.frames.some((frame) => frame.view.area === "side")) {
      throw { code: NOT_AVAILABLE, message: "This sprout has no view in the side area." };
    }
    return {
      open: !mounted.box.hasAttribute("data-side-closed"),
      width: Math.round(this.dividers.size("side")),
    };
  }

  /** Tells the views of a sprout's workbench (or of every one) its side area changed. */
  private tellSide(only?: Mounted): void {
    for (const mounted of only ? [only] : this.mounted.values()) {
      if (!mounted.frames.some((frame) => frame.view.area === "side")) continue;
      const params = this.sideOf(mounted);
      for (const frame of mounted.frames) {
        frame.target.post({ jsonrpc: "2.0", method: "workbench.sideChanged", params });
      }
    }
  }

  /** A sprout's helper changed state: its workbench shows or hides the recovery panel (FR-12). */
  sidecarChanged(status: SidecarStatus): void {
    this.helpers.set(sidecarKey(status.field, status.sprout), status);
    for (const mounted of this.mounted.values()) {
      if (mounted.field === status.field && mounted.sprout === status.sprout) this.paint(mounted);
    }
  }

  /** Hands what a sidecar published to the views of its sprout that listen to the topic. */
  deliver(field: string, sprout: string, topic: string, payload: unknown): void {
    for (const mounted of this.mounted.values()) {
      if (mounted.field !== field || mounted.sprout !== sprout) continue;
      for (const [target, topics] of mounted.topics) {
        if (topics.has(topic)) {
          target.post({ jsonrpc: "2.0", method: "events.event", params: { topic, payload } });
        }
      }
    }
  }

  /** Hands a notification of the plugin API (`settings.changed`, `jobs.cancel`) to the sprout's views. */
  notify(field: string, sprout: string, method: string, params: unknown): void {
    for (const mounted of this.mounted.values()) {
      if (mounted.field !== field || mounted.sprout !== sprout) continue;
      if (method === "workbench.layoutChanged") {
        const layoutId = (params as { layoutId?: unknown } | null)?.layoutId;
        if (typeof layoutId === "string") this.setLayout(mounted, layoutId);
      }
      for (const { target } of mounted.frames) target.post({ jsonrpc: "2.0", method, params });
    }
  }

  /**
   * ADR-68: shows the views of the layout in its areas and hides the others. A view that was
   * hidden and is shown again hears `lifecycle.shown`, one that is hidden hears `lifecycle.hidden`.
   */
  private arrange(mounted: Mounted): void {
    const layout = mounted.layouts.find((l) => l.id === mounted.layout);
    const { show, hide } = arrange(
      mounted.frames.map((f) => ({ id: f.view.id, area: f.view.area })),
      layout,
    );
    const areas: Record<ViewInfo["area"], Element | null> = {
      side: mounted.box.querySelector(":scope > .side"),
      main: mounted.box.querySelector(":scope > .main"),
      bottom: mounted.box.querySelector(":scope > .bottom"),
    };
    const tell = (target: FrameTarget, method: string): void => {
      if (mounted.shown) target.post({ jsonrpc: "2.0", method });
    };
    for (const { view, area } of show) {
      const frame = mounted.frames.find((f) => f.view.id === view.id);
      if (!frame) continue;
      const wasHidden = frame.element.hidden;
      const into = areas[area];
      if (into && frame.element.parentElement !== into) {
        // A frame that moves loads again and loses what it had, so it starts again and gets its
        // saved state back, like a view that was frozen.
        frame.ready = this.start(
          frame.element,
          frame.target,
          mounted.opening,
          mounted.field,
          mounted.state[view.id],
        );
        into.append(frame.element);
      }
      frame.element.hidden = false;
      if (wasHidden) tell(frame.target, "lifecycle.shown");
    }
    for (const view of hide) {
      const frame = mounted.frames.find((f) => f.view.id === view.id);
      if (!frame || frame.element.hidden) continue;
      frame.element.hidden = true;
      tell(frame.target, "lifecycle.hidden");
    }
  }

  private setLayout(mounted: Mounted, layoutId: string): void {
    if (mounted.layout === layoutId || !mounted.layouts.some((l) => l.id === layoutId)) return;
    mounted.layout = layoutId;
    this.arrange(mounted);
  }

  /**
   * `openers.handle` (ADR-67): waits for the sprout's views to start, then sends the request to
   * the view the opener names (the first when it names none). `false` when the sprout never
   * appears, the view isn't there, or the sprout says it didn't handle it.
   */
  async handle(field: string, sprout: string, params: Record<string, unknown>): Promise<boolean> {
    const deadline = performance.now() + HANDOFF_WAIT_MS;
    const find = () =>
      [...this.mounted.values()].find((m) => m.field === field && m.sprout === sprout);
    let mounted = find();
    while (!mounted && performance.now() < deadline) {
      await new Promise((resolve) => setTimeout(resolve, 50));
      mounted = find();
    }
    if (!mounted) return false;
    const wanted = typeof params.viewId === "string" ? params.viewId : null;
    const frame = wanted ? mounted.frames.find((f) => f.view.id === wanted) : mounted.frames[0];
    if (!frame || !(await frame.ready)) return false;
    try {
      const answer = (await this.frameHost.bridge.request(
        frame.target,
        "openers.handle",
        params,
        HANDOFF_WAIT_MS,
      )) as { handled?: unknown } | null;
      return answer?.handled === true;
    } catch {
      // A sprout that doesn't know the request can't have handled it.
      return false;
    }
  }

  /** The panel sits at the top of the main area, so the rest of the sprout keeps working. */
  private paint(mounted: Mounted): void {
    const area = mounted.box.querySelector(".main");
    if (!area) return;
    area.querySelector(".recovery")?.remove();
    const panel = recoveryPanel(
      mounted.name,
      this.helpers.get(sidecarKey(mounted.field, mounted.sprout)),
    );
    if (!panel) return;
    const bar = document.createElement("div");
    bar.className = "recovery";
    bar.setAttribute("role", panel.role);
    const text = document.createElement("p");
    text.textContent = panel.message;
    bar.append(text);
    for (const { id, label } of panel.actions) {
      const button = document.createElement("button");
      button.type = "button";
      button.textContent = label;
      button.addEventListener("click", () => this.act(id, mounted));
      bar.append(button);
    }
    area.prepend(bar);
  }

  private act(action: RecoveryAction, mounted: Mounted): void {
    this.dispatchEvent(
      new CustomEvent("croft-sidecar-action", {
        detail: { action, field: mounted.field, sprout: mounted.sprout },
        bubbles: true,
        composed: true,
      }),
    );
  }

  /** Tells the views the field's look changed. */
  themeChanged(): void {
    this.host_?.theme.update();
  }

  has(key: string): boolean {
    return this.mounted.has(key);
  }

  /** Settles once every view of `key` has answered `initialize`; `false` when one never does. */
  async whenReady(key: string): Promise<boolean> {
    const mounted = this.mounted.get(key);
    if (!mounted) return false;
    const answers = await Promise.all(mounted.frames.map((frame) => frame.ready));
    return answers.every(Boolean);
  }

  open(key: string, opening: Opening, field: string): void {
    const sprout = opening.instance.sprout;
    const box = document.createElement("div");
    box.className = "instance";
    box.hidden = true;
    box.dataset.sprout = sprout;
    const title = document.createElement("h2");
    title.textContent = opening.name;
    const areas = Object.fromEntries(
      (["side", "main", "bottom"] as const).map((area) => {
        const element = document.createElement("div");
        element.className = area;
        return [area, element];
      }),
    ) as Record<ViewInfo["area"], HTMLDivElement>;
    box.append(
      title,
      areas.side,
      createDivider("side", this.dividers),
      areas.main,
      createDivider("bottom", this.dividers),
      areas.bottom,
    );
    const note = document.createElement("p");
    note.className = "note";
    note.setAttribute("role", "status");
    note.textContent = opening.views.length
      ? `${opening.was === "frozen" ? "Restoring" : "Opening"} ${opening.name}…`
      : `${opening.name} has no views.`;
    this.shadowRoot?.append(box);

    const state = parseState(opening.state);
    const started = performance.now();
    const frames: Frame[] = [];
    // Listed before its frames start, so a view's first call finds it.
    const mounted: Mounted = {
      box,
      sprout,
      name: opening.name,
      field,
      project: opening.instance.project,
      frames,
      topics: new Map(),
      state,
      opening,
      layouts: opening.layouts,
      layout: opening.layout,
      shown: false,
    };
    this.mounted.set(key, mounted);
    this.paint(mounted);
    const placed = placements(opening.layouts.find((l) => l.id === opening.layout));
    for (const view of opening.views) {
      const { frame, target } = this.frameHost.create(
        {
          sproutId: sprout,
          viewId: view.id,
          entry: view.entry,
          pictureInPicture: opening.picture_in_picture,
          ...(view.src && { src: view.src }),
        },
        areas[placed.get(view.id) ?? view.area],
      );
      frames.push({
        view,
        target,
        element: frame,
        ready: this.start(frame, target, opening, field, state[view.id]),
      });
    }
    this.arrange(mounted);
    box.append(note);
    if (!frames.length) return;
    void Promise.all(frames.map((frame) => frame.ready)).then(() => {
      note.remove();
      // NFR-3: L1-18 reads these against the budgets.
      performance.measure(`croft:${opening.was === "frozen" ? "restore" : "open"}:${sprout}`, {
        start: started,
      });
    });
  }

  private start(
    element: HTMLIFrameElement,
    target: FrameTarget,
    opening: Opening,
    field: string,
    state: unknown,
  ): Promise<boolean> {
    const bridge = this.frameHost.bridge;
    return new Promise((resolve) => {
      element.addEventListener(
        "load",
        () => {
          const run = async (): Promise<boolean> => {
            await bridge.request(
              target,
              "initialize",
              {
                apiVersion: API_VERSION,
                sprout: { id: opening.instance.sprout, version: opening.version },
                field: { id: field },
                device: { id: this.device },
                locale: navigator.language || "en",
                theme: this.frameHost.theme.current(),
              },
              START_TIMEOUT_MS,
            );
            target.post({ jsonrpc: "2.0", method: "initialized" });
            if (state !== undefined) {
              // A view that can't take its state back still opens.
              await bridge
                .request(target, "lifecycle.restoreState", { state }, START_TIMEOUT_MS)
                .catch((error) => console.warn("croft: restoreState failed", error));
            }
            const owner = [...this.mounted.values()].find((m) =>
              m.frames.some((f) => f.target === target),
            );
            if (owner?.shown) target.post({ jsonrpc: "2.0", method: "lifecycle.shown" });
            return true;
          };
          run().then(resolve, () => resolve(false));
        },
        { once: true },
      );
    });
  }

  show(key: string | null): void {
    for (const [other, mounted] of this.mounted) {
      const shown = other === key;
      mounted.box.hidden = !shown;
      if (mounted.shown === shown) continue;
      mounted.shown = shown;
      const method = shown ? "lifecycle.shown" : "lifecycle.hidden";
      for (const frame of mounted.frames) frame.target.post({ jsonrpc: "2.0", method });
    }
  }

  async save(key: string): Promise<Saved> {
    const mounted = this.mounted.get(key);
    if (!mounted) return { kind: "failed" };
    const state: Record<string, unknown> = {};
    for (const { view, target, ready } of mounted.frames) {
      // A view that never started has nothing new, and nothing to be asked.
      if (!(await ready)) return { kind: "failed" };
      try {
        const answer = (await this.frameHost.bridge.request(
          target,
          "lifecycle.saveState",
          undefined,
          SAVE_TIMEOUT_MS,
        )) as { state?: unknown } | null;
        if (!answer || answer.state === undefined) return { kind: "failed" };
        state[view.id] = answer.state;
      } catch (error) {
        const code = (error as { code?: number }).code;
        return { kind: code === METHOD_NOT_FOUND ? "no-hooks" : "failed" };
      }
    }
    // A sprout without views has nothing to lose.
    return { kind: "saved", state: JSON.stringify({ ...mounted.state, ...state }) };
  }

  unload(key: string): void {
    const mounted = this.mounted.get(key);
    if (!mounted) return;
    for (const { element } of mounted.frames) this.frameHost.bridge.remove(element.contentWindow);
    mounted.box.remove();
    this.mounted.delete(key);
  }

  override render() {
    return html``;
  }
}
