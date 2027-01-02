// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import assert from "node:assert/strict";
import type { Case } from "../suite.js";

export const fields: Case[] = [
  {
    name: "FR-7 a sprout asks which kind of field it is in, and a project field is the default",
    async run({ call }) {
      const field = await call<{ id: string; name: string; mode: string }>("fields.current");
      assert.ok(field.id.length > 0);
      assert.equal(typeof field.name, "string");
      assert.equal(field.mode, "project");
    },
  },
];

export const parts: Case[] = [
  {
    name: "FR-70 a sprout reads which of its parts are on, and a required one is always on",
    async run({ call }) {
      const { parts } = await call<{
        parts: Array<{ id: string; required: boolean; on: boolean }>;
      }>("parts.list");
      assert.ok(parts.length > 0);
      for (const part of parts) {
        assert.equal(typeof part.id, "string");
        assert.equal(typeof part.on, "boolean");
        if (part.required) assert.equal(part.on, true);
      }
    },
  },
];
