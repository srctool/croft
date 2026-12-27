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
