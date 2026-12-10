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
import type { Saved, Stage } from "./controller.ts";

/** The plugin API the shell speaks (`croft-protocol`). */
const API_VERSION = "0.2.0";
const START_TIMEOUT_MS = 5000;
const SAVE_TIMEOUT_MS = 2000;
const METHOD_NOT_FOUND = -32601;

interface Frame {
  readonly view: ViewInfo;
  readonly target: FrameTarget;
  readonly element: HTMLIFrameElement;
  /** Settles `true` once the view answered `initialize`. */
  readonly ready: Promise<boolean>;
}

interface Mounted {
  readonly box: HTMLElement;
  readonly sprout: string;
  readonly field: string;
  /** The instance's project; `null` for state that follows the field. */
  readonly project: string | null;
  readonly frames: Frame[];
  /** The topics each view listens to. */
  readonly topics: Map<FrameTarget, Set<string>>;
  /** The state it was opened with, so a view that never started keeps it. */
  readonly state: Record<string, unknown>;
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
        "side main" minmax(0, 1fr)
        "side bottom" auto / auto minmax(0, 1fr);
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
    }
    .side {
      grid-area: side;
      width: 240px;
    }
    .main {
      grid-area: main;
    }
    .bottom {
      grid-area: bottom;
      height: 200px;
    }
    .side:empty,
    .bottom:empty {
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
    .note {
      position: absolute;
      inset: 0;
      display: grid;
      place-content: center;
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

  private readonly mounted = new Map<string, Mounted>();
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
    if (method === "events.subscribe" && topic) {
      const topics = mounted.topics.get(frame) ?? new Set<string>();
      mounted.topics.set(frame, topics.add(topic));
      return null;
    }
    if (method === "events.publish" && topic?.startsWith(`${sproutId}.`)) {
      for (const [target, topics] of mounted.topics) {
        if (target !== frame && topics.has(topic)) {
          target.post({ jsonrpc: "2.0", method: "events.event", params: { topic, payload } });
        }
      }
      return null;
    }
    return this.calls(
      { field: mounted.field, project: mounted.project ?? this.activeProject, sprout: sproutId },
      method,
      params,
    );
  }

  /** Tells the views the field's look changed. */
  themeChanged(): void {
    this.host_?.theme.update();
  }

  has(key: string): boolean {
    return this.mounted.has(key);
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
    box.append(title, areas.side, areas.main, areas.bottom);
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
      field,
      project: opening.instance.project,
      frames,
      topics: new Map(),
      state,
      shown: false,
    };
    this.mounted.set(key, mounted);
    for (const view of opening.views) {
      const { frame, target } = this.frameHost.create(
        {
          sproutId: sprout,
          viewId: view.id,
          entry: view.entry,
          ...(view.src && { src: view.src }),
        },
        areas[view.area],
      );
      frames.push({
        view,
        target,
        element: frame,
        ready: this.start(frame, target, opening, field, state[view.id]),
      });
    }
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
