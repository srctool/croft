// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** What the suite needs from a host of the plugin API. The fake host and the real one are two. */

/** The world a case runs in: one sprout, one open project. */
export interface Fixture {
  /** The flat permission names the sprout declares, such as `fs.read`. */
  permissions: string[];
  project: { id: string; name: string };
  /** Path inside the project to text content. */
  files: Record<string, string>;
}

/** Which half of the sprout calls: its view, or its sidecar. */
export type Endpoint = "view" | "sidecar";

/** A notification the host sent to the sprout. */
export interface Received {
  method: string;
  params: unknown;
}

export interface Host {
  /** Calls as the sprout's view, or as its sidecar. Rejects with `{ code, data: { code } }` as JSON-RPC does. */
  call(method: string, params?: unknown, endpoint?: Endpoint): Promise<unknown>;
  /** What the host sent the sprout since the last time this was asked. */
  received(): Promise<Received[]>;
  close(): Promise<void>;
}

export type OpenHost = (fixture: Fixture) => Promise<Host>;
