// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import assert from "node:assert/strict";
import type { Case } from "../suite.js";

const WITH = ["secrets"];

export const secrets: Case[] = [
  {
    name: "FR-40 a secret that was never set is null",
    permissions: WITH,
    async run({ call }) {
      const got = await call<{ value: string | null }>("secrets.get", { name: "contract-token" });
      assert.equal(got.value, null);
    },
  },
  {
    name: "FR-40 a secret is read back, and gone once deleted",
    permissions: WITH,
    async run({ call }) {
      await call("secrets.set", { name: "contract-token", value: "s3cret" });
      assert.deepEqual(await call("secrets.get", { name: "contract-token" }), { value: "s3cret" });
      assert.deepEqual(await call("secrets.get", { name: "other-token" }), { value: null });
      await call("secrets.delete", { name: "contract-token" });
      assert.deepEqual(await call("secrets.get", { name: "contract-token" }), { value: null });
    },
  },
];
