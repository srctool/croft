// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** What the suite needs from a host of the plugin API. The fake host is one; the app is next. */

/** The world a case runs in: one sprout view, one open project. */
export interface Fixture {
  /** The flat permission names the sprout declares, such as `fs.read`. */
  permissions: string[];
  project: { id: string; name: string };
  /** Path inside the project to text content. */
  files: Record<string, string>;
}

export interface Host {
  /** Calls as the sprout's view. Rejects with `{ code, data: { code } }` as JSON-RPC does. */
  call(method: string, params?: unknown): Promise<unknown>;
  close(): Promise<void>;
}

export type OpenHost = (fixture: Fixture) => Promise<Host>;
