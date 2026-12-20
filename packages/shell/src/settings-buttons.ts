// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The buttons sprouts put on the Settings page (`contributes.settings`, `kind = "button"`,
 * srctool/croft#210). The core lists them with the text of their `status` setting; pressing one
 * runs the command it names, the way a menu item does.
 */

export interface SettingsButton {
  readonly sprout: string;
  readonly sprout_name: string;
  readonly id: string;
  readonly label: string;
  /** The declared command that pressing the button runs. */
  readonly command: string;
  /** The text of the setting the button names, when it has a value. */
  readonly status: string | null;
}

export interface SettingsButtons {
  list(field: string): Promise<SettingsButton[]>;
  /** Runs the button's command in its sprout (`commands.execute`). */
  press(field: string, command: string): Promise<void>;
}

const bindings = () => import("./bindings.ts");

export const appSettingsButtons: SettingsButtons = {
  list: async (field) => (await bindings()).commands.settingsButtons(field),
  press: async (field, command) => {
    await (await bindings()).commands.menuRun(field, command);
  },
};
