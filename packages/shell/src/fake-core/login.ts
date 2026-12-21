// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { CommandError } from "../core.ts";
import type { Login } from "../login.ts";

export interface FakeLogin extends Login {
  /** What the user asked for, in order. */
  readonly asked: boolean[];
}

/** An in-memory choice, for `pnpm shell:dev` and the tests. */
export function createFakeLogin({ supported = true }: { supported?: boolean } = {}): FakeLogin {
  const asked: boolean[] = [];
  let on = false;
  return {
    asked,
    state: async () => ({ on, supported }),
    setStartAtLogin: async (value) => {
      if (!supported) {
        throw {
          code: "croft-host-login-unsupported",
          message: "Croft can't start at login on this computer yet.",
        } satisfies CommandError;
      }
      asked.push(value);
      on = value;
    },
  };
}
