// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import assert from "node:assert/strict";
import { test } from "node:test";
import { ErrorCode, RpcError, RpcPeer } from "./rpc.js";
import { messagePortTransport } from "./transports.js";
import { ViewClient } from "./view.js";

test("US-7 a view answers the host's initialize and learns the sprout, locale and theme", async () => {
  const channel = new MessageChannel();
  const view = new ViewClient(messagePortTransport(channel.port1 as never), {
    capabilities: { notes: true },
  });
  const host = new RpcPeer(messagePortTransport(channel.port2 as never));
  const params = {
    apiVersion: "0.1.0",
    sprout: { id: "srctool.sample", version: "0.1.0" },
    field: { id: "software" },
    device: { id: "local" },
    locale: "id-ID",
    theme: { "--camo-color-primary": "#61afef" },
  };
  assert.deepEqual(await host.request("initialize", params), { capabilities: { notes: true } });
  host.notify("initialized");
  assert.deepEqual(await view.ready, params);
  assert.equal(view.initialize?.locale, "id-ID");
  assert.equal(await host.request("shutdown"), null);
  channel.port1.close();
  channel.port2.close();
});

test("FR-40 a fallback handler serves every method nobody claimed, and own handlers win", async () => {
  const channel = new MessageChannel();
  const client = new RpcPeer(messagePortTransport(channel.port1 as never));
  const host = new RpcPeer(messagePortTransport(channel.port2 as never));
  host.handle("projects.list", () => ({ projects: [] }));
  host.fallback((method, params) => {
    if (method === "fs.read") return { content: "x", encoding: "utf8" as const, params };
    throw new RpcError(ErrorCode.NotFound, "nope");
  });
  assert.deepEqual(await client.request("projects.list"), { projects: [] });
  assert.deepEqual(await client.request("fs.read", { uri: "croft://local/p/a" }), {
    content: "x",
    encoding: "utf8",
    params: { uri: "croft://local/p/a" },
  });
  await assert.rejects(
    client.request("notes.missing"),
    (e: unknown) => e instanceof RpcError && e.code === ErrorCode.NotFound,
  );
  channel.port1.close();
  channel.port2.close();
});
