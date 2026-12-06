// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { RpcPeer, type Transport } from "@srctool/sprout";
import type { Endpoint, FakeHost } from "./host.js";

/** Joins one half's transport to the host: its calls go to `host.call`, tagged with `name`. */
export function bridge(host: FakeHost, name: "view" | "sidecar", transport: Transport): RpcPeer {
  const peer = new RpcPeer(transport);
  peer.fallback((method, params) => host.call({ endpoint: name }, method, params));
  const endpoint: Endpoint = {
    request: (method, params) => peer.request(method, params),
    notify: (method, params) => peer.notify(method, params),
  };
  host.attach(name, endpoint);
  return peer;
}
