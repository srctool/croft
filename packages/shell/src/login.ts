// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * "Start Croft at login" (Settings › General, srctool/croft#217): the user's choice, kept by the
 * core in Croft's settings, and whether this computer has a login item to offer. Only the user's
 * own change reaches the system; nothing is registered by looking at the page.
 */

export interface LoginState {
  readonly on: boolean;
  /** `false` where Croft has no login item, so the checkbox isn't shown. */
  readonly supported: boolean;
}

export interface Login {
  state(): Promise<LoginState>;
  setStartAtLogin(on: boolean): Promise<void>;
}

const commands = () => import("./bindings.ts").then((m) => m.commands);

/** In the app the core registers it; a browser has a fake (`fake-core/login.ts`). */
export const appLogin: Login = {
  state: async () => (await commands()).loginState(),
  setStartAtLogin: async (on) => {
    await (await commands()).loginSetStartAtLogin(on);
  },
};
