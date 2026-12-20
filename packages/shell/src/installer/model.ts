// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** What Configure parts and the Sprouts page say, as plain functions. */

import type { ReviewPart } from "../install.ts";
import { permissions } from "../onboarding/model.ts";
import type { SproutRow } from "../sprouts.ts";

/** What the chosen parts ask for, saying which of it the field hasn't allowed yet. */
export function asked(
  parts: readonly ReviewPart[],
  before: readonly string[],
  after: readonly string[],
): { text: string; added: boolean }[] {
  const had = new Set(permissions({ parts }, before));
  return permissions({ parts }, after).map((text) => ({ text, added: !had.has(text) }));
}

export function signer(row: Pick<SproutRow, "dev" | "key">): string {
  if (row.dev) return "Dev folder";
  if (!row.key) return "Not signed";
  return `Signed with ${row.key.slice(0, 12)}…`;
}

/** What the confirm step for Uninstall says. Cancel is its default button. */
export function uninstallText(sprout: { readonly name: string; readonly dev: boolean }): {
  readonly title: string;
  readonly message: string;
  readonly confirm: string;
} {
  const tools =
    "Tools in Croft’s tool cache are shared and stay; clear them in Settings › Storage.";
  if (sprout.dev) {
    return {
      title: `Remove ${sprout.name} from Croft?`,
      message: `${sprout.name} is removed in every field, and all of the data Croft kept for it is deleted: settings, stored data, saved state, cache and secrets. Your source folder stays where it is. Your own project files are not touched. ${tools}`,
      confirm: "Remove",
    };
  }
  return {
    title: `Uninstall ${sprout.name}?`,
    message: `All of ${sprout.name}’s data will be deleted, in every field: its files, settings, stored data, saved state, cache and secrets. Your own project files are not touched, including anything it wrote into them. ${tools}`,
    confirm: "Uninstall",
  };
}

/** The publisher is the first part of the id, which sprouts take from their author. */
export const publisher = (id: string): string => id.split(".")[0] ?? id;
