// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The sizes the user set by hand: kept by the core in the app, in memory in a browser. */

export interface Layout {
  /** The file tree's share of the window's width; `null` until the user has resized it. */
  sideSize(): Promise<number | null>;
  setSideSize(size: number): Promise<void>;
}

const commands = () => import("./bindings.ts").then((m) => m.commands);

export function getLayout(): Layout {
  if ("__TAURI_INTERNALS__" in window) {
    return {
      sideSize: async () => (await commands()).layoutSideSize(),
      setSideSize: async (size) => {
        await (await commands()).layoutSetSideSize(size);
      },
    };
  }
  let kept: number | null = null;
  return {
    sideSize: async () => kept,
    setSideSize: async (size) => {
      kept = size;
    },
  };
}
