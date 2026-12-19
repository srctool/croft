// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Typed wrappers over the plugin API 0.2 additions: a view's calls to its own sidecar (ADR-66),
 * pulling a stream (ADR-70), full screen and the clipboard. They take any `RpcPeer`
 * (a `ViewClient` is one) so they work with the fake host and the real one alike.
 */

import { playFragmented } from "./media-source.js";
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

const decode = (text: string): Uint8Array =>
  Uint8Array.from(atob(text), (char) => char.charCodeAt(0));

/**
 * Pulls the bytes of a stream with `streams.read` (ADR-70): a stream a sidecar opened, or one
 * opened on a file with `streams.open({ uri, offset })`. Each read waits until there is data; the
 * generator ends when the stream is closed and drained. On the same terms on every OS.
 */
export async function* readStream(
  peer: RpcPeer,
  streamId: string,
  options: { signal?: AbortSignal; maxBytes?: number } = {},
): AsyncGenerator<Uint8Array, void, void> {
  for (;;) {
    options.signal?.throwIfAborted();
    const { data, done } = await peer.request("streams.read", {
      streamId,
      ...(options.maxBytes === undefined ? {} : { maxBytes: options.maxBytes }),
    });
    if (data) yield decode(data);
    if (done) return;
  }
}

/** Reads a whole stream into one buffer. */
export async function readStreamBytes(
  peer: RpcPeer,
  streamId: string,
  options: { signal?: AbortSignal; maxBytes?: number } = {},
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

/** The largest file the media helper pulls into a `blob:` URL (measured on L2-4a: about 1 s). */
export const BLOB_LIMIT = 64 * 1024 * 1024;

/** Why the media helper can't play a file here (ADR-70). */
export class MediaError extends Error {
  override readonly name = "MediaError";
}

/** A playable URL for a media element, and what to do when the element is done with it. */
export interface MediaSource_ {
  readonly url: string;
  /** Points `element` at the media: `src = url`, or for Media Source the way the webview takes. */
  attach(element: HTMLMediaElement): void;
  release(): void;
}

const byUrl = (url: string, release: () => void): MediaSource_ => ({
  url,
  attach(element) {
    element.src = url;
  },
  release,
});

/**
 * A URL a `<video>` or `<audio>` element can play for a file (`fs.streamUrl`, ADR-70). Where the
 * webview plays Croft's Range URLs (macOS and Windows) that is the URL, and the element seeks as
 * it likes. Where it doesn't (Linux: the host answers `-32004`) the helper pulls the file with
 * `streams` into a `blob:` URL, up to `limit` bytes. A larger fragmented MP4 plays through Media
 * Source (`attach` the result to the element, not just `url`). Any other large file can't be played
 * with seeking there, and says so rather than failing quietly.
 */
export async function mediaUrl(
  peer: RpcPeer,
  uri: string,
  options: { limit?: number; signal?: AbortSignal } = {},
): Promise<MediaSource_> {
  try {
    const { url } = await peer.request("fs.streamUrl", { uri });
    return byUrl(url, () => undefined);
  } catch (error) {
    if ((error as { code?: number }).code !== -32004) throw error;
  }
  const limit = options.limit ?? BLOB_LIMIT;
  const { size } = await peer.request("fs.stat", { uri });
  if (size > limit) {
    try {
      return await playFragmented(
        peer,
        uri,
        size,
        options.signal ? { signal: options.signal } : {},
      );
    } catch (error) {
      throw new MediaError(
        `This webview can't seek in a file this large (${size} bytes, the limit is ${limit}), and it can't be played in pieces: ${(error as Error).message}`,
      );
    }
  }
  const { streamId } = await peer.request("streams.open", { kind: "media", uri });
  try {
    const bytes = await readStreamBytes(peer, streamId, options);
    const url = URL.createObjectURL(new Blob([bytes.slice().buffer]));
    return byUrl(url, () => URL.revokeObjectURL(url));
  } finally {
    await peer.request("streams.close", { streamId }).catch(() => undefined);
  }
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
