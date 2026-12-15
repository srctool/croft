// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The browser side of `sprout dev --browser`: a page that plays the host. It frames the
 * sprout's view in a sandboxed iframe, bridges the frame's `postMessage` calls to a
 * {@link FakeHost}, and relays the sidecar's JSON-RPC over a WebSocket to the `sprout`
 * process that runs it. A side panel shows every call, so a denied permission is visible.
 *
 * Like the real shell's bridge, it tags each call with the half that made it (the frame
 * can't forge it) and only listens to messages whose source is the frame.
 */

import { ErrorCode, RpcError, type Transport, type WireMessage } from "@srctool/sprout";
import { bridge } from "./bridge.js";
import { FakeHost, type FakeManifest } from "./host.js";

/** What `sprout dev` serves at `/__croft/config.json`. */
export interface ShellConfig {
  manifest: FakeManifest;
  /** Seed files of the demo project (text), from the sprout's `dev/project/` folder. */
  files: Record<string, string>;
  /** Seed binary files (images, video) as base64, from the same folder. */
  binaryFiles?: Record<string, string>;
  storagePath: string;
  cachePath: string;
  /** Where the view is served, for example `/sprout/views/index.html`. */
  viewUrl: string;
  /** The WebSocket that relays the sidecar, or `null` for a sprout without one. */
  sidecarUrl: string | null;
  /** A resource URI to hand to the first opener once the view is up (`sprout dev --open`). */
  open?: string | null;
}

function frameTransport(frame: HTMLIFrameElement): Transport {
  const listeners: Array<(message: unknown) => void> = [];
  window.addEventListener("message", (event) => {
    if (event.source !== frame.contentWindow) return;
    for (const listener of listeners) listener(event.data);
  });
  return {
    send: (message) => frame.contentWindow?.postMessage(message, "*"),
    onMessage: (listener) => {
      listeners.push(listener);
    },
    onClose: () => {},
    close: () => {},
  };
}

function socketTransport(socket: WebSocket): Transport {
  const messageListeners: Array<(message: unknown) => void> = [];
  const closeListeners: Array<() => void> = [];
  socket.addEventListener("message", (event) => {
    if (typeof event.data !== "string") return;
    try {
      const message: unknown = JSON.parse(event.data);
      for (const listener of messageListeners) listener(message);
    } catch {
      // Not JSON: the relay only forwards messages, so this can't be a reply to anything.
    }
  });
  socket.addEventListener("close", () => {
    for (const listener of closeListeners) listener();
  });
  return {
    send: (message: WireMessage) => {
      if (socket.readyState === WebSocket.OPEN) socket.send(JSON.stringify(message));
    },
    onMessage: (listener) => {
      messageListeners.push(listener);
    },
    onClose: (listener) => {
      closeListeners.push(listener);
    },
    close: () => socket.close(),
  };
}

function el<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  props: { class?: string; text?: string } = {},
  children: Node[] = [],
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (props.class) node.className = props.class;
  if (props.text !== undefined) node.textContent = props.text;
  for (const child of children) node.append(child);
  return node;
}

/** Builds the page inside `root` and connects the view and the sidecar; they start in the background. */
export async function startShell(root: HTMLElement, config: ShellConfig): Promise<FakeHost> {
  const host = new FakeHost({
    manifest: config.manifest,
    files: config.files,
    ...(config.binaryFiles ? { binaryFiles: config.binaryFiles } : {}),
    storagePath: config.storagePath,
    cachePath: config.cachePath,
    locale: navigator.language,
  });
  const hostLog: string[] = [];
  const log = (line: string) => {
    hostLog.unshift(line);
    hostLog.length = Math.min(hostLog.length, 30);
  };

  const frame = el("iframe", { class: "view" });
  // The same sandbox the real host uses: scripts, but no same-origin access, no network of
  // its own. `?sandbox=off` runs the view unsandboxed, only to debug with tools that can't
  // enter a sandboxed frame; the page says so.
  const sandboxed = new URLSearchParams(location.search).get("sandbox") !== "off";
  if (sandboxed) frame.setAttribute("sandbox", "allow-scripts");
  frame.title = `${config.manifest.name} view`;
  const sidecarStatus = el("span", {
    class: "chip",
    text: config.sidecarUrl ? "sidecar: starting" : "no sidecar",
  });
  const sandboxChip = sandboxed
    ? null
    : el("span", { class: "chip none", text: "sandbox OFF (debug)" });
  const calls = el("ol", { class: "calls" });
  const state = el("pre", { class: "state" });
  const hostEvents = el("ul", { class: "calls" });

  const button = (label: string, run: () => unknown) => {
    const b = el("button", { text: label });
    b.addEventListener("click", () => {
      Promise.resolve(run()).catch((error: unknown) =>
        log(`${label}: ${error instanceof Error ? error.message : String(error)}`),
      );
    });
    return b;
  };
  const toolbar = el("div", { class: "toolbar" }, [
    button("Hide", () => host.notify("view", "lifecycle.hidden")),
    button("Show", () => host.notify("view", "lifecycle.shown")),
    button("Save state", async () =>
      log(`saveState → ${JSON.stringify(await host.request("view", "lifecycle.saveState"))}`),
    ),
    button("Reload view", () => {
      frame.src = config.viewUrl;
    }),
  ]);

  const permissions = el(
    "div",
    { class: "chips" },
    config.manifest.permissions.length > 0
      ? config.manifest.permissions.map((p) => el("span", { class: "chip", text: p }))
      : [el("span", { class: "chip none", text: "no permissions declared" })],
  );
  root.append(
    el("header", {}, [
      el("strong", { text: config.manifest.name }),
      el("span", {
        class: "muted",
        text: ` ${config.manifest.id} ${config.manifest.version} · fake host`,
      }),
      ...(sandboxChip ? [sandboxChip] : []),
      sidecarStatus,
    ]),
    el("main", {}, [
      frame,
      el("aside", {}, [
        el("h2", { text: "Permissions" }),
        permissions,
        el("h2", { text: "Host" }),
        toolbar,
        el("h2", { text: "Calls" }),
        calls,
        el("h2", { text: "State" }),
        state,
        el("h2", { text: "Host log" }),
        hostEvents,
      ]),
    ]),
  );

  let seen = -1;
  const render = () => {
    const signature = host.calls.length + host.notifications.length + hostLog.length;
    if (signature === seen) return;
    seen = signature;
    calls.replaceChildren(
      ...host.calls
        .slice(-60)
        .reverse()
        .map((call) =>
          el("li", {
            class: call.outcome,
            text: `${call.endpoint} · ${call.method}${call.code !== undefined ? ` · ${call.code}` : ""}`,
          }),
        ),
    );
    state.textContent = JSON.stringify(
      {
        notifications: host.notifications,
        badge: host.badge,
        statusItems: [...host.statusItems.values()],
        commands: [...host.commands.keys()],
        jobs: [...host.jobs.values()],
        fullScreen: host.fullScreen,
        layout: host.layoutChanges.at(-1)?.layoutId ?? config.manifest.layouts?.[0]?.id,
        revealed: host.revealed,
        clipboard: host.clipboardText,
      },
      null,
      2,
    );
    hostEvents.replaceChildren(...hostLog.map((line) => el("li", { text: line })));
  };
  setInterval(render, 200);

  // The view: bridge the frame and load it. The host starts it once the frame has loaded, the
  // way it starts a sidecar; a frame that never loads is logged, not waited for.
  bridge(host, "view", frameTransport(frame));
  frame.addEventListener("load", () => {
    host
      .start("view")
      .then(async () => {
        log("view initialized");
        if (!config.open) return;
        const opener = config.manifest.openers?.[0];
        const { handled } = await host.openUris([config.open], {
          openerId: opener?.id ?? "default",
          ...(opener?.view ? { viewId: opener.view } : {}),
        });
        log(`openers.handle ${config.open}: ${handled ? "handled" : "not handled"}`);
      })
      .catch((error: unknown) =>
        log(
          `view didn't answer initialize: ${error instanceof Error ? error.message : String(error)}`,
        ),
      );
  });
  frame.src = config.viewUrl;

  if (config.sidecarUrl) {
    const socket = new WebSocket(config.sidecarUrl);
    socket.addEventListener("open", () => {
      bridge(host, "sidecar", socketTransport(socket));
      host
        .start("sidecar")
        .then(() => {
          sidecarStatus.textContent = "sidecar: running";
          log("sidecar initialized");
        })
        .catch((error: unknown) => {
          const detail =
            error instanceof RpcError && error.code === ErrorCode.InternalError
              ? "closed"
              : String(error);
          sidecarStatus.textContent = `sidecar: ${detail}`;
        });
    });
    socket.addEventListener("close", () => {
      host.detach("sidecar");
      sidecarStatus.textContent = "sidecar: stopped";
      log("sidecar stopped");
    });
    window.addEventListener("pagehide", () => {
      void host.stop("sidecar");
    });
  }
  return host;
}
