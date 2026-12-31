// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The companion area and rail (H28, ADR-52, ADR-54). The area sits at the right edge, outside every
 * sprout's workbench, so it stays when focus moves to another sprout. The companions that were
 * opened keep their frames: hiding one only pauses it (`lifecycle.hidden`), so coming back costs
 * nothing. The rail has one icon per companion in the field and is shown only when there is one.
 */

import { css, html, LitElement, nothing } from "lit";
import { customElement, property } from "lit/decorators.js";
import type { Calls } from "../calls.ts";
import { type Companion, type CompanionChange, WIDTH } from "../companions.ts";
import type { BridgedMessage, FrameTarget } from "../frames/bridge.ts";
import { FrameHost } from "../frames/host.ts";
import { tileStyles } from "../icons/tile.ts";
import type { CompanionSurface, Controller, Saved } from "../lifecycle/controller.ts";
import { defaultLook, type IconLook } from "../look.ts";
import { glyphOf, glyphUrl } from "./glyph.ts";
import { Hearers } from "./hearers.ts";

/** The plugin API the shell speaks (`croft-protocol`). */
const API_VERSION = "0.11.0";
const START_TIMEOUT_MS = 5000;
const METHOD_NOT_FOUND = -32601;
const SAVE_TIMEOUT_MS = 3000;

/** The companion's id inside its sprout: its key is `sprout/id`. */
const idOf = (companion: Companion): string => companion.key.slice(companion.sprout.length + 1);

/** What the area asks of the lifecycle: the controller, or nothing in a test of the area alone. */
export type CompanionLifecycle = Pick<
  Controller,
  "attachCompanions" | "showCompanion" | "hideCompanions" | "companionGone"
>;

interface Mounted {
  readonly box: HTMLElement;
  readonly companion: Companion;
  readonly target: FrameTarget;
  readonly frame: HTMLIFrameElement;
  /** Whether the view started: only then can it be asked for its state. */
  readonly ready: Promise<boolean>;
  shown: boolean;
}

@customElement("croft-companion-area")
export class CroftCompanionArea extends LitElement implements CompanionSurface {
  static override styles = css`
    :host {
      position: relative;
      display: flex;
      flex-direction: column;
      min-width: 0;
      width: var(--croft-companion-width, 360px);
      border-radius: var(--croft-panel-radius, 10px);
      background: var(--camo-color-surface);
      overflow: hidden;
    }
    :host([hidden]) {
      display: none;
    }
    :host([data-collapsed]) {
      width: 36px;
    }
    .views {
      flex: 1;
      display: flex;
      min-width: 0;
    }
    .views > div {
      flex: 1;
      display: flex;
      min-width: 0;
    }
    .views > div[hidden] {
      display: none;
    }
    iframe {
      flex: 1;
      width: 100%;
      border: 0;
    }
    :host([data-collapsed]) .views {
      display: none;
    }
    .strip {
      display: none;
      flex: 1;
      flex-direction: column;
      align-items: center;
      padding-top: 8px;
    }
    :host([data-collapsed]) .strip {
      display: flex;
    }
    /* The controls have a row of their own, so they never cover a view's title (#340). */
    .bar {
      flex: none;
      z-index: 1;
      display: flex;
      justify-content: flex-end;
      gap: 2px;
      padding: 4px 4px 0;
    }
    :host([data-collapsed]) .bar {
      display: none;
    }
    button {
      font: inherit;
      color: var(--camo-color-on-surface-variant);
      background: var(--camo-color-surface-container-high);
      border: 0;
      border-radius: 6px;
      padding: 2px 8px;
      cursor: pointer;
      opacity: 0.7;
    }
    button:hover,
    button[aria-pressed="true"] {
      opacity: 1;
    }
    .grip {
      position: absolute;
      inset: 0 auto 0 0;
      width: 5px;
      cursor: col-resize;
      touch-action: none;
    }
    :host([data-collapsed]) .grip {
      display: none;
    }
    .grip:hover,
    .grip[data-dragging] {
      background: var(--camo-color-primary);
    }
    :host([data-resizing]) iframe {
      pointer-events: none;
    }
  `;

  /** The companion that shows, or `null` for none. */
  @property({ attribute: false }) shown: Companion | null = null;
  @property({ attribute: false }) field = "";
  @property({ attribute: false }) project: string | null = null;
  @property({ attribute: false }) collapsed = false;
  @property({ attribute: false }) keepOpen = false;
  @property({ attribute: false }) width: number | null = null;
  @property({ attribute: false }) device = "local";
  @property({ attribute: false }) calls: Calls = async () => {
    throw { code: METHOD_NOT_FOUND, message: "Not available yet" };
  };

  /** Frozen and shown companions are reported here, so the memory budget counts them (ADR-25). */
  @property({ attribute: false }) lifecycle: CompanionLifecycle | null = null;

  private readonly mounted = new Map<string, Mounted>();
  /** The topics each companion frame listens to (`events.subscribe`). */
  private readonly hearers = new Hearers<FrameTarget>();
  /** The companion the lifecycle was last told is shown, or `null` for none. */
  private reported: string | null = null;
  /** Companions whose frame is being made, while their saved state is read. */
  private readonly opening = new Set<string>();
  private attached: CompanionLifecycle | null = null;
  private host_: FrameHost | null = null;

  private get frameHost(): FrameHost {
    this.host_ ??= new FrameHost({
      themeFrom: this,
      handler: (call) => this.answer(call),
    });
    return this.host_;
  }

  private answer({ frame, sproutId, message }: BridgedMessage): unknown {
    const mounted = [...this.mounted.values()].find((m) => m.target === frame);
    if (!mounted) throw { code: METHOD_NOT_FOUND, message: "Not available yet" };
    const { method, params } = message as { method: string; params?: unknown };
    const topic = (params as { topic?: unknown } | undefined)?.topic;
    if (typeof topic === "string") {
      if (method === "events.subscribe") this.hearers.subscribe(frame, topic);
      else if (method === "events.unsubscribe") this.hearers.unsubscribe(frame, topic);
    }
    return this.calls(
      { field: this.field, project: this.project, sprout: sproutId },
      method,
      params,
    );
  }

  /** What a sprout published (a sidecar, another sprout, the host) goes to its companions that listen. */
  deliver(field: string, sprout: string, topic: string, payload: unknown): void {
    if (field !== this.field) return;
    const ofSprout = [...this.mounted.values()].filter((m) => m.companion.sprout === sprout);
    for (const target of this.hearers.listening(
      ofSprout.map((m) => m.target),
      topic,
    )) {
      target.post({ jsonrpc: "2.0", method: "events.event", params: { topic, payload } });
    }
  }

  /** A notification of the plugin API (`terminal.data`, `settings.changed`) goes to the sprout's companions. */
  notify(field: string, sprout: string, method: string, params: unknown): void {
    if (field !== this.field) return;
    for (const mounted of this.mounted.values()) {
      if (mounted.companion.sprout === sprout) {
        mounted.target.post({ jsonrpc: "2.0", method, params });
      }
    }
  }

  /** Tells the views the field's look changed. */
  themeChanged(): void {
    this.host_?.theme.update();
  }

  private open(companion: Companion, restore: string | null = null): Mounted {
    const box = document.createElement("div");
    box.hidden = true;
    this.shadowRoot?.querySelector(".views")?.append(box);
    const { frame, target } = this.frameHost.create(
      { sproutId: companion.sprout, viewId: companion.key, entry: companion.entry },
      box,
    );
    let ready: (ok: boolean) => void = () => {};
    const started = new Promise<boolean>((resolve) => {
      ready = resolve;
    });
    const mounted: Mounted = { box, companion, target, frame, ready: started, shown: false };
    this.mounted.set(companion.key, mounted);
    frame.addEventListener(
      "load",
      () => {
        const bridge = this.frameHost.bridge;
        const run = async (): Promise<void> => {
          await bridge.request(
            target,
            "initialize",
            {
              apiVersion: API_VERSION,
              sprout: { id: companion.sprout, version: companion.version },
              field: { id: this.field },
              device: { id: this.device },
              locale: navigator.language || "en",
              theme: this.frameHost.theme.current(),
            },
            START_TIMEOUT_MS,
          );
          target.post({ jsonrpc: "2.0", method: "initialized" });
          if (restore !== null) {
            // What it saved before it was frozen; a companion that can't take it starts fresh.
            await bridge
              .request(
                target,
                "lifecycle.restoreState",
                { state: JSON.parse(restore) },
                START_TIMEOUT_MS,
              )
              .catch((error) => console.warn("croft: restoreState failed", error));
          }
          if (mounted.shown) target.post({ jsonrpc: "2.0", method: "lifecycle.shown" });
          ready(true);
        };
        run().catch((error) => {
          ready(false);
          console.warn("croft: the companion didn't start", error);
        });
      },
      { once: true },
    );
    return mounted;
  }

  /** Drops the frames of companions that left the rail (turned off or uninstalled). */
  forget(keys: ReadonlySet<string>): void {
    for (const [key, mounted] of this.mounted) {
      if (keys.has(key)) continue;
      this.unload(key);
      void this.lifecycle?.companionGone(mounted.companion.sprout, idOf(mounted.companion));
    }
  }

  has(key: string): boolean {
    return this.mounted.has(key);
  }

  /** Asks the companion for its state before it is frozen. */
  async save(key: string): Promise<Saved> {
    const mounted = this.mounted.get(key);
    if (!mounted || !(await mounted.ready)) return { kind: "failed" };
    try {
      const answer = (await this.frameHost.bridge.request(
        mounted.target,
        "lifecycle.saveState",
        undefined,
        SAVE_TIMEOUT_MS,
      )) as { state?: unknown } | null;
      if (!answer || answer.state === undefined) return { kind: "failed" };
      return { kind: "saved", state: JSON.stringify(answer.state) };
    } catch (error) {
      const code = (error as { code?: number }).code;
      return { kind: code === METHOD_NOT_FOUND ? "no-hooks" : "failed" };
    }
  }

  /** Drops the frame; the companion's state stays with the lifecycle. */
  unload(key: string): void {
    const mounted = this.mounted.get(key);
    if (!mounted) return;
    this.frameHost.bridge.remove(mounted.frame.contentWindow);
    this.hearers.drop(mounted.target);
    mounted.box.remove();
    this.mounted.delete(key);
  }

  /** A companion pauses when collapsed, hidden or minimized (ADR-52). */
  private apply(): void {
    const live = this.shown && !this.collapsed ? this.shown : null;
    if (this.lifecycle && this.attached !== this.lifecycle) {
      this.attached = this.lifecycle;
      this.lifecycle.attachCompanions(this);
    }
    this.report(live);
    if (live && !this.mounted.has(live.key) && !this.lifecycle) this.open(live);
    for (const [key, mounted] of this.mounted) {
      const show = live?.key === key;
      mounted.box.hidden = !show;
      if (mounted.shown === show) continue;
      mounted.shown = show;
      mounted.target.post({
        jsonrpc: "2.0",
        method: show ? "lifecycle.shown" : "lifecycle.hidden",
      });
    }
    this.hidden = this.shown === null;
    this.toggleAttribute("data-collapsed", this.collapsed);
    this.style.setProperty("--croft-companion-width", `${this.width ?? WIDTH.initial}px`);
  }

  /**
   * Tells the lifecycle which companion is shown, so the budget counts it and may freeze the
   * others. A companion whose frame is gone is made once its saved state has come back.
   */
  private report(live: Companion | null): void {
    const lifecycle = this.lifecycle;
    if (!lifecycle) return;
    const key = live?.key ?? null;
    if (key === this.reported && (!live || this.mounted.has(key as string))) return;
    if (key !== null && this.opening.has(key)) return;
    this.reported = key;
    if (!live) {
      void lifecycle.hideCompanions().catch((e) => console.warn("croft: companion hide", e));
      return;
    }
    this.opening.add(live.key);
    lifecycle
      .showCompanion(this.field, live.sprout, idOf(live))
      .then((state) => {
        // It may have been replaced while the state was read.
        if (this.reported === live.key && !this.mounted.has(live.key)) this.open(live, state);
      })
      .catch((error) => {
        console.warn("croft: companion show", error);
        if (!this.mounted.has(live.key)) this.open(live);
      })
      .finally(() => {
        this.opening.delete(live.key);
        this.requestUpdate();
      });
  }

  protected override updated(): void {
    this.apply();
  }

  private change(change: CompanionChange): void {
    this.dispatchEvent(
      new CustomEvent("croft-companion-change", { detail: change, bubbles: true, composed: true }),
    );
  }

  private drag(event: PointerEvent): void {
    const grip = event.currentTarget as HTMLElement;
    grip.setPointerCapture(event.pointerId);
    grip.dataset.dragging = "";
    this.toggleAttribute("data-resizing", true);
    const right = this.getBoundingClientRect().right;
    let width = this.width ?? WIDTH.initial;
    const move = (e: PointerEvent): void => {
      width = Math.round(Math.min(WIDTH.max, Math.max(WIDTH.min, right - e.clientX)));
      this.style.setProperty("--croft-companion-width", `${width}px`);
    };
    const end = (): void => {
      grip.removeEventListener("pointermove", move);
      grip.removeEventListener("pointerup", end);
      grip.removeEventListener("pointercancel", end);
      delete grip.dataset.dragging;
      this.toggleAttribute("data-resizing", false);
      this.change({ kind: "width", width });
    };
    grip.addEventListener("pointermove", move);
    grip.addEventListener("pointerup", end);
    grip.addEventListener("pointercancel", end);
  }

  override render() {
    const title = this.shown?.title ?? "";
    return html`<div class="grip" @pointerdown=${(e: PointerEvent) => this.drag(e)}></div>
      <div class="bar">
        <button
          type="button"
          aria-pressed=${this.keepOpen ? "true" : "false"}
          title="Keep open beside every sprout"
          @click=${() => this.change({ kind: "keep_open", on: !this.keepOpen })}
        >
          Keep open
        </button>
        <button
          type="button"
          title="Collapse"
          aria-label="Collapse ${title}"
          @click=${() => this.change({ kind: "mode", mode: "collapsed" })}
        >
          ⇥
        </button>
      </div>
      <div class="strip">
        <button
          type="button"
          title=${title}
          aria-label="Expand ${title}"
          @click=${() => this.change({ kind: "mode", mode: "docked" })}
        >
          ${this.shown ? this.shown.sprout_name.slice(0, 1) : nothing}
        </button>
      </div>
      <div class="views"></div>`;
  }
}

/** One icon per companion at the right edge; tapping opens or closes it. */
@customElement("croft-companion-rail")
export class CroftCompanionRail extends LitElement {
  static override styles = [
    tileStyles,
    css`
    :host {
      display: flex;
      flex-direction: column;
      gap: 4px;
      width: 40px;
      padding: 6px 4px;
      align-items: center;
      border-radius: var(--croft-panel-radius, 10px);
      background: var(--camo-color-surface-container-low);
    }
    :host([hidden]) {
      display: none;
    }
    button {
      width: 32px;
      height: 32px;
      padding: 0;
      display: grid;
      place-items: center;
      font: inherit;
      color: var(--camo-color-on-surface-variant);
      background: transparent;
      border: 0;
      border-radius: 8px;
      cursor: pointer;
    }
    button:hover {
      background: var(--camo-color-surface-container-highest);
    }
    button[aria-pressed="true"] {
      color: var(--camo-color-on-primary-container);
      background: var(--camo-color-primary-container);
    }
    /* A plain one-colour glyph in the theme's colour, never the sprout's tile. */
    .glyph {
      width: 20px;
      height: 20px;
      background: currentColor;
      mask: var(--croft-glyph) center / contain no-repeat;
      -webkit-mask: var(--croft-glyph) center / contain no-repeat;
    }
    :host([data-names]) {
      width: auto;
    }
    :host([data-names]) button {
      width: 32px;
      height: auto;
      min-height: 32px;
      padding: 6px 0;
      gap: 6px;
      grid-auto-flow: row;
      align-content: start;
    }
    .name {
      writing-mode: vertical-rl;
      font-size: 12px;
      white-space: nowrap;
    }
  `,
  ];

  @property({ attribute: false }) rail: readonly Companion[] = [];
  @property({ attribute: false }) shown: string | null = null;
  @property({ attribute: false }) look: IconLook = defaultLook;
  /** Also write each companion's name, as rotated text (FR-67). */
  @property({ type: Boolean }) names = false;

  protected override updated(): void {
    this.hidden = this.rail.length === 0;
    this.toggleAttribute("data-names", this.names);
  }

  override render() {
    return html`${this.rail.map(
      (companion) =>
        html`<button
          type="button"
          title=${`${companion.title} (${companion.sprout_name})`}
          aria-label=${`Toggle ${companion.title}`}
          aria-pressed=${this.shown === companion.key ? "true" : "false"}
          @click=${() =>
            this.dispatchEvent(
              new CustomEvent<CompanionChange>("croft-companion-change", {
                detail: { kind: "toggle", key: companion.key },
                bubbles: true,
                composed: true,
              }),
            )}
        >
          <span
            class="glyph"
            style=${`--croft-glyph: ${glyphUrl(glyphOf(companion).svg)}`}
          ></span>
          ${this.names ? html`<span class="name">${companion.title}</span>` : nothing}
        </button>`,
    )}`;
  }
}
