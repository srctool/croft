// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import assert from "node:assert/strict";
import { mkdtemp, readFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { type Driver, handle, TOOLS, UiTools } from "./mcp.js";
import { UiError } from "./target.js";

/** A driver that writes down what it was asked. */
function fake(): { driver: Driver; seen: unknown[][]; closed: () => boolean } {
  const seen: unknown[][] = [];
  let closed = false;
  const driver: Driver = {
    open: async (path) => {
      seen.push(["open", path]);
      return "Croft";
    },
    screenshot: async (target) => {
      seen.push(["screenshot", target]);
      return Buffer.from([0x89, 0x50]);
    },
    snapshot: async (sprout) => {
      seen.push(["snapshot", sprout]);
      return "- button 'Sprouts'";
    },
    click: async (target) => {
      seen.push(["click", target]);
    },
    type: async (target, text, submit) => {
      seen.push(["type", target, text, submit]);
    },
    wait: async (target, state, timeout) => {
      if (target.text === "never") throw new UiError("Nothing at the target in time.");
      seen.push(["wait", target, state, timeout]);
    },
    close: async () => {
      closed = true;
    },
  };
  return { driver, seen, closed: () => closed };
}

const tools = (driver: Driver) => new UiTools(async () => driver);
const call = (t: UiTools, name: string, args: Record<string, unknown> = {}) => t.call(name, args);

test("FR-26 the tools list names every ui tool with an object schema", async () => {
  const reply = await handle(tools(fake().driver), { jsonrpc: "2.0", id: 1, method: "tools/list" });
  assert.ok(reply);
  const names = (reply.result as { tools: { name: string }[] }).tools.map((t) => t.name);
  assert.deepEqual(names, [
    "ui_open",
    "ui_snapshot",
    "ui_screenshot",
    "ui_click",
    "ui_type",
    "ui_wait",
    "ui_close",
  ]);
  for (const t of TOOLS) assert.equal(t.inputSchema.type, "object");
});

test("FR-26 a call before ui_open says to open first, and doesn't crash", async () => {
  const result = await call(tools(fake().driver), "ui_click", { selector: "a" });
  assert.equal(result.isError, true);
  assert.match(result.content[0]?.text ?? "", /ui_open/);
});

test("FR-26 click, type and wait pass the target and options through", async () => {
  const { driver, seen } = fake();
  const t = tools(driver);
  await call(t, "ui_open", { path: "/?platform=win" });
  await call(t, "ui_click", { role: "button", name: "Sprouts" });
  await call(t, "ui_type", { selector: "#note", sprout: "acme.notes", value: "hi", submit: true });
  await call(t, "ui_wait", { text: "Saved", state: "hidden", timeoutMs: 900 });
  assert.deepEqual(seen, [
    ["open", "/?platform=win"],
    ["click", { role: "button", name: "Sprouts" }],
    ["type", { selector: "#note", sprout: "acme.notes" }, "hi", true],
    ["wait", { text: "Saved" }, "hidden", 900],
  ]);
});

test("FR-26 a driver error comes back as an error result an agent can read", async () => {
  const t = tools(fake().driver);
  await call(t, "ui_open");
  const result = await call(t, "ui_wait", { text: "never" });
  assert.equal(result.isError, true);
  assert.match(result.content[0]?.text ?? "", /Nothing at the target/);
  const missing = await call(t, "ui_type", { selector: "#a" });
  assert.match(missing.content[0]?.text ?? "", /value/);
  const wrong = await call(t, "ui_click", { selector: 4 });
  assert.match(wrong.content[0]?.text ?? "", /string/);
});

test("FR-26 a screenshot is an image result and is saved when a path is given", async () => {
  const t = tools(fake().driver);
  await call(t, "ui_open");
  const dir = await mkdtemp(join(tmpdir(), "croft-ui-"));
  const path = join(dir, "shot.png");
  const result = await call(t, "ui_screenshot", { path });
  assert.equal(result.content[0]?.type, "image");
  assert.equal(result.content[0]?.mimeType, "image/png");
  assert.deepEqual([...(await readFile(path))], [0x89, 0x50]);
});

test("FR-26 ui_close closes the driver and a later call asks to open again", async () => {
  const { driver, closed } = fake();
  const t = tools(driver);
  await call(t, "ui_open");
  await call(t, "ui_close");
  assert.equal(closed(), true);
  assert.equal((await call(t, "ui_snapshot")).isError, true);
});

test("FR-26 the protocol answers initialize, ping, an unknown method and ignores notifications", async () => {
  const t = tools(fake().driver);
  const init = await handle(t, { jsonrpc: "2.0", id: 1, method: "initialize" });
  assert.ok(init);
  assert.ok((init.result as { capabilities: object }).capabilities);
  const ping = await handle(t, { jsonrpc: "2.0", id: 2, method: "ping" });
  assert.deepEqual(ping, { jsonrpc: "2.0", id: 2, result: {} });
  const unknown = await handle(t, { jsonrpc: "2.0", id: 3, method: "nope" });
  assert.ok(unknown);
  assert.equal((unknown.error as { code: number }).code, -32601);
  assert.equal(await handle(t, { jsonrpc: "2.0", method: "notifications/initialized" }), null);
});
