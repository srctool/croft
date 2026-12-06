// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { METHODS, type MethodName } from "./generated/api.js";
import { ErrorCode, RpcError, RpcPeer, type WireMessage } from "./rpc.js";
import { messagePortTransport } from "./transports.js";

/** A view and a fake shell bridge, joined by a real MessageChannel. */
function pair(): { view: RpcPeer; bridge: RpcPeer; close: () => void } {
  const channel = new MessageChannel();
  const view = new RpcPeer(messagePortTransport(channel.port1 as never));
  const bridge = new RpcPeer(messagePortTransport(channel.port2 as never));
  return {
    view,
    bridge,
    close: () => {
      channel.port1.close();
      channel.port2.close();
    },
  };
}

test("US-7 a view client round-trips a typed call through a fake bridge", async () => {
  const { view, bridge, close } = pair();
  bridge.handle("projects.list", () => ({
    projects: [{ id: "p1", name: "croft", kinds: ["rust"] }],
  }));
  const { projects } = await view.request("projects.list");
  assert.equal(projects[0]?.name, "croft");
  close();
});

test("US-7 params reach the handler and a null result stays null", async () => {
  const { view, bridge, close } = pair();
  let seen: unknown;
  bridge.handle("commands.register", (params) => {
    seen = params;
    return null;
  });
  const result = await view.request("commands.register", { id: "bloom.refresh", title: "Refresh" });
  assert.equal(result, null);
  assert.deepEqual(seen, { id: "bloom.refresh", title: "Refresh" });
  close();
});

test("FR-40 an unknown method is -32601 with a stable code", async () => {
  const { view, close } = pair();
  await assert.rejects(view.request("notes.nope"), (error: unknown) => {
    assert.ok(error instanceof RpcError);
    assert.equal(error.code, ErrorCode.MethodNotFound);
    assert.equal(error.errorCode, "srctool-sprout-peer-methodNotFound");
    return true;
  });
  close();
});

test("FR-40 a handler's RpcError reaches the caller with its data", async () => {
  const { view, bridge, close } = pair();
  bridge.handle("secrets.get", () => {
    throw new RpcError(ErrorCode.PermissionDenied, "Permission denied", {
      code: "croft-broker-check-denied",
    });
  });
  await assert.rejects(view.request("secrets.get", { name: "token" }), (error: unknown) => {
    assert.ok(error instanceof RpcError);
    assert.equal(error.code, ErrorCode.PermissionDenied);
    assert.equal(error.errorCode, "croft-broker-check-denied");
    return true;
  });
  close();
});

test("FR-40 any other failure in a handler is -32603 and keeps its detail for logs", async () => {
  const { view, bridge, close } = pair();
  bridge.handle("storage.usage", () => {
    throw new Error("disk exploded");
  });
  await assert.rejects(view.request("storage.usage"), (error: unknown) => {
    assert.ok(error instanceof RpcError);
    assert.equal(error.code, ErrorCode.InternalError);
    assert.deepEqual((error.data as { detail: string }).detail, "disk exploded");
    return true;
  });
  close();
});

test("FR-40 aborting a call sends $/cancelRequest, stops the handler and rejects with -32001", async () => {
  const { view, bridge, close } = pair();
  let handlerSignal: AbortSignal | undefined;
  let started!: () => void;
  const hasStarted = new Promise<void>((resolve) => {
    started = resolve;
  });
  bridge.handle("process.spawn", (_params, { signal }) => {
    handlerSignal = signal;
    started();
    return new Promise(() => {});
  });
  const controller = new AbortController();
  const call = view.request("process.spawn", { command: "sleep" }, { signal: controller.signal });
  await hasStarted;
  controller.abort();
  await assert.rejects(
    call,
    (error: unknown) => error instanceof RpcError && error.code === ErrorCode.Cancelled,
  );
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.equal(handlerSignal?.aborted, true);
  close();
});

test("FR-40 a call aborted before it is sent never goes out", async () => {
  const { view, close } = pair();
  const controller = new AbortController();
  controller.abort();
  await assert.rejects(
    view.request("projects.list", undefined, { signal: controller.signal }),
    RpcError,
  );
  close();
});

test("FR-40 the other side cancelling a request answers -32001 once", async () => {
  // Drive the peer by hand to see exactly what it writes.
  const sent: WireMessage[] = [];
  let deliver!: (message: unknown) => void;
  const peer = new RpcPeer({
    send: (message) => sent.push(message),
    onMessage: (listener) => {
      deliver = listener;
    },
    onClose: () => {},
    close: () => {},
  });
  let signal: AbortSignal | undefined;
  peer.handle("jobs.start", (_params, context) => {
    signal = context.signal;
    return new Promise(() => {});
  });
  deliver({ jsonrpc: "2.0", id: 7, method: "jobs.start", params: { title: "t" } });
  deliver({ jsonrpc: "2.0", method: "$/cancelRequest", params: { id: 7 } });
  deliver({ jsonrpc: "2.0", method: "$/cancelRequest", params: { id: 7 } });
  await new Promise((resolve) => setTimeout(resolve, 10));
  assert.equal(signal?.aborted, true);
  assert.equal(sent.length, 1);
  assert.deepEqual(sent[0], {
    jsonrpc: "2.0",
    id: 7,
    error: { code: -32001, message: "Cancelled" },
  });
});

test("FR-40 notifications reach their handler and have no answer", async () => {
  const { view, bridge, close } = pair();
  const seen: unknown[] = [];
  view.onNotification("settings.changed", (params) => seen.push(params));
  bridge.notify("settings.changed", { key: "a", value: 1 });
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.deepEqual(seen, [{ key: "a", value: 1 }]);
  close();
});

test("FR-40 closing the transport fails calls still waiting", async () => {
  let closeIt!: () => void;
  const peer = new RpcPeer({
    send: () => {},
    onMessage: () => {},
    onClose: (listener) => {
      closeIt = listener;
    },
    close: () => {},
  });
  const call = peer.request("projects.list");
  closeIt();
  await assert.rejects(
    call,
    (error: unknown) =>
      error instanceof RpcError && error.errorCode === "srctool-sprout-peer-closed",
  );
  await assert.rejects(peer.request("projects.list"), RpcError);
});

test("FR-40 an id that isn't an integer or a string is an invalid request", () => {
  const sent: WireMessage[] = [];
  let deliver!: (message: unknown) => void;
  new RpcPeer({
    send: (message) => sent.push(message),
    onMessage: (listener) => {
      deliver = listener;
    },
    onClose: () => {},
    close: () => {},
  });
  deliver({ jsonrpc: "2.0", id: true, method: "x" });
  assert.equal(sent[0]?.error?.code, ErrorCode.InvalidRequest);
});

test("FR-40 every method has an example, and the TS table agrees with the Rust registry", () => {
  const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
  const examples = JSON.parse(
    readFileSync(resolve(root, "crates/croft-protocol/schema/examples.json"), "utf8"),
  ) as Record<string, unknown>;
  const names = Object.keys(METHODS).sort();
  assert.deepEqual(names, Object.keys(examples).sort());
  const bundle = JSON.parse(
    readFileSync(resolve(root, "crates/croft-protocol/schema/api.bundle.json"), "utf8"),
  ) as {
    "x-methods": Record<string, { kind: string }>;
  };
  assert.deepEqual(names, Object.keys(bundle["x-methods"]).sort());
  const typed: MethodName = "fs.read";
  assert.equal(METHODS[typed].direction, "sproutToHost");
});
