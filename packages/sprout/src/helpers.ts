// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Typed wrappers over the plugin API 0.2 additions: a view's calls to its own sidecar (ADR-66),
 * reading a sidecar's stream (ADR-65), full screen and the clipboard. They take any `RpcPeer`
 * (a `ViewClient` is one) so they work with the fake host and the real one alike.
 */

import type { RequestOptions, RpcPeer } from "./rpc.js";

/** The methods a sprout's sidecar serves, for typing `callSidecar`: name to params and result. */
export type SidecarMethods = Record<string, { params?: unknown; result: unknown }>;

/**
 * Calls a method of the sprout's own sidecar (`sidecar.call`). `Methods` is the sprout's own
 * table of names, params and results; nothing in the contract carries it.
 *
 * ```ts
 * type Api = { "thumbnails.render": { params: { uri: string }; result: { streamId: string } } };
 * const { streamId } = await callSidecar<Api, "thumbnails.render">(croft, "thumbnails.render", { uri });
 * ```
 */
export function callSidecar<Methods extends SidecarMethods, M extends keyof Methods & string>(
  peer: RpcPeer,
  method: M,
  ...args: "params" extends keyof Methods[M]
    ? [params: Methods[M]["params"], options?: RequestOptions]
    : [params?: undefined, options?: RequestOptions]
): Promise<Methods[M]["result"]> {
  const [params, options] = args;
  return peer.request(
    "sidecar.call",
    { method, ...(params === undefined ? {} : { params: params as never }) },
    options,
  ) as Promise<Methods[M]["result"]>;
}

/**
 * Reads the bytes of a stream a sidecar opened (`streams.url`, ADR-65) as they arrive. The
 * sidecar closes the stream when it is done; the host serves the URL on the sprout's own
 * origin, so a plain `fetch` is allowed by the frame's CSP.
 */
export async function* readStream(
  peer: RpcPeer,
  streamId: string,
  options: { signal?: AbortSignal; fetch?: typeof fetch } = {},
): AsyncGenerator<Uint8Array, void, void> {
  const { url } = await peer.request("streams.url", { streamId });
  const doFetch = options.fetch ?? fetch;
  const response = await doFetch(url, options.signal ? { signal: options.signal } : {});
  if (!response.ok || !response.body) {
    throw new Error(`The stream ${streamId} answered ${response.status}`);
  }
  const reader = response.body.getReader();
  try {
    for (;;) {
      const { done, value } = await reader.read();
      if (done) return;
      if (value) yield value;
    }
  } finally {
    reader.releaseLock();
  }
}

/** Reads a whole stream into one buffer. */
export async function readStreamBytes(
  peer: RpcPeer,
  streamId: string,
  options: { signal?: AbortSignal; fetch?: typeof fetch } = {},
): Promise<Uint8Array> {
  const chunks: Uint8Array[] = [];
  let length = 0;
  for await (const chunk of readStream(peer, streamId, options)) {
    chunks.push(chunk);
    length += chunk.length;
  }
  const bytes = new Uint8Array(length);
  let offset = 0;
  for (const chunk of chunks) {
    bytes.set(chunk, offset);
    offset += chunk.length;
  }
  return bytes;
}

/** Asks the host for full screen (`ui.setFullScreen`); only the focused, visible view may. */
export async function setFullScreen(peer: RpcPeer, on: boolean): Promise<void> {
  await peer.request("ui.setFullScreen", { on });
}

/** Calls `handler` when full screen begins or ends, including when the user leaves it with Esc. */
export function onFullScreenChanged(peer: RpcPeer, handler: (on: boolean) => void): void {
  peer.onNotification("ui.fullScreenChanged", (params) => handler(params.on));
}

/** The clipboard through the host (`clipboard.write` and `clipboard.read`, text/plain). */
export const clipboard = {
  async writeText(peer: RpcPeer, text: string): Promise<void> {
    await peer.request("clipboard.write", { items: [{ type: "text/plain", data: text }] });
  },
  async readText(peer: RpcPeer): Promise<string | undefined> {
    const { items } = await peer.request("clipboard.read", { types: ["text/plain"] });
    return items.find((item) => item.type === "text/plain")?.data;
  },
};
