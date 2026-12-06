// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The window around the shell: which platform draws its buttons, and what they do. */

export interface WindowChrome {
  readonly mac: boolean;
  /** This window's label, to tell "open in another window" apart from "open here". */
  readonly label: string;
  minimize(): Promise<void>;
  toggleMaximize(): Promise<void>;
  close(): Promise<void>;
}

/** `?platform=linux` lets a browser show the Windows and Linux title bar. */
function isMac(): boolean {
  const forced = new URLSearchParams(location.search).get("platform");
  return forced ? forced === "mac" : navigator.userAgent.includes("Mac");
}

export async function getWindowChrome(): Promise<WindowChrome> {
  const mac = isMac();
  if (!("__TAURI_INTERNALS__" in window)) {
    const nothing = async (): Promise<void> => {};
    return { mac, label: "main", minimize: nothing, toggleMaximize: nothing, close: nothing };
  }
  const current = (await import("@tauri-apps/api/window")).getCurrentWindow();
  return {
    mac,
    label: current.label,
    minimize: () => current.minimize(),
    toggleMaximize: () => current.toggleMaximize(),
    close: () => current.close(),
  };
}
