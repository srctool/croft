// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The review screen's rules: which parts are on, what they ask for, and what needs a yes. */

import type { Choice, Review } from "../install.ts";

/** Required parts, the wanted ones and everything they need; unsupported ones are left out. */
type Offered = Pick<Review, "parts">;

export function resolveParts(review: Offered, wanted: Iterable<string>): string[] {
  const parts = new Map(review.parts.map((p) => [p.id, p]));
  const on = new Set<string>();
  const add = (id: string): void => {
    const part = parts.get(id);
    if (!part?.supported || on.has(id)) return;
    on.add(id);
    for (const needed of part.needs) add(needed);
  };
  for (const part of review.parts) if (part.required) add(part.id);
  for (const id of wanted) add(id);
  return review.parts.filter((p) => on.has(p.id)).map((p) => p.id);
}

export function defaultParts(review: Offered): string[] {
  return resolveParts(
    review,
    review.parts.filter((p) => p.default).map((p) => p.id),
  );
}

/** A part another chosen part needs can't be turned off on its own. */
export function locked(review: Offered, on: readonly string[], id: string): boolean {
  const part = review.parts.find((p) => p.id === id);
  return (
    !part?.supported ||
    part.required ||
    review.parts.some((p) => p.id !== id && on.includes(p.id) && p.needs.includes(id))
  );
}

/** What the chosen parts ask for, each line once. */
export function permissions(review: Offered, on: readonly string[]): string[] {
  return [...new Set(review.parts.filter((p) => on.includes(p.id)).flatMap((p) => p.permissions))];
}

export function memoryMb(review: Offered, on: readonly string[]): number | null {
  const known = review.parts.filter((p) => on.includes(p.id) && p.memory_mb !== null);
  return known.length ? known.reduce((sum, p) => sum + (p.memory_mb ?? 0), 0) : null;
}

/** The question the user has to answer before installing, if any. */
export function question(review: Review): string | null {
  if (review.trust === "unsigned") return "Install anyway (unsigned)";
  if (review.trust === "changed") return "Install although the signing key changed";
  if (review.change === "downgrade") return `Replace ${review.from} with this older version`;
  if (review.adds_computer) return "Allow this update to reach every file on this computer";
  return null;
}

export const SIGNATURE: Record<Review["trust"], string> = {
  pinned: "Signed by the key you already trust for this sprout.",
  new: "Signed. Installing remembers this key for later updates.",
  changed: "Signed by a different key than before. Check with the author before you go on.",
  unsigned: "Not signed: nothing shows who made it or that it wasn't changed.",
  dev: "A folder in development, run from where it is.",
};

export function choiceFor(review: Review, parts: readonly string[], agreed: boolean): Choice {
  return {
    parts: [...parts],
    unsigned: review.trust === "unsigned" && agreed,
    // The first install pins the key: pressing Install is the yes, with the key on screen.
    new_key: review.trust === "new",
    key_change: review.trust === "changed" && agreed,
    downgrade: review.change === "downgrade" && agreed,
    computer: review.adds_computer && agreed,
  };
}

/** The screens of the new-field flow, in the order a user meets them. */
export type FlowStep =
  | "welcome"
  | "field"
  | "custom"
  | "sprouts"
  | "review"
  | "installing"
  | "project";

/** What a flow's Back does: the step before, `"leave"` for the flow's first screen, or `null` where there is no Back. */
export function flowBack(
  step: FlowStep,
  mode: "first" | "new" | "install",
  fromKit: boolean,
): FlowStep | "leave" | null {
  switch (step) {
    case "welcome":
    case "installing":
    case "project":
      return null;
    case "field":
      return mode === "first" ? "welcome" : "leave";
    case "custom":
      return "field";
    case "sprouts":
      if (mode === "install") return "leave";
      // A kit came from the welcome step; otherwise the field was being named.
      return fromKit ? (mode === "first" ? "welcome" : "field") : "custom";
    case "review":
      return "sprouts";
  }
}

/** The name of the place Back leads to, for the header's "Back to …". */
export const STEP_NAMES: Partial<Record<FlowStep, string>> = {
  welcome: "Welcome",
  field: "Set up a field",
  custom: "Your field",
  sprouts: "Sprouts",
};
