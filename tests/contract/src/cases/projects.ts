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
];
