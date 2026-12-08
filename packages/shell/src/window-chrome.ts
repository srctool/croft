// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The window around the shell: which platform draws its buttons, and what they do. */

export type Drag =
  | { readonly type: "enter"; readonly paths: readonly string[] }
  | { readonly type: "leave" }
  | { readonly type: "drop"; readonly paths: readonly string[]; readonly y: number };

export interface WindowChrome {
  readonly mac: boolean;
  /** This window's label, to tell "open in another window" apart from "open here". */
  readonly label: string;
  minimize(): Promise<void>;
  toggleMaximize(): Promise<void>;
  close(): Promise<void>;
  /** Calls `handler` now and whenever the window enters or leaves full screen. */
  watchFullscreen(handler: (fullscreen: boolean) => void): Promise<void>;
  /** Waits for `handler` before the window closes. */
  onClose(handler: () => Promise<void>): Promise<void>;
  /** Files and folders dragged from the OS over the window. `y` is in CSS pixels. */
  onDrag(handler: (drag: Drag) => void): Promise<void>;
}

/**
 * `?platform=linux` lets a browser show the Windows and Linux title bar, and `?fullscreen` the
 * full-screen one.
 */
function isMac(): boolean {
  const forced = new URLSearchParams(location.search).get("platform");
  return forced ? forced === "mac" : navigator.userAgent.includes("Mac");
}

export async function getWindowChrome(): Promise<WindowChrome> {
  const mac = isMac();
  if (!("__TAURI_INTERNALS__" in window)) {
    const nothing = async (): Promise<void> => {};
    const fullscreen = new URLSearchParams(location.search).has("fullscreen");
    return {
      mac,
      label: "main",
      minimize: nothing,
      toggleMaximize: nothing,
      close: nothing,
      onClose: async (handler) => {
        Object.assign(window, { croftClose: handler });
      },
      // `pnpm shell:dev` and the browser tests drag by calling `croftDrag`.
      onDrag: async (handler) => {
        Object.assign(window, { croftDrag: handler });
      },
      watchFullscreen: async (handler) => handler(fullscreen),
    };
  }
  const current = (await import("@tauri-apps/api/window")).getCurrentWindow();
  return {
    mac,
    label: current.label,
    minimize: () => current.minimize(),
    toggleMaximize: () => current.toggleMaximize(),
    close: () => current.close(),
    // Tauri destroys the window once the handler has resolved.
    onClose: async (handler) => {
      await current.onCloseRequested(async () => handler());
    },
    watchFullscreen: async (handler) => {
      const report = async (): Promise<void> => handler(await current.isFullscreen());
      // Entering and leaving full screen both resize the window.
      await current.onResized(() => void report());
      await report();
    },
    onDrag: async (handler) => {
      const { getCurrentWebview } = await import("@tauri-apps/api/webview");
      await getCurrentWebview().onDragDropEvent(({ payload }) => {
        if (payload.type === "enter") handler({ type: "enter", paths: payload.paths });
        else if (payload.type === "leave") handler({ type: "leave" });
        else if (payload.type === "drop") {
          // Positions are in physical pixels.
          const y = payload.position.y / window.devicePixelRatio;
          handler({ type: "drop", paths: payload.paths, y });
        }
      });
    },
  };
}
