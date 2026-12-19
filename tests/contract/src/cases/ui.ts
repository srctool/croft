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
];
