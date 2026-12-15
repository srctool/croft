// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { Calls } from "../calls.ts";

/** Project files in memory, answering what the core's stand-in answers. */
export function createFakeCalls(
  seed: Record<string, string> = { "notes/welcome.md": "# Welcome\n" },
): Calls & { files: Map<string, string> } {
  /** `project/path` to text; each project starts with the seed. */
  const files = new Map<string, string>();
  const seeded = new Set<string>();
  const missing = { code: -32002, message: "No such file." };
  const calls = async (
    context: Parameters<Calls>[0],
    method: string,
    params: unknown,
  ): Promise<unknown> => {
    const { project } = context;
    const asked = (params ?? {}) as { uri?: string; content?: string };
    if (method === "projects.active") {
      return { project: project ? { id: project, name: project } : null };
    }
    if (!project) throw missing;
    if (!seeded.has(project)) {
      seeded.add(project);
      for (const [path, text] of Object.entries(seed)) files.set(`${project}/${path}`, text);
    }
    const root = `croft://local/${project}/`;
    if (method === "projects.roots") return { roots: [root] };
    const path = `${project}/${(asked.uri ?? "").slice(root.length)}`;
    if (method === "fs.list") {
      const entries = [...files.keys()]
        .filter((file) => file.startsWith(`${path}/`))
        .map((file) => file.slice(path.length + 1))
        .sort()
        .map((name) => ({ name, uri: `${asked.uri}/${name}`, kind: "file" }));
      if (!entries.length) throw missing;
      return { entries };
    }
    if (method === "fs.read") {
      const content = files.get(path);
      if (content === undefined) throw missing;
      return { content, encoding: "utf8" };
    }
    if (method === "fs.write") {
      files.set(path, asked.content ?? "");
      return null;
    }
    throw { code: -32601, message: "Not available yet." };
  };
  return Object.assign(calls, { files });
}
