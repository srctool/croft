// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import assert from "node:assert/strict";
import type { Case } from "../suite.js";

const BOTH = ["clipboard.read", "clipboard.write"];
const TEXT = { type: "text/plain", data: "hello" };

export const clipboard: Case[] = [
  {
    name: "FR-40 text written to the clipboard is read back, and an empty one reads as none",
    permissions: BOTH,
    async run({ call }) {
      assert.deepEqual(await call("clipboard.read", { types: ["text/plain"] }), { items: [] });
      await call("clipboard.write", { items: [TEXT] });
      assert.deepEqual(await call("clipboard.read", { types: ["image/png", "text/plain"] }), {
        items: [TEXT],
      });
    },
  },
  {
    name: "FR-40 only text/plain is served; another type answers -32004",
    permissions: BOTH,
    async run({ fails }) {
      await fails("clipboard.write", { items: [{ type: "image/png", data: "x" }] }, -32004);
      await fails("clipboard.read", { types: ["image/png"] }, -32004);
    },
  },
  {
    name: "FR-40 clipboard write and read each need their own declaration",
    permissions: ["clipboard.write"],
    async run({ call, fails }) {
      await call("clipboard.write", { items: [TEXT] });
      await fails("clipboard.read", { types: ["text/plain"] }, -32000);
    },
  },
];

export const ui: Case[] = [
  {
    name: "FR-40 a toast needs no permission and answers null",
    async run({ call }) {
      assert.equal(await call("ui.notify", { level: "info", message: "hi" }), null);
      assert.equal(await call("ui.badge", { count: 2 }), null);
      assert.equal(await call("ui.statusItem", { id: "s", text: "x" }), null);
    },
  },
  {
    name: "FR-68 ui.openWindow refuses a window the sprout did not declare, and bad params",
    async run({ fails }) {
      await fails("ui.openWindow", {}, -32602);
      await fails("ui.openWindow", { id: "undeclared" }, -32602);
      await fails("ui.openWindow", { id: "undeclared", params: "no" }, -32602);
    },
  },
  {
    name: "FR-61 ui.setTabs takes up to 32 unique tabs and refuses what breaks the limits",
    async run({ call, fails }) {
      const tabs = (n: number) =>
        Array.from({ length: n }, (_, i) => ({ id: `t${i}`, title: `T${i}` }));
      assert.equal(await call("ui.setTabs", { tabs: tabs(2), activeId: "t1" }), null);
      assert.equal(await call("ui.setTabs", { tabs: [] }), null);
      assert.equal(await call("ui.setTabs", { tabs: tabs(32) }), null);
      await fails("ui.setTabs", {}, -32602);
      await fails("ui.setTabs", { tabs: tabs(33) }, -32602);
      await fails(
        "ui.setTabs",
        {
          tabs: [
            { id: "a", title: "A" },
            { id: "a", title: "B" },
          ],
        },
        -32602,
      );
      await fails("ui.setTabs", { tabs: [{ id: "a", title: "x".repeat(65) }] }, -32602);
      await fails("ui.setTabs", { tabs: tabs(2), activeId: "nope" }, -32602);
    },
  },
];
