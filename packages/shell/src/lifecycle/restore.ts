// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The sprout to bring back when the window arrives at a field or a project (FR-6): the one that
 * was on last time, if the field still has it in its dock. With no project open (a general field,
 * or a field before its first project) the memory is the field's own.
 */
export function restoredSprout(
  remembered: string | null,
  dock: readonly { readonly id: string }[],
): string | null {
  return remembered !== null && dock.some((item) => item.id === remembered) ? remembered : null;
}
