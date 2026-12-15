// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** Turning the folders loaded so far into `camo-tree` nodes. */

import type { CamoTreeNode } from "@srctool/camouflage-core";
import type { TreeEntry } from "../projects.ts";
import { fileIcon } from "./file-icon.ts";

/** A suffix a sprout puts on a path (Graft's changed marks come with L4). */
export type Decorate = (path: string) => string | undefined;

export function treeNodes(
  loaded: ReadonlyMap<string, readonly TreeEntry[]>,
  folder = "",
  decorate?: Decorate,
): CamoTreeNode[] {
  return (loaded.get(folder) ?? []).map((entry) => {
    const mark = decorate?.(entry.path);
    const node: CamoTreeNode = {
      key: entry.path,
      label: mark ? `${entry.name} ${mark}` : entry.name,
      icon: entry.dir ? ["folder_open", "folder"] : fileIcon(entry.name),
    };
    if (!entry.dir) return { ...node, children: null };
    return loaded.has(entry.path)
      ? { ...node, children: treeNodes(loaded, entry.path, decorate) }
      : { ...node, hasChildren: true };
  });
}
