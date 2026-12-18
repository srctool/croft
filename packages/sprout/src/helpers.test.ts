// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import assert from "node:assert/strict";
import { test } from "node:test";
import {
  callSidecar,
  clipboard,
  MediaError,
  mediaUrl,
  onFullScreenChanged,
  readStream,
  readStreamBytes,
  setFullScreen,
} from "./helpers.js";
import { RpcError, RpcPeer } from "./rpc.js";
import { messagePortTransport } from "./transports.js";

function pair() {
  const channel = new MessageChannel();
  const view = new RpcPeer(messagePortTransport(channel.port1 as never));
  const host = new RpcPeer(messagePortTransport(channel.port2 as never));
  return {
    view,
    host,
    close: () => {
      channel.port1.close();
      channel.port2.close();
    },
  };
}

type Api = {
  "thumbs.render": { params: { uri: string }; result: { streamId: string } };
  "thumbs.count": { result: number };
};

test("FR-40 callSidecar wraps the method and params in sidecar.call and types the result", async () => {
  const { view, host, close } = pair();
  const seen: unknown[] = [];
  host.handle("sidecar.call", (params) => {
    seen.push(params);
    return params.method === "thumbs.count" ? 3 : { streamId: "s1" };
  });
  const render = await callSidecar<Api, "thumbs.render">(view, "thumbs.render", { uri: "u" });
  assert.equal(render.streamId, "s1");
  assert.equal(await callSidecar<Api, "thumbs.count">(view, "thumbs.count"), 3);
  assert.deepEqual(seen, [
    { method: "thumbs.render", params: { uri: "u" } },
    { method: "thumbs.count" },
  ]);
  close();
});

test("FR-49 readStream pulls with streams.read until the stream is done", async () => {
  const { view, host, close } = pair();
  const pieces = [
    { data: "AQI=", done: false },
    { data: "", done: false },
    { data: "Aw==", done: true },
  ];
  const asked: unknown[] = [];
  host.handle("streams.read", (params: unknown) => {
    asked.push(params);
    return pieces.shift();
  });
  const chunks: number[][] = [];
  for await (const chunk of readStream(view, "s1", { maxBytes: 2 })) chunks.push([...chunk]);
  assert.deepEqual(chunks, [[1, 2], [3]]);
  assert.deepEqual(asked, Array(3).fill({ streamId: "s1", maxBytes: 2 }));
  pieces.push({ data: "CQgH", done: true });
  assert.deepEqual([...(await readStreamBytes(view, "s2"))], [9, 8, 7]);
  close();
});

test("FR-49 mediaUrl returns the Range URL where the host serves it", async () => {
  const { view, host, close } = pair();
  host.handle("fs.streamUrl", () => ({ url: "sprout://a/.croft/stream/t1" }));
  const media = await mediaUrl(view, "croft://local/p/clip.mp4");
  assert.equal(media.url, "sprout://a/.croft/stream/t1");
  close();
});

test("FR-49 mediaUrl pulls the file into a blob where the host says -32004, up to the limit", async () => {
  const { view, host, close } = pair();
  host.handle("fs.streamUrl", () => {
    throw new RpcError(-32004, "Not available here");
  });
  host.handle("fs.stat", () => ({ kind: "file", size: 3 }));
  host.handle("streams.open", (params) => {
    assert.equal(params.uri, "croft://local/p/clip.mp4");
    return { streamId: "f1" };
  });
  host.handle("streams.read", () => ({ data: "AQID", done: true }));
  let closed = 0;
  host.handle("streams.close", () => {
    closed += 1;
    return null;
  });
  const media = await mediaUrl(view, "croft://local/p/clip.mp4");
  assert.match(media.url, /^blob:/);
  media.release();
  assert.equal(closed, 1);
  // A file over the limit says why instead of failing quietly.
  await assert.rejects(
    mediaUrl(view, "croft://local/p/clip.mp4", { limit: 2 }),
    (error: Error) => error instanceof MediaError && /can't seek/.test(error.message),
  );
  close();
});

test("FR-40 full screen and clipboard helpers use their methods", async () => {
  const { view, host, close } = pair();
  const calls: unknown[] = [];
  let text: string | undefined;
  host.handle("ui.setFullScreen", (params) => {
    calls.push(params);
    return null;
  });
  host.handle("clipboard.write", (params) => {
    text = params.items[0]?.data;
    return null;
  });
  host.handle("clipboard.read", () => ({
    items: text === undefined ? [] : [{ type: "text/plain", data: text }],
  }));
  await setFullScreen(view, true);
  assert.deepEqual(calls, [{ on: true }]);
  const changes: boolean[] = [];
  onFullScreenChanged(view, (on) => changes.push(on));
  host.notify("ui.fullScreenChanged", { on: false });
  await new Promise((ok) => setTimeout(ok, 10));
  assert.deepEqual(changes, [false]);
  assert.equal(await clipboard.readText(view), undefined);
  await clipboard.writeText(view, "hello");
  assert.equal(await clipboard.readText(view), "hello");
  close();
});
