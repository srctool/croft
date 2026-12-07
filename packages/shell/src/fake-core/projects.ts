// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { ProjectInfo, Projects, TreeState } from "../projects.ts";

/** The same made-up files in every fake project: folder path to its entries, folders first. */
const FILES: Record<string, readonly [name: string, dir: boolean][]> = {
  "": [
    ["docs", true],
    ["src", true],
    ["README.md", false],
  ],
  docs: [["design.md", false]],
  src: [
    ["lib.rs", false],
    ["main.rs", false],
  ],
};

const nameOf = (path: string): string => path.split(/[/\\]/).filter(Boolean).at(-1) ?? path;

/** In-memory projects for `pnpm shell:dev` and tests; no folder is ever read. */
export function createFakeProjects(initial: readonly ProjectInfo[] = []): Projects {
  let open = [...initial];
  let active: string | null = open[0]?.id ?? null;
  let recent: { name: string; path: string }[] = [];
  let count = 0;
  const trees = new Map<string, TreeState>();

  const remember = (project: ProjectInfo): void => {
    recent = [
      { name: project.name, path: project.path },
      ...recent.filter((r) => r.path !== project.path),
    ].slice(0, 10);
  };
  const close = (id: string): void => {
    const index = open.findIndex((p) => p.id === id);
    const project = open[index];
    if (!project) return;
    remember(project);
    open = open.filter((p) => p.id !== id);
    if (active === id) active = (open[index] ?? open[index - 1])?.id ?? null;
  };

  return {
    available: true,
    state: async () => ({ open: [...open], active, recent: [...recent] }),
    openFolder: async (path) => {
      count += 1;
      const folder = path ?? `/projects/folder-${count}`;
      const existing = open.find((p) => p.path === folder);
      if (existing) {
        active = existing.id;
        return;
      }
      const project = {
        id: `p${count}-${nameOf(folder)}`,
        name: nameOf(folder),
        path: folder,
        statuses: [],
      };
      open = [...open, project];
      active = project.id;
      recent = recent.filter((r) => r.path !== folder);
    },
    activate: async (id) => {
      if (open.some((p) => p.id === id)) active = id;
    },
    close: async (id) => close(id),
    move: async (id, toIndex) => {
      const project = open.find((p) => p.id === id);
      if (!project) return;
      const rest = open.filter((p) => p.id !== id);
      rest.splice(Math.max(0, Math.min(toIndex, rest.length)), 0, project);
      open = rest;
    },
    moveToNewWindow: async (id) => close(id),
    reveal: async () => {},
    list: async (_id, path) =>
      (FILES[path] ?? []).map(([name, dir]) => ({
        name,
        dir,
        path: path ? `${path}/${name}` : name,
      })),
    files: async () =>
      Object.entries(FILES).flatMap(([folder, entries]) =>
        entries.filter(([, dir]) => !dir).map(([name]) => (folder ? `${folder}/${name}` : name)),
      ),
    treeState: async (id) => trees.get(id) ?? { selection: [], expanded: [] },
    saveTreeState: async (id, state) => {
      trees.set(id, state);
    },
  };
}
