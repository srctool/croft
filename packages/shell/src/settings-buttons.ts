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

/** A setting that holds a value (srctool/croft#252): `number`, `text`, `path`, `choice` or `switch`. */
export interface SettingsItem {
  readonly sprout: string;
  readonly sprout_name: string;
  readonly key: string;
  readonly label: string;
  readonly kind: "number" | "text" | "path" | "choice" | "switch";
  /** The value now (the declared default until the user sets one), as JSON text. */
  readonly value: string;
  readonly min: number | null;
  readonly max: number | null;
  readonly step: number | null;
  readonly options: readonly { value: string; label: string }[];
  readonly mode: string | null;
}

export interface SettingsButtons {
  list(field: string): Promise<SettingsButton[]>;
  /** The values the field's sprouts let the user set. */
  items(field: string): Promise<SettingsItem[]>;
  /** Saves a value (JSON text); the sprout hears `settings.changed`. Rejects what doesn't fit. */
  set(field: string, sprout: string, key: string, value: string): Promise<void>;
  /** Runs the button's command in its sprout (`commands.execute`). */
  press(field: string, command: string): Promise<void>;
}

const bindings = () => import("./bindings.ts");

export const appSettingsButtons: SettingsButtons = {
  list: async (field) => (await bindings()).commands.settingsButtons(field),
  items: async (field) =>
    (await (await bindings()).commands.settingsItems(field)) as unknown as SettingsItem[],
  set: async (field, sprout, key, value) => {
    await (await bindings()).commands.settingsSet(field, sprout, key, value);
  },
  press: async (field, command) => {
    await (await bindings()).commands.menuRun(field, command);
  },
};
