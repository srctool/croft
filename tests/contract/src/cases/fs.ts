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
  {
    name: "FR-80 an address with a query names no file: fs refuses it, only an opener is handed one",
    permissions: BOTH,
    async run({ fails }) {
      for (const query of ["?review=b.md", "?x=1&review=src/../b.md"]) {
        const uri = `croft://local/p1/notes/a.md${query}`;
        await fails("fs.read", { uri }, -32000);
        await fails("fs.write", { uri, content: "x" }, -32000);
        await fails("fs.list", { uri }, -32000);
      }
    },
  },
  {
    name: "FR-80 an address that climbs out of the project is denied, like any address outside it",
    permissions: BOTH,
    async run({ fails }) {
      // Each of these would name a place outside `p1` once the OS resolved it. The notes give
      // no separate code for a malformed address, and an address that leaves the project is one
      // outside it, so it is the same -32000 (Ruling in plans/progress.md).
      for (const uri of [
        "croft://local/p1/../p2/notes/a.md",
        "croft://local/p1/notes/../../p2/a.md",
        "croft://local/p1/notes/a.md/..",
        "croft://local/p1/notes\\..\\..\\a.md",
        "croft://local/../p1/notes/a.md",
      ]) {
        await fails("fs.read", { uri }, -32000);
        await fails("fs.write", { uri, content: "x" }, -32000);
        await fails("fs.list", { uri }, -32000);
      }
    },
  },
  {
    name: "FR-29 fs.copyTo only goes to another project the field has open, and never by a climbing path",
    permissions: ["fs.read"],
    async run({ fails, uri }) {
      await fails("fs.copyTo", { uri: uri("notes/a.md") }, -32602);
      await fails("fs.copyTo", { uri: uri("notes/a.md"), to: "croft://local/p9/a.md" }, -32000);
      await fails(
        "fs.copyTo",
        { uri: uri("notes/a.md"), to: "croft://local/p1/../p2/a.md" },
        -32000,
      );
    },
  },
  {
    name: "FR-49 fs.imageUrl needs fs.read and a size, and names a file inside the project",
    permissions: ["fs.read"],
    async run({ fails, uri, call }) {
      await fails("fs.imageUrl", { uri: uri("notes/a.md"), size: "huge" }, -32602);
      await fails("fs.imageUrl", { uri: uri("notes/a.md") }, -32602);
      await fails("fs.imageUrl", { uri: uri("notes/missing.png"), size: "grid" }, -32002);
      await fails("fs.imageUrl", { uri: "croft://local/p2/a.png", size: "grid" }, -32000);
      await fails("fs.imageUrl", { uri: "croft://local/p1/../p2/a.png", size: "grid" }, -32000);
      // A real file gets a state (ready, pending or failed: the hosts differ in how fast).
      const answer = await call<{ state: string }>("fs.imageUrl", {
        uri: uri("notes/a.md"),
        size: "grid",
      });
      assert.ok(["ready", "pending", "failed"].includes(answer.state), answer.state);
    },
  },
  {
    name: "FR-41 fs.imageUrl without fs.read is denied",
    async run({ fails, uri }) {
      await fails("fs.imageUrl", { uri: uri("notes/a.md"), size: "grid" }, -32000);
    },
  },
];
