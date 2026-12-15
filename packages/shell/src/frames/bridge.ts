// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The bridge between the shell and the sandboxed frames of sprout views (FR-25, NFR-5; Architecture ›
 * A view calls the API). A frame can only `postMessage` to its parent. The bridge:
 *
 * - accepts a message only from a frame it created: it compares `event.source` with the frame's
 *   window, never what the message says about itself;
 * - **stamps the frame's sprout id** on what it forwards, replacing any `sprout` or `sproutId`
 *   the frame wrote, so a view can't speak for another sprout; the core (and the broker) trust
 *   that id (ADR-6);
 * - sends answers and notifications back to that frame only;
 * - asks a frame (`initialize`, `lifecycle.saveState`) and takes the answer from that frame only.
 *
 * It holds no DOM: a {@link FrameTarget} is how it talks to one frame, and `FrameHost` joins it to
 * real iframes. Calls go to a {@link BridgeHandler}, which is the core's plugin API from L2.
 */

/** One JSON-RPC message from a view, as the bridge forwards it, with the id it trusts. */
export interface BridgedMessage {
  /** The sprout the frame belongs to, set by the bridge. */
  sproutId: string;
  /** Which of the sprout's views sent it. */
  viewId: string;
  /** The frame itself, to tell two sets of the same views apart. */
  frame: FrameTarget;
  message: Record<string, unknown>;
}

/** What answers a request; it returns the `result`, or throws `{ code, message, data? }`. */
export type BridgeHandler = (call: BridgedMessage) => Promise<unknown> | unknown;

/** How the bridge reaches one frame. */
export interface FrameTarget {
  /** The frame's window; compared by identity with `event.source`. */
  readonly source: unknown;
  readonly sproutId: string;
  readonly viewId: string;
  post(message: unknown): void;
}

interface RpcError {
  code: number;
  message: string;
  data?: unknown;
}

function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function toRpcError(error: unknown): RpcError {
  if (isObject(error) && typeof error.code === "number" && typeof error.message === "string") {
    return {
      code: error.code,
      message: error.message,
      ...("data" in error ? { data: error.data } : {}),
    };
  }
  return {
    code: -32603,
    message: "Internal error",
    data: {
      code: "croft-shell-bridge-handlerFailed",
      detail: error instanceof Error ? error.message : String(error),
    },
  };
}

interface Pending {
  readonly frame: FrameTarget;
  resolve(result: unknown): void;
  reject(error: RpcError): void;
}

export class Bridge {
  readonly #frames: FrameTarget[] = [];
  readonly #pending = new Map<string, Pending>();
  #asked = 0;
  readonly #handler: BridgeHandler;

  constructor(handler: BridgeHandler) {
    this.#handler = handler;
  }

  add(frame: FrameTarget): void {
    this.#frames.push(frame);
  }

  /** Call it before the frame leaves the document: its window is gone afterwards. */
  remove(source: unknown): void {
    const index = this.#frames.findIndex((frame) => frame.source === source);
    if (index < 0) return;
    const [frame] = this.#frames.splice(index, 1);
    for (const pending of [...this.#pending.values()]) {
      if (pending.frame === frame) {
        pending.reject({ code: -32001, message: "The view was closed" });
      }
    }
  }

  /** Asks one frame; rejects with `{ code, message }` when it fails or takes too long. */
  request(
    frame: FrameTarget,
    method: string,
    params: unknown,
    timeoutMs: number,
  ): Promise<unknown> {
    this.#asked += 1;
    const id = `host-${this.#asked}`;
    return new Promise((resolve, reject) => {
      const done = (): void => {
        clearTimeout(timer);
        this.#pending.delete(id);
      };
      const pending: Pending = {
        frame,
        resolve: (result) => {
          done();
          resolve(result);
        },
        reject: (error) => {
          done();
          reject(error);
        },
      };
      const timer = setTimeout(
        () => pending.reject({ code: -32001, message: `${method} took too long` }),
        timeoutMs,
      );
      this.#pending.set(id, pending);
      frame.post({ jsonrpc: "2.0", id, method, params });
    });
  }

  #answer(frame: FrameTarget, message: Record<string, unknown>): void {
    const pending = typeof message.id === "string" ? this.#pending.get(message.id) : undefined;
    if (pending?.frame !== frame) return;
    if ("error" in message) pending.reject(toRpcError(message.error));
    else pending.resolve(message.result);
  }

  /** The frames of one sprout, for events that go to all its views. */
  framesOf(sproutId: string): FrameTarget[] {
    return this.#frames.filter((frame) => frame.sproutId === sproutId);
  }

  all(): readonly FrameTarget[] {
    return this.#frames;
  }

  /**
   * Handles a `message` event. Returns false when it wasn't from one of our frames (so another
   * listener may take it), true when it was handled or dropped.
   */
  async receive(source: unknown, data: unknown): Promise<boolean> {
    const frame = this.#frames.find((candidate) => candidate.source === source);
    if (!frame) return false;
    if (!isObject(data)) return true;
    // What the frame says about who it is, or where it's from, is ignored: the shell knows.
    const { sprout: _sprout, sproutId: _sproutId, viewId: _viewId, ...message } = data;
    const id = message.id;
    const isRequest =
      typeof message.method === "string" && (typeof id === "number" || typeof id === "string");
    if (typeof message.method !== "string") {
      this.#answer(frame, message);
      return true;
    }
    try {
      const result = await this.#handler({
        sproutId: frame.sproutId,
        viewId: frame.viewId,
        frame,
        message,
      });
      if (isRequest)
        frame.post({ jsonrpc: "2.0", id, result: result === undefined ? null : result });
    } catch (error) {
      if (isRequest) frame.post({ jsonrpc: "2.0", id, error: toRpcError(error) });
    }
    return true;
  }

  /** Sends a notification to every frame of a sprout (or to all frames when `sproutId` is left out). */
  notify(method: string, params: unknown, sproutId?: string): void {
    for (const frame of sproutId === undefined ? this.#frames : this.framesOf(sproutId)) {
      frame.post({ jsonrpc: "2.0", method, params });
    }
  }
}
