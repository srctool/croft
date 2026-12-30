// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import assert from "node:assert/strict";
import { test } from "node:test";
import { ErrorCode, METHODS, RpcError } from "@srctool/sprout";
import { type Endpoint, FakeHost, type FakeManifest } from "./host.js";

const manifest = (permissions: string[]): FakeManifest => ({
  id: "srctool.sample",
  name: "Sample",
  version: "0.1.0",
  permissions,
  views: [{ id: "main", entry: "views/index.html" }],
  sidecar: true,
});

const view = { endpoint: "view" };
const sidecar = { endpoint: "sidecar" };
const root = "croft://local/demo/";

/** An endpoint that records what the host sends it. */
function recorder(answers: Record<string, unknown> = {}) {
  const notified: Array<{ method: string; params: unknown }> = [];
  const requested: Array<{ method: string; params: unknown }> = [];
  const endpoint: Endpoint = {
    request: async (method, params) => {
      requested.push({ method, params });
      return answers[method] ?? null;
    },
    notify: (method, params) => {
      notified.push({ method, params });
    },
  };
  return { endpoint, notified, requested };
}

async function code(promise: Promise<unknown>): Promise<number | undefined> {
  try {
    await promise;
  } catch (error) {
    return error instanceof RpcError ? error.code : undefined;
  }
  return undefined;
}

test("US-7 a call outside the declared permissions is denied with -32000 and logged", async () => {
  const host = new FakeHost({ manifest: manifest(["fs.read"]), files: { "a.txt": "hello" } });
  assert.equal(
    ((await host.call(view, "fs.read", { uri: `${root}a.txt` })) as { content: string }).content,
    "hello",
  );
  assert.equal(
    await code(host.call(view, "fs.write", { uri: `${root}a.txt`, content: "x" })),
    ErrorCode.PermissionDenied,
  );
  assert.equal(
    await code(host.call(view, "secrets.get", { name: "token" })),
    ErrorCode.PermissionDenied,
  );
  assert.equal(host.readText("a.txt"), "hello");
  assert.deepEqual(
    host.calls.map((c) => [c.method, c.outcome]),
    [
      ["fs.read", "ok"],
      ["fs.write", "denied"],
      ["secrets.get", "denied"],
    ],
  );
});

test("US-7 the denial names the missing permission for the author, in data.detail", async () => {
  const host = new FakeHost({ manifest: manifest([]) });
  await assert.rejects(host.call(view, "process.spawn", { command: "git" }), (error: unknown) => {
    assert.ok(error instanceof RpcError);
    assert.equal((error.data as { code: string }).code, "croft-fake-host-broker-denied");
    assert.match((error.data as { detail: string }).detail, /process.*srctool\.sample/);
    return true;
  });
});

test("US-7 files round-trip through fs: write, read, list, stat, rename, delete", async () => {
  const host = new FakeHost({ manifest: manifest(["fs.read", "fs.write"]) });
  await host.call(view, "fs.write", {
    uri: `${root}notes/a.md`,
    content: "# A",
    createParents: true,
  });
  assert.deepEqual(await host.call(view, "fs.read", { uri: `${root}notes/a.md` }), {
    content: "# A",
    encoding: "utf8",
    size: 3,
  });
  const listing = (await host.call(view, "fs.list", { uri: `${root}notes` })) as {
    entries: Array<{ name: string; uri: string }>;
  };
  assert.deepEqual(
    listing.entries.map((e) => [e.name, e.uri]),
    [["a.md", `${root}notes/a.md`]],
  );
  assert.equal(
    ((await host.call(view, "fs.stat", { uri: `${root}notes/a.md` })) as { size: number }).size,
    3,
  );
  await host.call(view, "fs.rename", { from: `${root}notes/a.md`, to: `${root}notes/b.md` });
  assert.equal(host.readText("notes/b.md"), "# A");
  assert.equal(
    await code(host.call(view, "fs.read", { uri: `${root}notes/a.md` })),
    ErrorCode.NotFound,
  );
  await host.call(view, "fs.delete", { uri: `${root}notes` });
  assert.equal(await code(host.call(view, "fs.list", { uri: `${root}notes` })), ErrorCode.NotFound);
});

test("FR-40 fs reads and writes base64 for binary data", async () => {
  const host = new FakeHost({ manifest: manifest(["fs.read", "fs.write"]) });
  await host.call(view, "fs.write", { uri: `${root}a.bin`, content: "AAEC", encoding: "base64" });
  const result = (await host.call(view, "fs.read", {
    uri: `${root}a.bin`,
    encoding: "base64",
  })) as { content: string; size: number };
  assert.equal(result.content, "AAEC");
  assert.equal(result.size, 3);
});

test("FR-40 fs is scoped to the project and refuses traversal", async () => {
  const host = new FakeHost({
    manifest: manifest(["fs.read", "fs.write"]),
    files: { "a.txt": "x" },
  });
  assert.equal(
    await code(host.call(view, "fs.read", { uri: "croft://local/other/a.txt" })),
    ErrorCode.PermissionDenied,
  );
  assert.equal(
    await code(host.call(view, "fs.read", { uri: "croft://remote/demo/a.txt" })),
    ErrorCode.PermissionDenied,
  );
  assert.equal(
    await code(host.call(view, "fs.read", { uri: `${root}../x` })),
    ErrorCode.PermissionDenied,
  );
  assert.equal(
    await code(host.call(view, "fs.read", { uri: "/etc/passwd" })),
    ErrorCode.InvalidParams,
  );
  assert.equal(await code(host.call(view, "fs.read", {})), ErrorCode.InvalidParams);
});

test("FR-40 events reach the other half of the sprout, and topics are namespaced by sprout id", async () => {
  const host = new FakeHost({ manifest: manifest([]) });
  const side = recorder();
  host.attach("sidecar", side.endpoint);
  await host.call(sidecar, "events.subscribe", { topic: "srctool.sample.changed" });
  await host.call(view, "events.publish", { topic: "srctool.sample.changed", payload: { n: 1 } });
  assert.deepEqual(side.notified, [
    { method: "events.event", params: { topic: "srctool.sample.changed", payload: { n: 1 } } },
  ]);

  assert.equal(
    await code(host.call(view, "events.publish", { topic: "srctool.other.changed", payload: 1 })),
    ErrorCode.PermissionDenied,
  );
  await host.call(sidecar, "events.unsubscribe", { topic: "srctool.sample.changed" });
  await host.call(view, "events.publish", { topic: "srctool.sample.changed", payload: 2 });
  assert.equal(side.notified.length, 1);
});

test("FR-40 host events go to subscribers", async () => {
  const host = new FakeHost({ manifest: manifest([]) });
  const v = recorder();
  host.attach("view", v.endpoint);
  await host.call(view, "events.subscribe", { topic: "theme.changed" });
  host.emit("theme.changed", { tokens: { "--camo-color-primary": "#fff" } });
  assert.equal(v.notified[0]?.method, "events.event");
});

test("FR-40 fs.watch tells the watching half about changes under the folder", async () => {
  const host = new FakeHost({ manifest: manifest(["fs.read", "fs.write"]) });
  const side = recorder();
  host.attach("sidecar", side.endpoint);
  const { watchId } = (await host.call(sidecar, "fs.watch", { uri: root, recursive: true })) as {
    watchId: string;
  };
  await host.call(view, "fs.write", { uri: `${root}new.txt`, content: "x" });
  await host.call(view, "fs.write", { uri: `${root}new.txt`, content: "y" });
  assert.deepEqual(
    side.notified.map((n) => (n.params as { kind: string }).kind),
    ["created", "modified"],
  );
  const first = side.notified[0];
  assert.ok(first);
  assert.equal((first.params as { watchId: string }).watchId, watchId);
  await host.call(sidecar, "fs.unwatch", { watchId });
  await host.call(view, "fs.delete", { uri: `${root}new.txt` });
  assert.equal(side.notified.length, 2);
});

test("US-7 the host sends initialize then initialized to each half, as it would a real sidecar", async () => {
  const host = new FakeHost({
    manifest: manifest([]),
    locale: "id-ID",
    theme: { "--camo-color-primary": "#61afef" },
  });
  const side = recorder({ initialize: { capabilities: { notes: true } } });
  host.attach("sidecar", side.endpoint);
  assert.deepEqual(await host.start("sidecar"), { capabilities: { notes: true } });
  assert.equal(side.requested[0]?.method, "initialize");
  assert.deepEqual(side.requested[0]?.params, {
    apiVersion: "0.11.0",
    sprout: { id: "srctool.sample", version: "0.1.0" },
    field: { id: "software" },
    device: { id: "local" },
    locale: "id-ID",
    theme: { "--camo-color-primary": "#61afef" },
  });
  assert.equal(side.notified[0]?.method, "initialized");
  await host.stop("sidecar");
  assert.equal(side.requested[1]?.method, "shutdown");
  assert.equal(side.notified[1]?.method, "exit");
});

test("FR-40 commands, settings, secrets, ui and jobs behave", async () => {
  const host = new FakeHost({
    manifest: manifest(["secrets"]),
    settings: { "thumbnails.size": 128 },
  });
  const v = recorder({ "commands.execute": { ran: true } });
  host.attach("view", v.endpoint);
  await host.call(view, "commands.register", { id: "sample.refresh", title: "Refresh" });
  assert.deepEqual(
    await host.call(sidecar, "commands.execute", { id: "sample.refresh", args: [1] }),
    { ran: true },
  );
  assert.equal(
    await code(host.call(sidecar, "commands.execute", { id: "nope" })),
    ErrorCode.NotFound,
  );

  assert.deepEqual(await host.call(view, "settings.get", { key: "thumbnails.size" }), {
    value: 128,
  });
  assert.deepEqual(await host.call(view, "settings.get", { key: "missing" }), { value: null });

  await host.call(view, "secrets.set", { name: "token", value: "s3cret" });
  assert.deepEqual(await host.call(view, "secrets.get", { name: "token" }), { value: "s3cret" });
  await host.call(view, "secrets.delete", { name: "token" });
  assert.deepEqual(await host.call(view, "secrets.get", { name: "token" }), { value: null });

  await host.call(view, "ui.notify", { level: "info", title: "Done", message: "Saved" });
  assert.deepEqual(host.notifications, [{ level: "info", title: "Done", message: "Saved" }]);
  assert.deepEqual(await host.call(view, "ui.quickPick", { items: [{ id: "a", label: "A" }] }), {
    ids: ["a"],
  });
  assert.deepEqual(await host.call(view, "ui.confirm", { message: "Sure?" }), { confirmed: true });

  const { token } = (await host.call(sidecar, "jobs.start", { title: "Scanning" })) as {
    token: string;
  };
  await host.call(sidecar, "jobs.update", { token, fraction: 0.5 });
  await host.call(sidecar, "jobs.finish", { token });
  assert.deepEqual(host.jobs.get(token), { title: "Scanning", fraction: 0.5, done: true });
});

test("FR-40 what the fake host can't model answers -32004, after the permission check", async () => {
  const host = new FakeHost({ manifest: manifest(["process", "terminal", "network"]) });
  for (const method of [
    "process.spawn",
    "terminal.open",
    "http.request",
    "tools.ensure",
    "providers.call",
  ]) {
    assert.equal(
      await code(host.call(view, method, { command: "x" })),
      ErrorCode.NotAvailable,
      method,
    );
  }
  assert.deepEqual(await host.call(view, "providers.available", { interface: "scm" }), {
    available: false,
  });
});

test("FR-40 a program in storage needs process.storage; a bare name needs only process", async () => {
  const named = new FakeHost({ manifest: manifest(["process"]) });
  assert.equal(
    await code(named.call(view, "process.spawn", { command: "bin/ffmpeg" })),
    ErrorCode.PermissionDenied,
  );
  assert.equal(
    await code(named.call(view, "process.spawn", { command: "git" })),
    ErrorCode.NotAvailable,
  );
  const kept = new FakeHost({ manifest: manifest(["process", "process.storage"]) });
  assert.equal(
    await code(kept.call(view, "process.spawn", { command: "bin/ffmpeg" })),
    ErrorCode.NotAvailable,
  );
});

test("FR-40 binary seed files read back byte for byte, and fs.streamUrl serves them", async () => {
  const host = new FakeHost({
    manifest: manifest(["fs.read"]),
    binaryFiles: { "img/pixel.png": "iVBORwD/" },
  });
  const stat = (await host.call(view, "fs.stat", { uri: `${root}img/pixel.png` })) as {
    size: number;
  };
  assert.equal(stat.size, 6);
  const { url } = (await host.call(view, "fs.streamUrl", { uri: `${root}img/pixel.png` })) as {
    url: string;
  };
  assert.match(url, /^blob:/);
});

test("FR-49 fs.imageUrl answers ready with a URL for a file and -32602 for a size that isn't one (#175)", async () => {
  const host = new FakeHost({
    manifest: manifest(["fs.read"]),
    binaryFiles: { "img/pixel.png": "iVBORwD/" },
  });
  const uri = `${root}img/pixel.png`;
  const answer = (await host.call(view, "fs.imageUrl", { uri, size: "grid" })) as {
    state: string;
    url: string;
  };
  assert.equal(answer.state, "ready");
  assert.match(answer.url, /^blob:/);
  await assert.rejects(host.call(view, "fs.imageUrl", { uri, size: "huge" }), { code: -32602 });
});

test("FR-49 streamUrls: false makes fs.streamUrl answer -32004 as the real host does on Linux", async () => {
  const host = new FakeHost({
    manifest: manifest(["fs.read"]),
    binaryFiles: { "img/pixel.png": "iVBORwD/" },
    streamUrls: false,
  });
  await assert.rejects(
    host.call(view, "fs.streamUrl", { uri: `${root}img/pixel.png` }),
    (error: { code?: number }) => error.code === -32004,
  );
});

test("FR-40 streams: open, write base64 chunks, close, and the host keeps the bytes", async () => {
  const host = new FakeHost({ manifest: manifest([]) });
  const { streamId } = (await host.call(sidecar, "streams.open", { kind: "thumbnail" })) as {
    streamId: string;
  };
  assert.ok(streamId);
  assert.equal(await host.call(sidecar, "streams.write", { streamId, data: "AAEC" }), null);
  assert.equal(await host.call(sidecar, "streams.write", { streamId, data: "Aw==" }), null);
  assert.equal(host.streams.get(streamId)?.closed, false);
  assert.equal(await host.call(sidecar, "streams.close", { streamId }), null);
  const stream = host.streams.get(streamId);
  assert.equal(stream?.kind, "thumbnail");
  assert.equal(stream?.closed, true);
  assert.deepEqual([...(host.streamBytes(streamId) ?? [])], [0, 1, 2, 3]);
});

test("FR-40 streams: ids are distinct, and a bad id, a closed stream or bad base64 is -32602", async () => {
  const host = new FakeHost({ manifest: manifest([]) });
  const open = async () =>
    ((await host.call(sidecar, "streams.open", { kind: "video" })) as { streamId: string })
      .streamId;
  const first = await open();
  assert.notEqual(first, await open());
  assert.equal(
    await code(host.call(sidecar, "streams.write", { streamId: "nope", data: "AAEC" })),
    ErrorCode.InvalidParams,
  );
  assert.equal(
    await code(host.call(sidecar, "streams.write", { streamId: first, data: "***" })),
    ErrorCode.InvalidParams,
  );
  assert.equal(await code(host.call(sidecar, "streams.open", {})), ErrorCode.InvalidParams);
  await host.call(sidecar, "streams.close", { streamId: first });
  assert.equal(
    await code(host.call(sidecar, "streams.write", { streamId: first, data: "AAEC" })),
    ErrorCode.InvalidParams,
  );
  assert.equal(
    await code(host.call(sidecar, "streams.close", { streamId: first })),
    ErrorCode.InvalidParams,
  );
});

test("FR-40 every method a sprout may call has a handler, and an unknown one is -32601", async () => {
  const host = new FakeHost({
    manifest: manifest(["fs.read", "fs.write", "process", "terminal", "network", "secrets"]),
  });
  for (const [name, info] of Object.entries(METHODS)) {
    if (info.kind !== "request" || info.direction === "hostToSprout") continue;
    const outcome = await code(host.call(view, name, {}));
    assert.notEqual(outcome, ErrorCode.MethodNotFound, `${name} has no handler`);
  }
  assert.equal(await code(host.call(view, "notes.count", {})), ErrorCode.MethodNotFound);
  // Methods only the host calls aren't served to a sprout.
  assert.equal(await code(host.call(view, "mcp.call", {})), ErrorCode.MethodNotFound);
});

test("US-7 manifest commands are registered and run by the sidecar, or by a view alone", async () => {
  const commands = [{ id: "sample.refresh", title: "Refresh" }];
  for (const sidecar of [true, false]) {
    const host = new FakeHost({ manifest: { ...manifest([]), commands, sidecar } });
    const halves = {
      view: recorder({ "commands.execute": "by view" }),
      sidecar: recorder({ "commands.execute": "by sidecar" }),
    };
    host.attach("view", halves.view.endpoint);
    host.attach("sidecar", halves.sidecar.endpoint);
    const run = () => host.call(view, "commands.execute", { id: "sample.refresh", args: [1] });
    assert.equal(await run(), sidecar ? "by sidecar" : "by view");
    // Registering the same id at run time takes it over.
    await host.call({ endpoint: "view" }, "commands.register", commands[0]);
    assert.equal(await run(), "by view");
  }
});

const withManifest = (
  permissions: string[],
  extra: Partial<FakeManifest> = {},
  options: Partial<ConstructorParameters<typeof FakeHost>[0]> = {},
) =>
  new FakeHost({
    manifest: { ...manifest(permissions), ...extra },
    files: { "a.txt": "hi" },
    ...options,
  });

test("FR-40 sidecar.call goes from a view to the sprout's own sidecar, errors included", async () => {
  const host = withManifest([]);
  const { endpoint, requested } = recorder({ "thumbs.render": { ok: 1 } });
  host.attach("sidecar", endpoint);
  assert.deepEqual(
    await host.call(view, "sidecar.call", { method: "thumbs.render", params: { size: 64 } }),
    { ok: 1 },
  );
  assert.deepEqual(requested, [{ method: "thumbs.render", params: { size: 64 } }]);
  assert.equal(
    await code(host.call(sidecar, "sidecar.call", { method: "x" })),
    ErrorCode.PermissionDenied,
  );
  const failing: Endpoint = {
    request: async () => {
      throw new RpcError(-32011, "no such photo");
    },
    notify: () => {},
  };
  host.attach("sidecar", failing);
  assert.equal(await code(host.call(view, "sidecar.call", { method: "x" })), -32011);
});

test("FR-40 sidecar.call answers -32004 without a sidecar", async () => {
  const none = withManifest([], { sidecar: false });
  assert.equal(
    await code(none.call(view, "sidecar.call", { method: "x" })),
    ErrorCode.NotAvailable,
  );
  const detached = withManifest([]);
  assert.equal(
    await code(detached.call(view, "sidecar.call", { method: "x" })),
    ErrorCode.NotAvailable,
  );
});

test("FR-40 fs.localPath is for sidecars with fs.direct and gives a path inside the project", async () => {
  const host = withManifest(["fs.direct", "fs.read"], {}, { localRoot: "/home/a/proj/" });
  assert.deepEqual(await host.call(sidecar, "fs.localPath", { uri: `${root}photos/a.jpg` }), {
    path: "/home/a/proj/photos/a.jpg",
  });
  assert.equal(
    await code(host.call(view, "fs.localPath", { uri: `${root}a.txt` })),
    ErrorCode.PermissionDenied,
  );
  assert.equal(
    await code(host.call(sidecar, "fs.localPath", { uri: "croft://phone/demo/a.txt" })),
    ErrorCode.NotAvailable,
  );
  const without = withManifest(["fs.read"]);
  assert.equal(
    await code(without.call(sidecar, "fs.localPath", { uri: `${root}a.txt` })),
    ErrorCode.PermissionDenied,
  );
});

test("FR-40 fs.reveal needs fs.read and records the file", async () => {
  const host = withManifest(["fs.read"]);
  await host.call(view, "fs.reveal", { uri: `${root}a.txt` });
  assert.deepEqual(host.revealed, [`${root}a.txt`]);
  assert.equal(
    await code(withManifest([]).call(view, "fs.reveal", { uri: `${root}a.txt` })),
    ErrorCode.PermissionDenied,
  );
});

test("FR-49 streams.read pulls a sidecar's bytes in pieces and says when it is done", async () => {
  const host = withManifest([]);
  const { streamId } = (await host.call(sidecar, "streams.open", { kind: "thumbnail" })) as {
    streamId: string;
  };
  await host.call(sidecar, "streams.write", { streamId, data: "AAEC" });
  assert.deepEqual(await host.call(view, "streams.read", { streamId, maxBytes: 2 }), {
    data: "AAE=",
    done: false,
  });
  // Still open: the rest is there, but the sidecar may write more.
  assert.deepEqual(await host.call(view, "streams.read", { streamId }), {
    data: "Ag==",
    done: false,
  });
  await host.call(sidecar, "streams.close", { streamId });
  assert.deepEqual(await host.call(view, "streams.read", { streamId }), { data: "", done: true });
  assert.equal(
    await code(host.call(view, "streams.read", { streamId: "nope" })),
    ErrorCode.InvalidParams,
  );
});

test("FR-49 a stream opened on a file is read from the offset", async () => {
  const host = new FakeHost({
    manifest: manifest(["fs.read"]),
    binaryFiles: { "clip.bin": "AAECAwQF" },
  });
  const { streamId } = (await host.call(view, "streams.open", {
    kind: "video",
    uri: `${root}clip.bin`,
    offset: 2,
  })) as { streamId: string };
  assert.deepEqual(await host.call(view, "streams.read", { streamId }), {
    data: "AgMEBQ==",
    done: true,
  });
  assert.equal(await host.call(view, "streams.close", { streamId }), null);
});

test("FR-40 ui.setFullScreen records the state and tells the view, for views only", async () => {
  const host = withManifest([]);
  const { endpoint, notified } = recorder();
  host.attach("view", endpoint);
  await host.call(view, "ui.setFullScreen", { on: true });
  await host.call(view, "ui.setFullScreen", { on: true });
  await host.call(view, "ui.setFullScreen", { on: false });
  assert.equal(host.fullScreen, false);
  assert.deepEqual(notified, [
    { method: "ui.fullScreenChanged", params: { on: true } },
    { method: "ui.fullScreenChanged", params: { on: false } },
  ]);
  assert.equal(
    await code(host.call(sidecar, "ui.setFullScreen", { on: true })),
    ErrorCode.PermissionDenied,
  );
  assert.equal(
    await code(host.call(view, "ui.setFullScreen", { on: "yes" })),
    ErrorCode.InvalidParams,
  );
});

test("FR-40 ui.resourceMenu answers from the scripted choices", async () => {
  const host = withManifest([], {}, { answers: { resourceMenu: ["rate", null] } });
  const params = {
    uris: [`${root}a.txt`],
    at: { x: 1, y: 2 },
    items: [{ id: "rate", label: "Rate" }],
  };
  assert.deepEqual(await host.call(view, "ui.resourceMenu", params), { chosen: "rate" });
  assert.deepEqual(await host.call(view, "ui.resourceMenu", params), {});
  assert.equal(host.menus.length, 2);
  assert.equal(
    await code(host.call(view, "ui.resourceMenu", { ...params, uris: [] })),
    ErrorCode.InvalidParams,
  );
});

test("FR-40 clipboard keeps text/plain, needs the clipboard permission and refuses other types", async () => {
  const host = withManifest(["clipboard.read", "clipboard.write"]);
  await host.call(view, "clipboard.write", { items: [{ type: "text/plain", data: "hello" }] });
  assert.deepEqual(await host.call(view, "clipboard.read", { types: ["text/plain"] }), {
    items: [{ type: "text/plain", data: "hello" }],
  });
  assert.deepEqual(
    await host.call(view, "clipboard.read", { types: ["text/plain", "image/png"] }),
    {
      items: [{ type: "text/plain", data: "hello" }],
    },
  );
  assert.equal(
    await code(host.call(view, "clipboard.write", { items: [{ type: "image/png", data: "x" }] })),
    ErrorCode.NotAvailable,
  );
  assert.equal(
    await code(host.call(view, "clipboard.read", { types: ["image/png"] })),
    ErrorCode.NotAvailable,
  );
  assert.equal(
    await code(withManifest([]).call(view, "clipboard.read", { types: ["text/plain"] })),
    ErrorCode.PermissionDenied,
  );
});

test("FR-40 clipboard.write needs clipboard.write and clipboard.read needs clipboard.read", async () => {
  const readOnly = withManifest(["clipboard.read"]);
  assert.equal(
    await code(
      readOnly.call(view, "clipboard.write", { items: [{ type: "text/plain", data: "x" }] }),
    ),
    ErrorCode.PermissionDenied,
  );
  assert.deepEqual(await readOnly.call(view, "clipboard.read", { types: ["text/plain"] }), {
    items: [],
  });
  const writeOnly = withManifest(["clipboard.write"]);
  await writeOnly.call(view, "clipboard.write", { items: [{ type: "text/plain", data: "x" }] });
  assert.equal(
    await code(writeOnly.call(view, "clipboard.read", { types: ["text/plain"] })),
    ErrorCode.PermissionDenied,
  );
});

test("FR-40 openers.open with target system needs system.open; openers.handle reaches the view", async () => {
  const host = withManifest(["fs.read", "system.open"]);
  assert.deepEqual(
    await host.call(view, "openers.open", { uri: `${root}a.txt`, target: "system" }),
    { opened: true },
  );
  assert.deepEqual(host.openedBySystem, [`${root}a.txt`]);
  assert.deepEqual(await host.call(view, "openers.open", { uri: `${root}a.txt` }), {
    opened: false,
  });
  assert.equal(
    await code(
      withManifest([]).call(view, "openers.open", { uri: `${root}a.txt`, target: "system" }),
    ),
    ErrorCode.PermissionDenied,
  );
  const { endpoint, requested } = recorder({ "openers.handle": { handled: true } });
  host.attach("view", endpoint);
  assert.deepEqual(await host.openUris([`${root}a.txt`], { openerId: "image", viewId: "viewer" }), {
    handled: true,
  });
  assert.deepEqual(requested, [
    {
      method: "openers.handle",
      params: { uris: [`${root}a.txt`], reason: "open", openerId: "image", viewId: "viewer" },
    },
  ]);
});

test("FR-46 workbench layouts: setLayout switches among the manifest's, current reports it", async () => {
  const host = withManifest([], {
    layouts: [
      { id: "grid", title: "Grid" },
      { id: "carousel", title: "Carousel" },
    ],
  });
  const { endpoint, notified } = recorder();
  host.attach("view", endpoint);
  assert.deepEqual(await host.call(view, "workbench.current", {}), { layoutId: "grid" });
  await host.call(view, "workbench.setLayout", { layoutId: "carousel", params: { selected: "a" } });
  assert.deepEqual(await host.call(view, "workbench.current", {}), { layoutId: "carousel" });
  assert.deepEqual(notified, [
    {
      method: "workbench.layoutChanged",
      params: { layoutId: "carousel", params: { selected: "a" } },
    },
  ]);
  assert.equal(
    await code(host.call(view, "workbench.setLayout", { layoutId: "nope" })),
    ErrorCode.InvalidParams,
  );
  assert.equal(
    await code(withManifest([]).call(view, "workbench.current", {})),
    ErrorCode.NotAvailable,
  );
});

test("FR-4 workbench.setSide opens and closes the sprout's own side area", async () => {
  const host = withManifest([], {
    views: [
      { id: "main", entry: "views/index.html" },
      { id: "folders", entry: "views/folders.html", area: "side" },
    ],
  });
  assert.deepEqual(await host.call(view, "workbench.setSide", { open: false }), { open: false });
  assert.deepEqual(await host.call(view, "workbench.setSide", { open: true }), { open: true });
  assert.deepEqual(host.sideChanges, [false, true]);
  assert.equal(
    await code(host.call(view, "workbench.setSide", { open: "no" })),
    ErrorCode.InvalidParams,
  );
  // A sprout with no view in the side area has nothing to open.
  assert.equal(
    await code(withManifest([]).call(view, "workbench.setSide", { open: true })),
    ErrorCode.NotAvailable,
  );
});

test("FR-4 workbench.side reports the side area's width and every change reaches the views", async () => {
  const host = withManifest([], {
    views: [
      { id: "main", entry: "views/index.html" },
      { id: "folders", entry: "views/folders.html", area: "side" },
    ],
  });
  const { endpoint, notified } = recorder();
  host.attach("view", endpoint);
  assert.deepEqual(await host.call(view, "workbench.side", {}), { open: true, width: 240 });
  host.resizeSide(320);
  await host.call(view, "workbench.setSide", { open: false });
  // A closed area keeps the width it gets back.
  assert.deepEqual(await host.call(view, "workbench.side", {}), { open: false, width: 320 });
  assert.deepEqual(notified, [
    { method: "workbench.sideChanged", params: { open: true, width: 320 } },
    { method: "workbench.sideChanged", params: { open: false, width: 320 } },
  ]);
  assert.equal(
    await code(withManifest([]).call(view, "workbench.side", {})),
    ErrorCode.NotAvailable,
  );
});

test("FR-61 ui.setTabs keeps the strip and refuses what breaks its limits", async () => {
  const host = withManifest([]);
  const { endpoint, notified } = recorder();
  host.attach("view", endpoint);
  await host.call(view, "ui.setTabs", {
    tabs: [
      { id: "a", title: "A" },
      { id: "b", title: "B", dirty: true },
    ],
    activeId: "b",
  });
  assert.equal(host.tabs?.activeId, "b");
  assert.equal(host.tabs?.tabs.length, 2);
  for (const params of [
    {},
    { tabs: Array.from({ length: 33 }, (_, i) => ({ id: `t${i}`, title: "T" })) },
    {
      tabs: [
        { id: "a", title: "A" },
        { id: "a", title: "B" },
      ],
    },
    { tabs: [{ id: "a", title: "x".repeat(65) }] },
    { tabs: [{ id: "a", title: "A" }], activeId: "nope" },
  ]) {
    assert.equal(await code(host.call(view, "ui.setTabs", params)), ErrorCode.InvalidParams);
  }
  // A refused call leaves the strip as it was; what the user does reaches the view.
  assert.equal(host.tabs?.activeId, "b");
  host.notify("view", "ui.tabActivated", { id: "a" });
  assert.deepEqual(notified, [{ method: "ui.tabActivated", params: { id: "a" } }]);
});
