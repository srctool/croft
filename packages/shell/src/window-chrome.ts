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
  /** Calls `handler` now and whenever the window enters or leaves full screen. */
  watchFullscreen(handler: (fullscreen: boolean) => void): Promise<void>;
  exitFullscreen(): Promise<void>;
  /** Paths dropped from the OS onto the top `height` CSS pixels of the window. */
  onDropAtTop(height: number, handler: (paths: string[]) => void): Promise<void>;
}

/**
 * `?platform=linux` lets a browser show the Windows and Linux title bar, and `?fullscreen` the
 * macOS full-screen one.
 */
function isMac(): boolean {
  const forced = new URLSearchParams(location.search).get("platform");
  return forced ? forced === "mac" : navigator.userAgent.includes("Mac");
}

export async function getWindowChrome(): Promise<WindowChrome> {
  const mac = isMac();
  if (!("__TAURI_INTERNALS__" in window)) {
    const nothing = async (): Promise<void> => {};
    let fullscreen = new URLSearchParams(location.search).has("fullscreen");
    let watcher: (value: boolean) => void = () => {};
    return {
      mac,
      label: "main",
      minimize: nothing,
      toggleMaximize: nothing,
      close: nothing,
      onDropAtTop: nothing,
      watchFullscreen: async (handler) => {
        watcher = handler;
        handler(fullscreen);
      },
      exitFullscreen: async () => {
        fullscreen = false;
        watcher(fullscreen);
      },
    };
  }
  const current = (await import("@tauri-apps/api/window")).getCurrentWindow();
  return {
    mac,
    label: current.label,
    minimize: () => current.minimize(),
    toggleMaximize: () => current.toggleMaximize(),
    close: () => current.close(),
    watchFullscreen: async (handler) => {
      const report = async (): Promise<void> => handler(await current.isFullscreen());
      // Entering and leaving full screen both resize the window.
      await current.onResized(() => void report());
      await report();
    },
    exitFullscreen: () => current.setFullscreen(false),
    onDropAtTop: async (height, handler) => {
      const { getCurrentWebview } = await import("@tauri-apps/api/webview");
      await getCurrentWebview().onDragDropEvent(({ payload }) => {
        // Positions are in physical pixels.
        if (payload.type === "drop" && payload.position.y / window.devicePixelRatio <= height) {
          handler(payload.paths);
        }
      });
    },
  };
}
