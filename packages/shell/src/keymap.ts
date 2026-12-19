// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The shell's side of `croft-core::keymap` (FR-46, ADR-50): what Settings › Keymap reads and
 * changes. The core finds the conflicts; the page only shows them.
 */

export interface Conflict {
  readonly command: string;
  readonly title: string;
  readonly source: string;
  readonly when: string | null;
}

export interface BoundKey {
  readonly key: string;
  /** `anywhere`, `sprout` or `when`. */
  readonly scope: string;
  /** The user set it. */
  readonly changed: boolean;
  readonly conflicts: readonly Conflict[];
}

export interface KeymapRow {
  readonly id: string;
  readonly title: string;
  /** `Croft` or a sprout's name. */
  readonly source: string;
  readonly sprout: string | null;
  readonly when: string | null;
  readonly scope: string;
  readonly keys: readonly BoundKey[];
  /** A key is kept for something that isn't there now. */
  readonly missing: boolean;
}

export interface KeymapPage {
  readonly preset: string;
  readonly presets: readonly string[];
  readonly rows: readonly KeymapRow[];
}

export interface KeyCheck {
  readonly key: string;
  readonly reserved: boolean;
  readonly conflicts: readonly Conflict[];
}

export interface Keymap {
  page(field: string): Promise<KeymapPage>;
  /** What a key would collide with, before it is set. */
  check(field: string, command: string, key: string, scope: string | null): Promise<KeyCheck>;
  bind(
    field: string,
    command: string,
    key: string,
    scope: string | null,
    replace: boolean,
  ): Promise<KeymapPage>;
  unbind(field: string, command: string, key: string): Promise<KeymapPage>;
  /** One command, one sprout's commands, or (neither) the whole field. */
  reset(field: string, command: string | null, sprout: string | null): Promise<KeymapPage>;
  setPreset(field: string, preset: string): Promise<KeymapPage>;
  /** Calls `handler` when the page should be read again (switcher items arrived). */
  watch(handler: (field: string) => void): Promise<void>;
}

const bindings = () => import("./bindings.ts");
const commands = async () => (await bindings()).commands;

export const appKeymap: Keymap = {
  page: async (field) => (await commands()).keymapPage(field),
  check: async (field, command, key, scope) =>
    (await commands()).keymapCheck(field, command, key, scope),
  bind: async (field, command, key, scope, replace) =>
    (await commands()).keymapBind(field, command, key, scope, replace),
  unbind: async (field, command, key) => (await commands()).keymapUnbind(field, command, key),
  reset: async (field, command, sprout) => (await commands()).keymapReset(field, command, sprout),
  setPreset: async (field, preset) => (await commands()).keymapSetPreset(field, preset),
  watch: async (handler) => {
    await (await bindings()).events.keymapChanged.listen(({ payload }) => handler(payload.field));
  },
};
