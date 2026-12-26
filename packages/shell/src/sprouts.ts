// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The shell's side of `croft-core::manage`: the Sprouts page and Configure parts. */

import type { ReviewPart } from "./install.ts";

export interface SproutRow {
  readonly id: string;
  readonly name: string;
  readonly version: string;
  readonly dev: boolean;
  /** SVG source, or `null` to draw the initial. */
  readonly icon: string | null;
  /** SVG source of the color tile art, if the sprout has any. */
  readonly iconArt: string | null;
  /** The pinned signing key; `null` for an unsigned sprout or a dev folder. */
  readonly key: string | null;
  /** The titles of the parts on in this field. */
  readonly parts: readonly string[];
  /** The names of the other fields it is on in. */
  readonly elsewhere: readonly string[];
}

export interface SproutsPage {
  readonly here: readonly SproutRow[];
  readonly others: readonly SproutRow[];
}

export interface SproutParts {
  readonly id: string;
  readonly name: string;
  readonly parts: readonly ReviewPart[];
  /** `null` when the sprout isn't on in the field. */
  readonly on: readonly string[] | null;
}

export interface Sprouts {
  page(field: string): Promise<SproutsPage>;
  parts(field: string, id: string): Promise<SproutParts>;
  /** Sets the field's parts, turning the sprout on in it if it wasn't. */
  setParts(field: string, id: string, parts: readonly string[]): Promise<void>;
}

const commands = async () => (await import("./bindings.ts")).commands;

export const appSprouts: Sprouts = {
  page: async (field) => {
    const page = await (await commands()).sproutsPage(field);
    const rows = (list: typeof page.here) =>
      list.map(
        ({ icon_art, ...row }) =>
          ({ ...row, icon: row.icon ?? null, iconArt: icon_art ?? null }) as SproutRow,
      );
    return { here: rows(page.here), others: rows(page.others) };
  },
  parts: async (field, id) => (await (await commands()).sproutsParts(field, id)) as SproutParts,
  setParts: async (field, id, parts) => {
    await (await commands()).sproutsSetParts(field, id, [...parts]);
  },
};
