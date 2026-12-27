// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The shell's side of `croft-core::projects`: typed commands in the app, an in-memory fake in a
 * browser. Tree paths are relative to the project root, with `/`.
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

export interface TreeEntry {
  readonly name: string;
  readonly path: string;
  readonly dir: boolean;
}

/** The file tree's part of a project's saved state. */
export interface TreeState {
  readonly selection: readonly string[];
  readonly expanded: readonly string[];
}

export interface Projects {
  /** False until the window has a field: projects belong to one. */
  readonly available: boolean;
  list(id: string, path: string): Promise<TreeEntry[]>;
  /** Every file of the project, for the palette's search. */
  files(id: string): Promise<string[]>;
  treeState(id: string): Promise<TreeState>;
  saveTreeState(id: string, state: TreeState): Promise<void>;
  state(): Promise<ProjectsState>;
  /** Without a path, asks the user for a folder. */
  openFolder(path?: string): Promise<void>;
  activate(id: string): Promise<void>;
  close(id: string): Promise<void>;
  move(id: string, toIndex: number): Promise<void>;
  moveToNewWindow(id: string): Promise<void>;
  reveal(id: string): Promise<void>;
  /** Calls `handler` when a sprout opened a project in the window `label` (`projects.open`). */
  watch?(label: string, handler: () => void): Promise<void>;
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
  list: async () => [],
  files: async () => [],
  treeState: async () => ({ selection: [], expanded: [] }),
  saveTreeState: nothing,
};
