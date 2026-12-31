// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** What a dock item says about itself that the choice below needs. */
export interface Choosable {
  readonly id: string;
  readonly needsProject: boolean;
}

/**
 * The sprout to bring back when the window arrives at a field or a project (FR-6): the one that
 * was on last time, if the field still has it in its dock. With no project open (a field before
 * its first project, or one whose sprouts need none) the memory is the field's own.
 */
export function restoredSprout(
  remembered: string | null,
  dock: readonly { readonly id: string }[],
): string | null {
  return remembered !== null && dock.some((item) => item.id === remembered) ? remembered : null;
}

/**
 * What opening a field shows (FR-62): the last active sprout, else the first in dock order. With
 * no project open a sprout that needs one is skipped for the first that needs none; when every
 * sprout needs one, `sheet` names the sprout Croft asks the user to open a folder for.
 */
export function sproutToShow(
  remembered: string | null,
  dock: readonly Choosable[],
  hasProject: boolean,
): { sprout: string | null; sheet: string | null } {
  const first = dock.find((item) => item.id === remembered) ?? dock[0];
  if (!first) return { sprout: null, sheet: null };
  if (hasProject || !first.needsProject) return { sprout: first.id, sheet: null };
  const free = dock.find((item) => !item.needsProject);
  return free ? { sprout: free.id, sheet: null } : { sprout: null, sheet: first.id };
}
