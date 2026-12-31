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
  /** The sprout switcher: the round `button` (default) or the floating `bar` (FR-66). */
  switcher(): Promise<"button" | "bar">;
  setSwitcher(kind: "button" | "bar"): Promise<void>;
  /** Whether the companion rail also writes the names (FR-67); off by default. */
  companionNames(): Promise<boolean>;
  setCompanionNames(shown: boolean): Promise<void>;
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
      switcher: async () =>
        (await (await commands()).layoutSwitcher()) === "bar" ? "bar" : "button",
      setSwitcher: async (kind) => {
        await (await commands()).layoutSetSwitcher(kind);
      },
      companionNames: async () => (await commands()).layoutCompanionNames(),
      setCompanionNames: async (shown) => {
        await (await commands()).layoutSetCompanionNames(shown);
      },
    };
  }
  let statusBar = true;
  let switcher: "button" | "bar" = "button";
  let names = false;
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
    switcher: async () => switcher,
    setSwitcher: async (kind) => {
      switcher = kind;
    },
    companionNames: async () => names,
    setCompanionNames: async (shown) => {
      names = shown;
    },
  };
}
