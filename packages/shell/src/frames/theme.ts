// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Theme tokens for sprout views (ADR-37, ADR-38). The shell's `--camo-*` custom properties
 * (colors, type, component sizes) are sent into each frame when it starts (the `theme` in
 * `initialize`) and again whenever they change, as the `theme.changed` host event of the plugin
 * API (`{ tokens }`). A view applies them to its own `:root`.
 */

import type { Bridge } from "./bridge.ts";

/** Anything that lists custom properties: a `CSSStyleDeclaration` of the root element. */
export interface StyleSource {
  readonly length: number;
  item(index: number): string;
  getPropertyValue(name: string): string;
}

/** Every `--camo-*` property of the source, with its value. */
export function collectTokens(style: StyleSource): Record<string, string> {
  const tokens: Record<string, string> = {};
  for (let index = 0; index < style.length; index++) {
    const name = style.item(index);
    if (name.startsWith("--camo-")) tokens[name] = style.getPropertyValue(name).trim();
  }
  return tokens;
}

/**
 * Keeps frames in step with the shell's tokens: `current()` for a frame that is starting, `update()`
 * when the look changes. Sends only when something changed.
 */
export class ThemeSync {
  readonly #read: () => Record<string, string>;
  readonly #bridge: Bridge;
  #last: Record<string, string>;

  constructor(bridge: Bridge, read: () => Record<string, string>) {
    this.#bridge = bridge;
    this.#read = read;
    this.#last = read();
  }

  /** The tokens a frame starting now gets in `initialize`. */
  current(): Record<string, string> {
    return { ...this.#last };
  }

  /** Reads the tokens again; if they differ, tells every frame. Returns whether it did. */
  update(): boolean {
    const next = this.#read();
    const same =
      Object.keys(next).length === Object.keys(this.#last).length &&
      Object.entries(next).every(([name, value]) => this.#last[name] === value);
    if (same) return false;
    this.#last = next;
    this.#bridge.notify("events.event", { topic: "theme.changed", payload: { tokens: next } });
    return true;
  }
}
