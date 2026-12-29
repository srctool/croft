// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The rules of the page header (srctool/croft#302), as plain functions tested without a browser. */

/** The words on the Back button: it names the place Back leads to, so it's never a guess. */
export function backLabel(place: string | null | undefined): string {
  const name = place?.trim();
  return name ? `Back to ${name}` : "Back";
}

/** What a keydown tells `escLeavesPage`: only what the decision needs. */
export interface EscContext {
  readonly key: string;
  /** A handler below already took the key (`preventDefault`). */
  readonly defaultPrevented: boolean;
  /** The element names along the event's path, innermost first, in lower case. */
  readonly path: readonly {
    readonly tag: string;
    readonly role: string | null;
    readonly editable: boolean;
  }[];
}

const OWN_ESC_TAGS = new Set(["input", "textarea", "select", "camo-text-field", "camo-dialog"]);
const OWN_ESC_ROLES = new Set(["dialog", "alertdialog", "menu", "listbox", "combobox", "textbox"]);

/**
 * Whether Esc leaves the page: unless something inside has it first (a text field, a menu, a
 * dialog, the palette), which closes itself with the same key.
 */
export function escLeavesPage(ctx: EscContext): boolean {
  if (ctx.key !== "Escape" || ctx.defaultPrevented) return false;
  return !ctx.path.some(
    (el) =>
      el.editable || OWN_ESC_TAGS.has(el.tag) || (el.role !== null && OWN_ESC_ROLES.has(el.role)),
  );
}

/** The path of a keyboard event in the shape `escLeavesPage` reads. */
export function escContext(event: KeyboardEvent): EscContext {
  return {
    key: event.key,
    defaultPrevented: event.defaultPrevented,
    path: event.composedPath().flatMap((node) =>
      node instanceof HTMLElement
        ? [
            {
              tag: node.localName,
              role: node.getAttribute("role"),
              editable: node.isContentEditable,
            },
          ]
        : [],
    ),
  };
}
