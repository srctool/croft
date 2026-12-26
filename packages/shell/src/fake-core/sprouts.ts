// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { InstalledSprout, ReviewPart } from "../install.ts";
import type { SproutRow, Sprouts } from "../sprouts.ts";
import { fakeIcons } from "./icons.ts";

/** The two parts every fake sprout has. */
export const FAKE_PARTS: readonly ReviewPart[] = [
  {
    id: "main",
    title: "Main",
    required: true,
    default: true,
    needs: [],
    supported: true,
    permissions: ["Read files in your project"],
    memory_mb: 40,
  },
  {
    id: "sync",
    title: "Sync",
    required: false,
    default: true,
    needs: [],
    supported: true,
    permissions: ["Connect to: example.com"],
    memory_mb: 10,
  },
];

/** The Sprouts page over the fake installer's list; `changed` is the app's sprouts event. */
export function createFakeSprouts(
  installed: Record<string, InstalledSprout[]>,
  changed: () => void,
  fieldName: (id: string) => string = (id) => id.charAt(0).toUpperCase() + id.slice(1),
): Sprouts & { forget(id: string): void } {
  /** Every sprout ever installed, so one turned off everywhere is still listed. */
  const known = new Map<string, InstalledSprout>();
  const all = (): InstalledSprout[] => {
    for (const list of Object.values(installed)) for (const s of list) known.set(s.id, s);
    return [...known.values()].sort((a, b) => a.name.localeCompare(b.name));
  };
  const row = (s: InstalledSprout, field: string): SproutRow => {
    const here = installed[field]?.find((i) => i.id === s.id);
    return {
      id: s.id,
      name: s.name,
      version: s.version,
      dev: s.dev,
      ...fakeIcons(s.name),
      key: s.dev ? null : "RWQsampleKey",
      parts: FAKE_PARTS.filter((p) => here?.parts.includes(p.id)).map((p) => p.title),
      elsewhere: Object.entries(installed)
        .filter(([id, list]) => id !== field && list.some((i) => i.id === s.id))
        .map(([id]) => fieldName(id)),
    };
  };
  return {
    /** Uninstalling drops a sprout from the record; turning it off everywhere does not. */
    forget: (id) => {
      known.delete(id);
    },
    page: async (field) => {
      const on = (s: InstalledSprout) => installed[field]?.some((i) => i.id === s.id) ?? false;
      const sprouts = all();
      return {
        here: sprouts.filter(on).map((s) => row(s, field)),
        others: sprouts.filter((s) => !on(s)).map((s) => row(s, field)),
      };
    },
    parts: async (field, id) => {
      const sprout = all().find((s) => s.id === id);
      const here = installed[field]?.find((s) => s.id === id);
      return {
        id,
        name: sprout?.name ?? id,
        parts: FAKE_PARTS,
        on: here ? [...here.parts] : null,
      };
    },
    setParts: async (field, id, parts) => {
      const sprout = all().find((s) => s.id === id);
      if (!sprout) return;
      const list = installed[field] ?? [];
      const next = { ...sprout, parts: [...parts] };
      installed[field] = list.some((s) => s.id === id)
        ? list.map((s) => (s.id === id ? next : s))
        : [...list, next];
      changed();
    },
  };
}
