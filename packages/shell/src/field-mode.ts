// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** How a field treats projects (plans/field-modes.md): the shell's side of `FieldSpec.mode`. */

export type FieldMode = "project" | "general";

/** Whether Croft manages projects in a field: the title bar's tabs and menu, and "Open Folder". */
export function showsProjects(mode: string | null | undefined): boolean {
  return mode !== "general";
}

/** The two choices in New Field and a field's settings, each with a one-line explanation. */
export const MODE_CHOICES: readonly { id: FieldMode; label: string; about: string }[] = [
  {
    id: "project",
    label: "Project field",
    about:
      "Croft manages your projects: tabs for the open folders, and sprouts work on the active one.",
  },
  {
    id: "general",
    label: "General field",
    about: "No projects. Each sprout opens the folders it needs, and only that sprout sees them.",
  },
];
