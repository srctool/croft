// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { RecoveryAction, SidecarEvent, SidecarStatus, Sidecars } from "../sidecars.ts";

export interface FakeSidecars extends Sidecars {
  /** Plays a helper changing state. */
  set(status: SidecarStatus): void;
  /** Plays a helper publishing an event. */
  publish(event: SidecarEvent): void;
  readonly acted: [RecoveryAction, string, string][];
}

/** Helpers that do nothing until a test or `pnpm shell:dev` plays one, for the browser shell. */
export function createFakeSidecars(): FakeSidecars {
  const acted: [RecoveryAction, string, string][] = [];
  const known = new Map<string, SidecarStatus>();
  let onStatus: (status: SidecarStatus) => void = () => {};
  let onEvent: (event: SidecarEvent) => void = () => {};
  return {
    acted,
    set: (status) => {
      known.set(`${status.field}/${status.sprout}`, status);
      onStatus(status);
    },
    publish: (event) => onEvent(event),
    state: async () => [...known.values()],
    watch: async (status, event) => {
      onStatus = status;
      onEvent = event;
    },
    act: async (action, field, sprout) => {
      acted.push([action, field, sprout]);
    },
  };
}
