// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import assert from "node:assert/strict";
import type { Case } from "../suite.js";

const BOTH = ["fs.read", "fs.write"];

interface Listing {
  entries: Array<{ name: string; uri: string; kind: string }>;
}

export const fs: Case[] = [
  {
    name: "FR-80 fs.list names entries by address, never by OS path",
    permissions: ["fs.read"],
    async run({ call, uri }) {
      const { entries } = await call<Listing>("fs.list", { uri: uri("notes") });
      assert.deepEqual(
        entries.map(({ name, uri, kind }) => ({ name, uri, kind })),
        [{ name: "a.md", uri: uri("notes/a.md"), kind: "file" }],
      );
    },
  },
  {
    name: "FR-40 a written file is read back",
    permissions: BOTH,
    async run({ call, uri }) {
      const target = uri("notes/new/b.md");
      await call("fs.write", { uri: target, content: "# é", createParents: true });
      const read = await call<{ content: string; encoding: string; size: number }>("fs.read", {
        uri: target,
      });
      assert.deepEqual([read.content, read.encoding, read.size], ["# é", "utf8", 4]);
    },
  },
  {
    name: "FR-40 what isn't there is not found",
    permissions: BOTH,
    async run({ fails, uri }) {
      await fails("fs.read", { uri: uri("missing.md") }, -32002);
      await fails("fs.write", { uri: uri("no/such.md"), content: "x" }, -32002);
    },
  },
  {
    name: "FR-41 an undeclared permission is denied",
    async run({ fails, uri }) {
      await fails("fs.list", { uri: uri("notes") }, -32000);
      await fails("fs.read", { uri: uri("notes/a.md") }, -32000);
      await fails("fs.write", { uri: uri("notes/a.md"), content: "x" }, -32000);
    },
  },
  {
    name: "FR-80 an address on another device or in another project is denied",
    permissions: BOTH,
    async run({ fails }) {
      await fails("fs.read", { uri: "croft://vps-1/p1/notes/a.md" }, -32000);
      await fails("fs.read", { uri: "croft://local/p2/notes/a.md" }, -32000);
    },
  },
];
