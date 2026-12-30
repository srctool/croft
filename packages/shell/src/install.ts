// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The shell's side of installing: typed commands in the app, sample sprouts in a browser. */

import type { FieldSpecDto } from "./core.ts";

export type DroppedKind = "sprout" | "field" | "dev" | "folder" | "other";

export interface ReviewPart {
  readonly id: string;
  readonly title: string;
  readonly required: boolean;
  readonly default: boolean;
  readonly needs: readonly string[];
  readonly supported: boolean;
  readonly permissions: readonly string[];
  readonly memory_mb: number | null;
}

export interface Review {
  readonly path: string;
  readonly id: string;
  readonly name: string;
  readonly version: string;
  readonly change: "new" | "same" | "update" | "downgrade";
  readonly from: string | null;
  readonly trust: "pinned" | "new" | "changed" | "unsigned" | "dev";
  readonly key: string | null;
  readonly size: number;
  readonly parts: readonly ReviewPart[];
  readonly warnings: readonly string[];
  /** SVG source, or `null` to draw the initial. */
  readonly icon: string | null;
  readonly digest: string;
  /** An update that adds access to every file on the computer: it needs its own yes. */
  readonly adds_computer: boolean;
}

export interface Choice {
  readonly parts: string[];
  readonly unsigned: boolean;
  readonly new_key: boolean;
  readonly key_change: boolean;
  readonly downgrade: boolean;
  /** Yes to an update that adds access to every file on the computer. */
  readonly computer: boolean;
}

export interface InstalledSprout {
  readonly id: string;
  readonly name: string;
  readonly version: string;
  readonly dev: boolean;
  /** The parts on in the field. */
  readonly parts: readonly string[];
}

export interface FieldFile {
  readonly spec: FieldSpecDto;
  readonly sprouts: readonly { readonly id: string; readonly parts: readonly string[] | null }[];
}

export interface Installer {
  classify(path: string): Promise<DroppedKind>;
  /** What installing would mean; writes nothing. */
  inspect(path: string): Promise<Review>;
  install(field: string, review: Review, choice: Choice): Promise<void>;
  /** "Browse…": paths of the chosen files, empty if cancelled. */
  pick(): Promise<string[]>;
  /** "Dev folder…": the path of a sprout folder to run in dev mode, empty if cancelled. */
  pickFolder(): Promise<string[]>;
  inField(field: string): Promise<InstalledSprout[]>;
  readField(path: string): Promise<FieldFile>;
}

const commands = () => import("./bindings.ts").then((m) => m.commands);

export const appInstaller: Installer = {
  classify: async (path) => (await (await commands()).installClassify(path)) as DroppedKind,
  inspect: async (path) => (await (await commands()).installInspect(path)) as Review,
  install: async (field, review, choice) => {
    await (await commands()).installCommit(field, review.path, review.digest, choice);
  },
  pick: async () => (await commands()).installPick(),
  pickFolder: async () => (await commands()).installPickFolder(),
  inField: async (field) => (await commands()).sproutsInField(field),
  readField: async (path) => {
    const file = await (await commands()).fieldFileRead(path);
    return {
      spec: file.spec,
      sprouts: file.sprouts.map((s) => ({ id: s.id, parts: s.parts ?? null })),
    };
  },
};
