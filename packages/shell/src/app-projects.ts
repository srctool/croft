// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** Projects in the app: the generated `tauri-specta` commands. */

import type { Projects } from "./projects.ts";

const commands = () => import("./bindings.ts").then((m) => m.commands);

export const appProjects: Projects = {
  available: true,
  state: async () => {
    const view = await (await commands()).projectsState();
    return {
      // Sprout statuses arrive with the sprouts that set them.
      open: view.open.map((p) => ({ id: p.id, name: p.name, path: p.path, statuses: [] })),
      active: view.active,
      recent: view.recent.map((p) => ({ name: p.name, path: p.path })),
    };
  },
  openFolder: async (path) => {
    const c = await commands();
    await (path === undefined ? c.projectsPickFolder() : c.projectsOpen(path));
  },
  activate: async (id) => {
    await (await commands()).projectsActivate(id);
  },
  close: async (id) => {
    await (await commands()).projectsClose(id);
  },
  move: async (id, toIndex) => {
    await (await commands()).projectsReorder(id, toIndex);
  },
  moveToNewWindow: async (id) => {
    await (await commands()).projectsMoveToNewWindow(id);
  },
  reveal: async (id) => {
    await (await commands()).projectsReveal(id);
  },
  watch: async (label, handler) => {
    const { events } = await import("./bindings.ts");
    await events.projectsChanged.listen(({ payload }) => {
      if (payload.window === label) handler();
    });
  },
  list: async (id, path) => (await commands()).projectsList(id, path),
  files: async (id) => (await commands()).projectsFiles(id),
  treeState: async (id) => (await commands()).projectsTreeState(id),
  saveTreeState: async (id, state) => {
    await (await commands()).projectsSaveTreeState(id, {
      selection: [...state.selection],
      expanded: [...state.expanded],
    });
  },
};
