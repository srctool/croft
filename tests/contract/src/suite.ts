// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Runs every case against one host. A call that succeeds is checked against the schemas, both
 * ways; a call that fails must carry the code the contract gives that failure.
 */

import assert from "node:assert/strict";
import { test } from "node:test";
import type { Endpoint, Fixture, OpenHost, Received } from "./host.js";
import { NAMESPACES } from "./namespaces.js";
import { check } from "./schemas.js";

export interface Context {
  project: Fixture["project"];
  uri(path: string): string;
  call<T = unknown>(method: string, params?: unknown): Promise<T>;
  /** The same, from the sprout's view (the default) or from its sidecar. */
  callAs<T = unknown>(endpoint: Endpoint, method: string, params?: unknown): Promise<T>;
  fails(method: string, params: unknown, code: number): Promise<void>;
  failsAs(endpoint: Endpoint, method: string, params: unknown, code: number): Promise<void>;
  /** What the host sent the sprout since the last time this was asked. */
  received(): Promise<Received[]>;
}

export interface Case {
  /** Starts with the requirement it covers, such as `FR-40`. */
  name: string;
  permissions?: string[];
  run(context: Context): Promise<void>;
}

const PROJECT = { id: "p1", name: "Contract" };
const FILES = { "notes/a.md": "# a" };

export function runSuite(hostName: string, open: OpenHost): void {
  for (const [namespace, { cases }] of Object.entries(NAMESPACES)) {
    for (const item of cases) {
      test(`${hostName} › ${namespace} › ${item.name}`, async () => {
        const host = await open({
          permissions: item.permissions ?? [],
          project: PROJECT,
          files: { ...FILES },
        });
        try {
          const callAs = async <T>(endpoint: Endpoint, method: string, params?: unknown) => {
            check(method, "params", params ?? {});
            const result = await host.call(method, params, endpoint);
            check(method, "result", result);
            return result as T;
          };
          const failsAs = async (
            endpoint: Endpoint,
            method: string,
            params: unknown,
            code: number,
          ) => {
            await assert.rejects(host.call(method, params, endpoint), (error: unknown) => {
              const rpc = error as { code?: unknown; data?: { code?: unknown } };
              assert.equal(rpc.code, code, `${method}: ${String(error)}`);
              assert.match(String(rpc.data?.code), /^croft-/);
              return true;
            });
          };
          await item.run({
            project: PROJECT,
            uri: (path) => `croft://local/${PROJECT.id}/${path}`,
            call: <T>(method: string, params?: unknown) => callAs<T>("view", method, params),
            callAs,
            fails: (method, params, code) => failsAs("view", method, params, code),
            failsAs,
            received: () => host.received(),
          });
        } finally {
          await host.close();
        }
      });
    }
  }
}
