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

/** The publisher is the first part of the id, which sprouts take from their author. */
export const publisher = (id: string): string => id.split(".")[0] ?? id;
