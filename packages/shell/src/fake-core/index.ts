// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

<<<<<<< HEAD
import type { CommandError, Core, FieldDto, FieldPatchDto, FieldSpecDto } from "../core.ts";

// The sets and rules mirror `croft_core::fields`; the app's own tests cover the real ones.
const ICONS = [
  "folder",
  "code",
  "terminal",
  "edit_note",
  "brush",
  "palette",
  "movie",
  "photo_camera",
  "podcasts",
  "music_note",
  "sports_esports",
  "science",
  "school",
  "work",
  "home",
  "rocket_launch",
];
const COLORS = ["blue", "green", "red", "orange", "purple", "teal", "pink", "gray"];

function fail(code: string, message: string): never {
  const error: CommandError = { code, message };
  throw error;
}

function slug(name: string): string {
  const s = name
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, 40);
  return s || "field";
}

function check(spec: FieldSpecDto): void {
  const bad =
    spec.name.trim() === "" || spec.name.trim().length > 60
      ? "name"
      : !ICONS.includes(spec.icon)
        ? "icon"
        : !COLORS.includes(spec.color)
          ? "color"
          : null;
  if (bad) fail("croft-fields-validate-invalid", `\`${bad}\` isn't a valid value for this field`);
}

/** A fresh in-memory core: the same typed commands as the app, with state kept in this object. */
export function createFakeCore(window = "main"): Core {
  const fields = new Map<string, FieldSpecDto>();
  const windows = new Map<string, string>([]);
  let windowCount = 0;

  const dto = (id: string): FieldDto => {
    const spec = fields.get(id);
    if (!spec) fail("croft-fields-get-notFound", `there is no field \`${id}\``);
    const open_in = [...windows]
      .filter(([, f]) => f === id)
      .map(([w]) => w)
      .sort();
    return { id, spec: structuredClone(spec), open_in };
  };
  const freeId = (name: string): string => {
    const base = slug(name);
    let id = base;
    for (let n = 2; fields.has(id); n++) id = `${base}-${n}`;
    return id;
  };

  return {
    appInfo: async () => ({ name: "Croft", version: "dev" }),
    shellReady: async () => {},
    fieldsList: async () =>
      [...fields.keys()]
        .map(dto)
        .sort((a, b) => a.spec.name.toLowerCase().localeCompare(b.spec.name.toLowerCase())),
    fieldsCreate: async (spec) => {
      check(spec);
      const id = freeId(spec.name);
      fields.set(id, { ...structuredClone(spec), name: spec.name.trim() });
      return dto(id);
    },
    fieldsEdit: async (id, patch: FieldPatchDto) => {
      const current = dto(id).spec;
      const next: FieldSpecDto = {
        name: patch.name ?? current.name,
        icon: patch.icon ?? current.icon,
        color: patch.color ?? current.color,
        purpose: patch.purpose ?? current.purpose,
        look: patch.look ?? current.look,
      };
      check(next);
      fields.set(id, { ...next, name: next.name.trim() });
      return dto(id);
    },
    fieldsDuplicate: async (id, newName) => {
      const spec = { ...dto(id).spec, name: newName };
      check(spec);
      const copy = freeId(newName);
      fields.set(copy, { ...spec, name: newName.trim() });
      return dto(copy);
    },
    fieldsDelete: async (id) => {
      dto(id);
      if ([...windows.values()].includes(id)) {
        fail(
          "croft-fields-delete-inUse",
          `the field \`${id}\` is open in a window; close it there first`,
        );
      }
      fields.delete(id);
    },
    windowField: async () => {
      const id = windows.get(window);
      return id === undefined ? null : dto(id);
    },
    windowSwitchField: async (fieldId) => {
      dto(fieldId);
      windows.set(window, fieldId);
    },
    windowNewWithField: async (fieldId) => {
      dto(fieldId);
      windowCount += 1;
      const label = `window-${windowCount}`;
      windows.set(label, fieldId);
      return label;
    },
  };
}

/** The shell's default fake core, for `pnpm shell:dev`. */
export const fakeCore: Core = createFakeCore();
=======
import type { Core } from "../core.ts";

/** In-memory answers to the core's typed commands, for `pnpm shell:dev`, Vitest and Playwright. */
export const fakeCore: Core = {
  appInfo: async () => ({ name: "Croft", version: "dev" }),
  shellReady: async () => {},
};
>>>>>>> origin/main
