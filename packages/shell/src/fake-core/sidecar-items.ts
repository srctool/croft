// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { SidecarItems } from "../sidecar-items.ts";
import type { SidecarItem } from "../status-bar/model.ts";

export interface FakeSidecarItems extends SidecarItems {
  /** Start and Stop so far, as `[action, field, sprout]`. */
  readonly acted: ["start" | "stop", string, string][];
  /** The commands run so far, as `[field, command]`. */
  readonly pressed: [string, string][];
  /** Plays the sprout writing the setting the item shows. */
  setText(text: string | null): void;
}

/** One helper that starts and stops, for `pnpm shell:dev` and the tests. */
export function createFakeSidecarItems(): FakeSidecarItems {
  const acted: ["start" | "stop", string, string][] = [];
  const pressed: [string, string][] = [];
  let running = false;
  let text: string | null = null;
  const item = (): SidecarItem => ({
    sprout: "acme.farmhand",
    sprout_name: "Farmhand",
    part: "main",
    id: "helper",
    label: "Farmhand",
    command: "acme.farmhand.open",
    text,
    running,
    state: running ? "running" : "off",
  });
  return {
    acted,
    pressed,
    setText: (next) => {
      text = next;
    },
    list: async () => [item()],
    start: async (field, sprout) => {
      acted.push(["start", field, sprout]);
      running = true;
    },
    stop: async (field, sprout) => {
      acted.push(["stop", field, sprout]);
      running = false;
    },
    run: async (field, command) => {
      pressed.push([field, command]);
    },
  };
}
