// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** How sprout tiles look: one shape and one style for the app, kept by `croft-core::look`. */

export type IconShape = "squircle" | "circle" | "rounded";
export type IconStyle = "color" | "tinted" | "mono";

export interface IconLook {
  readonly shape: IconShape;
  readonly style: IconStyle;
}

export const defaultLook: IconLook = { shape: "squircle", style: "color" };

export interface Looks {
  get(): Promise<IconLook>;
  set(look: IconLook): Promise<void>;
  /** Calls `handler` when the look changed, in any window. */
  watch(handler: (look: IconLook) => void): Promise<void>;
}

const bindings = () => import("./bindings.ts");

export const appLooks: Looks = {
  get: async () => (await bindings()).commands.iconLook(),
  set: async (look) => {
    await (await bindings()).commands.iconLookSet(look);
  },
  watch: async (handler) => {
    await (await bindings()).events.iconLookChanged.listen(({ payload }) => handler(payload));
  },
};
