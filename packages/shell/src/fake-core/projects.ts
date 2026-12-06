// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { ProjectInfo, Projects } from "../projects.ts";

const nameOf = (path: string): string => path.split(/[/\\]/).filter(Boolean).at(-1) ?? path;

/** In-memory projects for `pnpm shell:dev` and tests; no folder is ever read. */
export function createFakeProjects(initial: readonly ProjectInfo[] = []): Projects {
  let open = [...initial];
  let active: string | null = open[0]?.id ?? null;
  let recent: { name: string; path: string }[] = [];
  let count = 0;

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
  };
}
