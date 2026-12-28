// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import assert from "node:assert/strict";
import type { Case } from "../suite.js";

export const projects: Case[] = [
  {
    name: "FR-40 the active project and its roots are named by address",
    async run({ call, project, uri }) {
      const active = await call<{ project: { id: string; name: string } }>("projects.active");
      assert.equal(active.project.id, project.id);
      assert.equal(active.project.name, project.name);
      const { roots } = await call<{ roots: string[] }>("projects.roots", {
        projectId: project.id,
      });
      assert.deepEqual(roots, [uri("")]);
    },
  },
  {
    name: "FR-40 a project that isn't open has no roots",
    async run({ fails }) {
      await fails("projects.roots", { projectId: "other" }, -32002);
    },
  },
  {
    name: "FR-40 the open projects are listed with no OS path",
    async run({ call, project }) {
      const { projects } = await call<{ projects: Array<{ id: string; name: string }> }>(
        "projects.list",
      );
      assert.deepEqual(
        projects.map(({ id, name }) => ({ id, name })),
        [{ id: project.id, name: project.name }],
      );
    },
  },
  {
    name: "FR-40 a selection stays inside its project and is read back",
    async run({ call, fails, project, uri }) {
      const empty = await call<{ selection: { uris: string[] } }>("projects.selection");
      assert.deepEqual(empty.selection.uris, []);
      const selection = { projectId: project.id, uris: [uri("notes/a.md")] };
      await call("projects.setSelection", { selection });
      assert.deepEqual(await call("projects.selection"), { selection });
      await fails(
        "projects.setSelection",
        { selection: { uris: ["croft://local/other/a.md"] } },
        -32602,
      );
    },
  },
  {
    name: "FR-40 projects.open takes a file:// address of a folder and nothing else",
    async run({ fails }) {
      // What a host answers for a real folder depends on the user's answer, so the contract
      // pins only what every host refuses the same way.
      await fails("projects.open", { uri: "relative/dir" }, -32602);
      await fails("projects.open", { uri: "croft://local/p1/sub" }, -32602);
      await fails("projects.open", {}, -32602);
    },
  },
  {
    name: "FR-40 projects.close is only for the hidden projects of a general field",
    async run({ fails }) {
      // The suite's field is a project field: there is nothing to close.
      await fails("projects.close", { projectId: "p1" }, -32004);
    },
  },
  {
    name: "FR-26 projects.worktrees answers a list, and only for a project that is open",
    permissions: ["fs.read"],
    async run({ call, fails, project }) {
      // Which worktrees a repository has depends on the folder, so the contract pins the shape.
      const reply = (await call("projects.worktrees", {})) as { worktrees: unknown[] };
      if (!Array.isArray(reply.worktrees)) throw new Error("worktrees is a list");
      await call("projects.worktrees", { projectId: project.id });
      await fails("projects.worktrees", { projectId: "no-such-project" }, -32002);
    },
  },
  {
    name: "FR-26 projects.worktrees without fs.read is denied",
    async run({ fails }) {
      await fails("projects.worktrees", {}, -32000);
    },
  },
  {
    name: "FR-40 a kind is added to an open project only",
    async run({ call, fails, project }) {
      await call("projects.addKind", { projectId: project.id, kind: "rust" });
      const { project: active } = await call<{ project: { kinds?: string[] } }>("projects.active");
      assert.ok(active.kinds?.includes("rust"));
      await fails("projects.addKind", { projectId: "other", kind: "rust" }, -32002);
    },
  },
];
