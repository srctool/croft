// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** What a driver call points at. Give exactly one of `selector`, `text` or `role`. */
export interface Target {
  /** A CSS selector. */
  readonly selector?: string;
  /** Visible text (a substring, case-insensitive). */
  readonly text?: string;
  /** An ARIA role, with an optional accessible `name`. */
  readonly role?: string;
  readonly name?: string;
  /**
   * A sprout's full id: look inside that sprout's view frame, not the shell. Sprout views are
   * sandboxed iframes, so the shell's own selectors never reach into them.
   */
  readonly sprout?: string;
}

/** A call the driver can't make (bad arguments, or nothing there), with a message for the agent. */
export class UiError extends Error {
  override readonly name = "UiError";
}

/** The part of Playwright's `Page` and `FrameLocator` the resolver uses. */
export interface Scope<L> {
  locator(selector: string): L;
  getByText(text: string): L;
  getByRole(role: never, options?: { name?: string }): L;
}

export interface PageLike<L> extends Scope<L> {
  frameLocator(selector: string): Scope<L>;
}

/** The selector of a sprout's view frame in the shell (`croft-stage`). */
export const frameSelector = (sprout: string): string =>
  `croft-stage .instance[data-sprout="${sprout.replaceAll('"', '\\"')}"] iframe`;

/** Turns a target into a locator, or says what is wrong with it. */
export function resolve<L>(page: PageLike<L>, target: Target): L {
  const given = [target.selector, target.text, target.role].filter((v) => v !== undefined);
  if (given.length !== 1) {
    throw new UiError("Give exactly one of `selector`, `text` or `role`.");
  }
  if (target.name !== undefined && target.role === undefined) {
    throw new UiError("`name` goes with `role`.");
  }
  if (given.some((v) => v === "")) throw new UiError("A target can't be empty.");
  const scope: Scope<L> =
    target.sprout === undefined ? page : page.frameLocator(frameSelector(target.sprout));
  if (target.selector !== undefined) return scope.locator(target.selector);
  if (target.text !== undefined) return scope.getByText(target.text);
  return scope.getByRole(
    target.role as never,
    target.name === undefined ? undefined : { name: target.name },
  );
}
