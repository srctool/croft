// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** Sample data so `pnpm shell:dev` and the browser tests have something to show. Never in the app. */

import type { Core, FieldSpecDto } from "../core.ts";
import type { Projects } from "../projects.ts";
import { createFakeProjects } from "./projects.ts";

const field = (name: string, icon: string, color: string): FieldSpecDto => ({
  name,
  icon,
  color,
  purpose: "",
  mode: "project",
  look: {
    skin: "material",
    density: "compact",
    theme: "one-dark",
    keymap: "default",
    accent: "",
    font: "",
  },
});

export async function demoProjects(core: Core): Promise<Projects> {
  if ((await core.fieldsList()).length === 0) {
    const software = await core.fieldsCreate(field("Software", "code", "blue"));
    const streaming = await core.fieldsCreate(field("Streaming", "podcasts", "purple"));
    await core.windowSwitchField(software.id);
    // H13: a second window shows another field.
    await core.windowNewWithField(streaming.id);
  }
  return createFakeProjects([
    { id: "croft", name: "croft", path: "/projects/croft", statuses: [] },
    { id: "graft", name: "graft", path: "/projects/graft", statuses: ["info"] },
    {
      id: "camouflage",
      name: "camouflage",
      path: "/projects/camouflage",
      statuses: ["info", "error"],
    },
  ]);
}
