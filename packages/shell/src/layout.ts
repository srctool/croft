// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The sizes the user set by hand: kept by the core in the app, in memory in a browser. */

import type { StageArea } from "./lifecycle/divider.ts";

export interface Layout {
  /** The workbench's side width and bottom height in px; `null` for one never set. */
  stageSizes(): Promise<Record<StageArea, number | null>>;
  setStageSize(area: StageArea, size: number): Promise<void>;
  /** Whether the status bar is shown; it is until the user turns it off. */
  statusBar(): Promise<boolean>;
  setStatusBar(shown: boolean): Promise<void>;
}

const commands = () => import("./bindings.ts").then((m) => m.commands);

export function getLayout(): Layout {
  if ("__TAURI_INTERNALS__" in window) {
    return {
      stageSizes: async () => (await commands()).layoutStageSizes(),
      setStageSize: async (area, size) => {
        await (await commands()).layoutSetStageSize(area, size);
      },
      statusBar: async () => (await commands()).layoutStatusBar(),
      setStatusBar: async (shown) => {
        await (await commands()).layoutSetStatusBar(shown);
      },
    };
  }
  let statusBar = true;
  const stage: Record<StageArea, number | null> = { side: null, bottom: null };
  return {
    stageSizes: async () => ({ ...stage }),
    setStageSize: async (area, size) => {
      stage[area] = size;
    },
    statusBar: async () => statusBar,
    setStatusBar: async (shown) => {
      statusBar = shown;
    },
  };
}
