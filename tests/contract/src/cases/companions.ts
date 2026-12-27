// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { Case } from "../suite.js";

export const companions: Case[] = [
  {
    name: "FR-48 a sprout can only show or hide a companion it declared",
    async run({ fails }) {
      await fails("companions.show", { viewId: "nope" }, -32002);
      await fails("companions.hide", { viewId: "nope" }, -32002);
      await fails("companions.show", {}, -32602);
      await fails("companions.dock", { viewId: "nope" }, -32002);
      await fails("companions.openWorkbench", { viewId: "nope" }, -32002);
      await fails("companions.dock", {}, -32602);
    },
  },
];
