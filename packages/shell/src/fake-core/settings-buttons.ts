// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { SettingsButton, SettingsButtons } from "../settings-buttons.ts";

export interface FakeSettingsButtons extends SettingsButtons {
  /** The commands pressed so far, as `[field, command]`. */
  readonly pressed: [string, string][];
  /** Plays the sprout writing the setting a button shows. */
  setStatus(text: string): void;
}

/** One sprout with one button whose status text changes, for `pnpm shell:dev` and the tests. */
export function createFakeSettingsButtons(): FakeSettingsButtons {
  const pressed: [string, string][] = [];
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
    setStatus: (text) => {
      status = text;
    },
    list: async () => [button()],
    press: async (field, command) => {
      pressed.push([field, command]);
    },
  };
}
