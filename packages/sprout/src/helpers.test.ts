// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import assert from "node:assert/strict";
import { test } from "node:test";
import {
  callSidecar,
  clipboard,
  onFullScreenChanged,
  readStream,
  readStreamBytes,
  setFullScreen,
} from "./helpers.js";
import { RpcPeer } from "./rpc.js";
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

test("FR-40 readStream asks streams.url and yields the body's chunks", async () => {
  const { view, host, close } = pair();
  host.handle("streams.url", (params) => ({ url: `sprout://a/.croft/stream/${params.streamId}` }));
  const body = new ReadableStream<Uint8Array>({
    start(controller) {
      controller.enqueue(new Uint8Array([1, 2]));
      controller.enqueue(new Uint8Array([3]));
      controller.close();
    },
  });
  const fetched: string[] = [];
  const fake = (async (url: string) => {
    fetched.push(url);
    return new Response(body);
  }) as unknown as typeof fetch;
  const chunks: number[][] = [];
  for await (const chunk of readStream(view, "s1", { fetch: fake })) chunks.push([...chunk]);
  assert.deepEqual(chunks, [[1, 2], [3]]);
  assert.deepEqual(fetched, ["sprout://a/.croft/stream/s1"]);
  const again = (async () => new Response(new Uint8Array([9, 8, 7]))) as unknown as typeof fetch;
  assert.deepEqual([...(await readStreamBytes(view, "s2", { fetch: again }))], [9, 8, 7]);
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
