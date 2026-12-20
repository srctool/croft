// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test, vi } from "vitest";
import { Bridge, type BridgedMessage, type FrameTarget } from "./bridge.ts";
import { detectPlatform, FRAME_SANDBOX, FrameHost, viewUrl } from "./host.ts";
import { collectTokens, ThemeSync } from "./theme.ts";

/** A frame that records what the bridge posts to it. */
function frame(sproutId: string, viewId = "main"): FrameTarget & { posted: unknown[] } {
  const posted: unknown[] = [];
  return {
    source: { frame: `${sproutId}/${viewId}` },
    sproutId,
    viewId,
    posted,
    post: (message) => posted.push(message),
  };
}

test("FR-25 a forged sprout id in a message is overwritten by the bridge", async () => {
  const seen: BridgedMessage[] = [];
  const bridge = new Bridge((call) => {
    seen.push(call);
    return { ok: true };
  });
  const mine = frame("acme.notes", "list");
  bridge.add(mine);
  await bridge.receive(mine.source, {
    jsonrpc: "2.0",
    id: 1,
    method: "fs.read",
    params: { uri: "croft://local/p/a" },
    sprout: "srctool.graft",
    sproutId: "srctool.graft",
    viewId: "other",
  });
  expect(seen).toHaveLength(1);
  expect(seen[0]?.sproutId).toBe("acme.notes");
  expect(seen[0]?.viewId).toBe("list");
  expect(seen[0]?.message).toEqual({
    jsonrpc: "2.0",
    id: 1,
    method: "fs.read",
    params: { uri: "croft://local/p/a" },
  });
  expect(mine.posted).toEqual([{ jsonrpc: "2.0", id: 1, result: { ok: true } }]);
});

test("NFR-5 only frames the shell created are listened to", async () => {
  const bridge = new Bridge(() => {
    throw new Error("must not be called");
  });
  const mine = frame("acme.notes");
  bridge.add(mine);
  const stranger = { frame: "somewhere else" };
  expect(await bridge.receive(stranger, { id: 1, method: "fs.read" })).toBe(false);
  expect(mine.posted).toEqual([]);
  // After a frame goes away, its window is a stranger too.
  bridge.remove(mine.source);
  expect(await bridge.receive(mine.source, { id: 1, method: "x" })).toBe(false);
});

test("FR-25 answers go back to the asking frame, errors keep their code, notifications need no answer", async () => {
  const calls: string[] = [];
  const bridge = new Bridge((call) => {
    calls.push(String(call.message.method));
    if (call.message.method === "secrets.get")
      throw {
        code: -32000,
        message: "Permission denied",
        data: { code: "croft-broker-check-denied" },
      };
    if (call.message.method === "boom") throw new Error("disk exploded");
    return undefined;
  });
  const a = frame("acme.a");
  const b = frame("acme.b");
  bridge.add(a);
  bridge.add(b);
  await bridge.receive(a.source, { id: "r1", method: "projects.active" });
  await bridge.receive(a.source, { id: 2, method: "secrets.get" });
  await bridge.receive(a.source, { id: 3, method: "boom" });
  await bridge.receive(a.source, { method: "$/progress", params: {} });
  expect(a.posted[0]).toEqual({ jsonrpc: "2.0", id: "r1", result: null });
  expect(a.posted[1]).toEqual({
    jsonrpc: "2.0",
    id: 2,
    error: {
      code: -32000,
      message: "Permission denied",
      data: { code: "croft-broker-check-denied" },
    },
  });
  expect(a.posted[2]).toMatchObject({
    id: 3,
    error: { code: -32603, data: { detail: "disk exploded" } },
  });
  expect(a.posted).toHaveLength(3);
  expect(b.posted).toEqual([]);
  expect(calls).toEqual(["projects.active", "secrets.get", "boom", "$/progress"]);
  // Garbage is dropped without a call.
  await bridge.receive(a.source, "text");
  await bridge.receive(a.source, [1, 2]);
  expect(calls).toHaveLength(4);
});

test("FR-25 a notification can go to one sprout's frames or to all", () => {
  const bridge = new Bridge(() => null);
  const [a1, a2, b] = [frame("acme.a", "x"), frame("acme.a", "y"), frame("acme.b")];
  for (const f of [a1, a2, b]) bridge.add(f);
  bridge.notify("lifecycle.hidden", undefined, "acme.a");
  expect(a1.posted).toHaveLength(1);
  expect(a2.posted).toHaveLength(1);
  expect(b.posted).toEqual([]);
  bridge.notify("events.event", { topic: "field.switched", payload: { fieldId: "f" } });
  expect(b.posted).toEqual([
    {
      jsonrpc: "2.0",
      method: "events.event",
      params: { topic: "field.switched", payload: { fieldId: "f" } },
    },
  ]);
});

test("FR-25 a view loads from sprout:// and on Windows from http://sprout.localhost/<id>/", () => {
  expect(viewUrl("srctool.tend", "views/editor/index.html", "other")).toBe(
    "sprout://srctool.tend/views/editor/index.html",
  );
  expect(viewUrl("srctool.tend", "views/editor/index.html", "windows")).toBe(
    "http://sprout.localhost/srctool.tend/views/editor/index.html",
  );
  expect(viewUrl("a.b", "./views//my file.html", "other")).toBe(
    "sprout://a.b/views/my%20file.html",
  );
  expect(detectPlatform("Mozilla/5.0 (Windows NT 10.0; Win64; x64) WebView2")).toBe("windows");
  expect(detectPlatform("Mozilla/5.0 (Macintosh; Intel Mac OS X) AppleWebKit")).toBe("other");
});

test("NFR-5 the frame sandbox allows scripts and never the shell's origin", () => {
  expect(FRAME_SANDBOX.split(" ")).toEqual(["allow-scripts"]);
  expect(FRAME_SANDBOX).not.toContain("allow-same-origin");
});

/** The frame a host makes for a view, as its attributes. */
function made(pictureInPicture: boolean): Map<string, string> {
  const attributes = new Map<string, string>();
  const frame = {
    setAttribute: (name: string, value: string) => attributes.set(name, value),
    title: "",
    src: "",
    contentWindow: null,
  };
  const doc = { createElement: () => frame, documentElement: {} } as unknown as Document;
  const win = {
    navigator: { userAgent: "AppleWebKit" },
    addEventListener: () => {},
    getComputedStyle: () => style({}),
  } as unknown as Window;
  vi.stubGlobal(
    "MutationObserver",
    class {
      observe() {}
    },
  );
  const host = new FrameHost({ handler: async () => ({}), document: doc, window: win });
  host.create(
    { sproutId: "acme.bloom", viewId: "main", entry: "views/index.html", pictureInPicture },
    { append: () => {} } as unknown as HTMLElement,
  );
  vi.unstubAllGlobals();
  return attributes;
}

test("#203 a frame gets picture-in-picture only when the sprout declared it, and nothing else", () => {
  expect(made(true).get("allow")).toBe("picture-in-picture");
  expect(made(false).has("allow")).toBe(false);
});

test("#203 the sandbox is the same with and without picture-in-picture", () => {
  expect(made(true).get("sandbox")).toBe("allow-scripts");
  expect(made(false).get("sandbox")).toBe("allow-scripts");
});

function style(properties: Record<string, string>) {
  const names = Object.keys(properties);
  return {
    length: names.length,
    item: (index: number) => names[index] ?? "",
    getPropertyValue: (name: string) => properties[name] ?? "",
  };
}

test("FR-25 only --camo-* properties are collected as theme tokens", () => {
  expect(
    collectTokens(
      style({
        "--camo-color-primary": " #61afef ",
        "--other": "x",
        color: "red",
        "--camo-density": "compact",
      }),
    ),
  ).toEqual({
    "--camo-color-primary": "#61afef",
    "--camo-density": "compact",
  });
});

test("FR-25 theme tokens reach a frame and update on change", () => {
  let properties: Record<string, string> = {
    "--camo-color-primary": "#61afef",
    "--camo-density": "compact",
  };
  const bridge = new Bridge(() => null);
  const view = frame("acme.notes");
  bridge.add(view);
  const sync = new ThemeSync(bridge, () => collectTokens(style(properties)));

  // A frame that is starting gets the tokens in `initialize`.
  expect(sync.current()).toEqual({
    "--camo-color-primary": "#61afef",
    "--camo-density": "compact",
  });
  // Nothing changed: nothing is sent.
  expect(sync.update()).toBe(false);
  expect(view.posted).toEqual([]);

  // The look changes: every frame hears it, as the plugin API's `theme.changed` host event.
  properties = { ...properties, "--camo-color-primary": "#e06c75" };
  expect(sync.update()).toBe(true);
  expect(view.posted).toEqual([
    {
      jsonrpc: "2.0",
      method: "events.event",
      params: {
        topic: "theme.changed",
        payload: { tokens: { "--camo-color-primary": "#e06c75", "--camo-density": "compact" } },
      },
    },
  ]);
  expect(sync.current()["--camo-color-primary"]).toBe("#e06c75");
  expect(sync.update()).toBe(false);
});

test("FR-27 the shell's questions are answered only by the frame that was asked", async () => {
  const bridge = new Bridge(() => null);
  const asked = frame("acme.a");
  const other = frame("acme.b");
  bridge.add(asked);
  bridge.add(other);
  const answer = bridge.request(asked, "lifecycle.saveState", undefined, 1000);
  const { id } = asked.posted[0] as { id: string };
  await bridge.receive(other.source, { jsonrpc: "2.0", id, result: { state: "forged" } });
  await bridge.receive(asked.source, { jsonrpc: "2.0", id, result: { state: "mine" } });
  await expect(answer).resolves.toEqual({ state: "mine" });
});

test("FR-27 a failing, slow or closed view rejects the question", async () => {
  const bridge = new Bridge(() => null);
  const view = frame("acme.a");
  bridge.add(view);
  const failing = bridge.request(view, "lifecycle.saveState", undefined, 1000);
  const { id } = view.posted[0] as { id: string };
  await bridge.receive(view.source, {
    jsonrpc: "2.0",
    id,
    error: { code: -32601, message: "Method not found" },
  });
  await expect(failing).rejects.toMatchObject({ code: -32601 });
  await expect(bridge.request(view, "lifecycle.saveState", undefined, 5)).rejects.toMatchObject({
    code: -32001,
  });
  const closed = bridge.request(view, "lifecycle.saveState", undefined, 1000);
  bridge.remove(view.source);
  await expect(closed).rejects.toMatchObject({ code: -32001 });
});
