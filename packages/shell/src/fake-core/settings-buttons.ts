// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { SettingsButton, SettingsButtons, SettingsItem } from "../settings-buttons.ts";

export interface FakeSettingsButtons extends SettingsButtons {
  /** The commands pressed so far, as `[field, command]`. */
  readonly pressed: [string, string][];
  /** Plays the sprout writing the setting a button shows. */
  setStatus(text: string): void;
  /** The values saved so far, as `[sprout, key, JSON text]`. */
  readonly saved: [string, string, string][];
}

const ITEMS: SettingsItem[] = [
  {
    sprout: "acme.keeper",
    sprout_name: "Keeper",
    key: "fontSize",
    label: "Font size",
    kind: "number",
    value: "13",
    min: 8,
    max: 40,
    step: 1,
    options: [],
    mode: null,
  },
  {
    sprout: "acme.keeper",
    sprout_name: "Keeper",
    key: "shell",
    label: "Shell",
    kind: "choice",
    value: '"zsh"',
    min: null,
    max: null,
    step: null,
    options: [
      { value: "zsh", label: "zsh" },
      { value: "bash", label: "bash" },
    ],
    mode: null,
  },
  {
    sprout: "acme.keeper",
    sprout_name: "Keeper",
    key: "ligatures",
    label: "Ligatures",
    kind: "switch",
    value: "false",
    min: null,
    max: null,
    step: null,
    options: [],
    mode: null,
  },
];

/** One sprout with one button whose status text changes, for `pnpm shell:dev` and the tests. */
export function createFakeSettingsButtons(): FakeSettingsButtons {
  const pressed: [string, string][] = [];
  const saved: [string, string, string][] = [];
  const items = ITEMS.map((i) => ({ ...i }));
  let status: string | null = "Not installed";
  const button = (): SettingsButton => ({
    sprout: "acme.keeper",
    sprout_name: "Keeper",
    id: "download",
    label: "Download ffmpeg",
    command: "acme.keeper.download",
    status,
  });
  return {
    pressed,
    saved,
    setStatus: (text) => {
      status = text;
    },
    list: async () => [button()],
    items: async () => items.map((i) => ({ ...i })),
    set: async (_field, sprout, key, value) => {
      const item = items.find((i) => i.sprout === sprout && i.key === key);
      if (!item) throw new Error("That setting isn't declared by this sprout.");
      const v: unknown = JSON.parse(value);
      if (
        item.kind === "number" &&
        (typeof v !== "number" || v < (item.min ?? -Infinity) || v > (item.max ?? Infinity))
      )
        throw new Error("That number is outside the allowed range.");
      if (item.kind === "choice" && !item.options.some((o) => o.value === v))
        throw new Error("That isn't one of the choices.");
      if (item.kind === "switch" && typeof v !== "boolean")
        throw new Error("That value is not of this setting's kind.");
      (item as { value: string }).value = value;
      saved.push([sprout, key, value]);
    },
    press: async (field, command) => {
      pressed.push([field, command]);
    },
  };
}
