// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Sprout views in frames (FR-25, ADR-18): one `<iframe sandbox="allow-scripts">` per view, never
 * with `allow-same-origin`, loaded from the `sprout` protocol the host serves
 * (`croft-core::serve`). {@link Bridge} does the message handling; this joins it to real frames.
 */

import { Bridge, type BridgeHandler, type FrameTarget } from "./bridge.ts";
import { collectTokens, ThemeSync } from "./theme.ts";

/** The sandbox every view frame gets. `allow-same-origin` must never be in it. */
export const FRAME_SANDBOX = "allow-scripts";

/**
 * The only browser feature a view frame may ever be given (a permission policy, not the CSP), and
 * only for a sprout whose part declares `ui.pictureInPicture`. The browser still needs a click in
 * the view. Full screen goes through `ui.setFullScreen`; no clipboard, camera or microphone.
 */
export const FRAME_ALLOW_PICTURE_IN_PICTURE = "picture-in-picture";

export type Platform = "windows" | "other";

/** Windows' WebView2 can't give a custom scheme its own origin, so the id goes in the path (R-2). */
export function detectPlatform(userAgent: string): Platform {
  return /windows/i.test(userAgent) ? "windows" : "other";
}

/** Where a view loads from: `sprout://<id>/<entry>`, or on Windows `http://sprout.localhost/<id>/<entry>`. */
export function viewUrl(sproutId: string, entry: string, platform: Platform): string {
  const path = entry
    .split("/")
    .filter((part) => part !== "" && part !== ".")
    .map(encodeURIComponent)
    .join("/");
  return platform === "windows"
    ? `http://sprout.localhost/${sproutId}/${path}`
    : `sprout://${sproutId}/${path}`;
}

export interface ViewSpec {
  sproutId: string;
  viewId: string;
  /** The view's HTML file inside the sprout, from its manifest (`entry`). */
  entry: string;
  /** The sprout declared `ui.pictureInPicture`: the frame gets `allow` for it, nothing else. */
  pictureInPicture?: boolean;
  /** Loads this instead: the browser dev shell has no `sprout` scheme. */
  src?: string;
}

/** Creates view frames and keeps them wired to the bridge and the theme. */
export class FrameHost {
  readonly bridge: Bridge;
  readonly theme: ThemeSync;
  readonly #platform: Platform;
  readonly #document: Document;

  constructor(options: {
    handler: BridgeHandler;
    document?: Document;
    window?: Window;
    /** Where the theme tokens are read; the element that draws the views. */
    themeFrom?: Element;
  }) {
    const doc = options.document ?? document;
    const win = options.window ?? window;
    this.#document = doc;
    this.#platform = detectPlatform(win.navigator.userAgent);
    this.bridge = new Bridge(options.handler);
    this.theme = new ThemeSync(this.bridge, () =>
      collectTokens(win.getComputedStyle(options.themeFrom ?? doc.documentElement)),
    );
    win.addEventListener("message", (event) => {
      void this.bridge.receive(event.source, event.data);
    });
    // The look changes through the root element's classes and inline style.
    new MutationObserver(() => this.theme.update()).observe(doc.documentElement, {
      attributes: true,
      attributeFilter: ["class", "style", "data-theme"],
    });
  }

  /** Where a view of a sprout loads from on this platform. */
  url(sproutId: string, entry: string): string {
    return viewUrl(sproutId, entry, this.#platform);
  }

  /** Makes the frame for a view and adds it to `parent`. The caller starts it once it has loaded. */
  create(spec: ViewSpec, parent: HTMLElement): { frame: HTMLIFrameElement; target: FrameTarget } {
    const frame = this.#document.createElement("iframe");
    // Scripts only: no same-origin access, no forms, no popups, no top navigation.
    frame.setAttribute("sandbox", FRAME_SANDBOX);
    if (spec.pictureInPicture) frame.setAttribute("allow", FRAME_ALLOW_PICTURE_IN_PICTURE);
    frame.title = `${spec.sproutId}: ${spec.viewId}`;
    frame.src = spec.src ?? this.url(spec.sproutId, spec.entry);
    parent.append(frame);
    const target: FrameTarget = {
      get source() {
        return frame.contentWindow;
      },
      sproutId: spec.sproutId,
      viewId: spec.viewId,
      post: (message) => frame.contentWindow?.postMessage(message, "*"),
    };
    this.bridge.add(target);
    return { frame, target };
  }
}
