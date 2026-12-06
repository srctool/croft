// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * What the title bar needs from projects. `croft-core::projects` arrives with L1-11; until then
 * the app has no projects and only the fake core fills this in.
 */

/** A sprout's status on a project; the most urgent one is the chip's dot. */
export type ProjectStatus = "error" | "warning" | "info";

export interface ProjectInfo {
  readonly id: string;
  readonly name: string;
  readonly path: string;
  readonly statuses: readonly ProjectStatus[];
}

export interface ProjectsState {
  /** In the user's order. */
  readonly open: readonly ProjectInfo[];
  readonly active: string | null;
  readonly recent: readonly { readonly name: string; readonly path: string }[];
}

export interface Projects {
  /** False where folders can't be opened yet, so the controls say so instead of failing. */
  readonly available: boolean;
  state(): Promise<ProjectsState>;
  /** Without a path, asks the user for a folder. */
  openFolder(path?: string): Promise<void>;
  activate(id: string): Promise<void>;
  close(id: string): Promise<void>;
  move(id: string, toIndex: number): Promise<void>;
  moveToNewWindow(id: string): Promise<void>;
  reveal(id: string): Promise<void>;
}

const nothing = async (): Promise<void> => {};

export const noProjects: Projects = {
  available: false,
  state: async () => ({ open: [], active: null, recent: [] }),
  openFolder: nothing,
  activate: nothing,
  close: nothing,
  move: nothing,
  moveToNewWindow: nothing,
  reveal: nothing,
};
