// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The shell's only door to the core (ADR-58): typed commands and events. In the app they are the
 * generated `tauri-specta` bindings; in a browser (`pnpm shell:dev`, tests) the fake core answers.
 */

<<<<<<< HEAD
import type {
  FieldDto,
  FieldPatchDto_Deserialize as FieldPatchDto,
  FieldSpecDto,
} from "./bindings.ts";
import { fakeCore } from "./fake-core/index.ts";

export type { CommandError, FieldDto, FieldPatchDto, FieldSpecDto, LookDto } from "./bindings.ts";

=======
import { fakeCore } from "./fake-core/index.ts";

>>>>>>> origin/main
export interface AppInfo {
  readonly name: string;
  readonly version: string;
}

export interface Core {
  appInfo(): Promise<AppInfo>;
  shellReady(): Promise<void>;
<<<<<<< HEAD
  /** Every field, each marked with the windows it is open in. */
  fieldsList(): Promise<FieldDto[]>;
  fieldsCreate(spec: FieldSpecDto): Promise<FieldDto>;
  fieldsEdit(id: string, patch: FieldPatchDto): Promise<FieldDto>;
  fieldsDuplicate(id: string, newName: string): Promise<FieldDto>;
  fieldsDelete(id: string): Promise<void>;
  /** The field this window shows; `null` before onboarding has made one. */
  windowField(): Promise<FieldDto | null>;
  windowSwitchField(fieldId: string): Promise<void>;
  /** "New Window with Field": opens a window showing the field and returns its label. */
  windowNewWithField(fieldId: string): Promise<string>;
}

const commands = () => import("./bindings.ts").then((m) => m.commands);

function appCore(): Core {
  return {
    appInfo: async () => (await commands()).appInfo(),
    shellReady: async () => {
      await (await commands()).shellReady();
    },
    fieldsList: async () => (await commands()).fieldsList(),
    fieldsCreate: async (spec) => (await commands()).fieldsCreate(spec),
    fieldsEdit: async (id, patch) => (await commands()).fieldsEdit(id, patch),
    fieldsDuplicate: async (id, newName) => (await commands()).fieldsDuplicate(id, newName),
    fieldsDelete: async (id) => {
      await (await commands()).fieldsDelete(id);
    },
    windowField: async () => (await commands()).windowField(),
    windowSwitchField: async (fieldId) => {
      await (await commands()).windowSwitchField(fieldId);
    },
    windowNewWithField: async (fieldId) => (await commands()).windowNewWithField(fieldId),
  };
}

export function getCore(): Core {
  return "__TAURI_INTERNALS__" in window ? appCore() : fakeCore;
=======
}

export function getCore(): Core {
  if (!("__TAURI_INTERNALS__" in window)) return fakeCore;
  return {
    appInfo: async () => (await import("./bindings.ts")).commands.appInfo(),
    shellReady: async () => {
      await (await import("./bindings.ts")).commands.shellReady();
    },
  };
>>>>>>> origin/main
}
