// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { RpcPeer, type Transport } from "./rpc.js";
import { windowTransport } from "./transports.js";

/**
 * Connects a sprout view to the plugin API through the shell bridge (`postMessage`).
 * With no argument it uses the frame's parent window.
 *
 * ```ts
 * const croft = connectView();
 * const { projects } = await croft.request("projects.list");
 * ```
 */
export function connectView(transport: Transport = windowTransport()): RpcPeer {
  return new RpcPeer(transport);
}
