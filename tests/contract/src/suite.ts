// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Runs every case against one host. A call that succeeds is checked against the schemas, both
 * ways; a call that fails must carry the code the contract gives that failure.
 */

import assert from "node:assert/strict";
import { test } from "node:test";
import type { Fixture, OpenHost } from "./host.js";
import { NAMESPACES } from "./namespaces.js";
import { check } from "./schemas.js";

export interface Context {
  project: Fixture["project"];
  uri(path: string): string;
  call<T = unknown>(method: string, params?: unknown): Promise<T>;
  fails(method: string, params: unknown, code: number): Promise<void>;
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
          await item.run({
            project: PROJECT,
            uri: (path) => `croft://local/${PROJECT.id}/${path}`,
            async call<T>(method: string, params?: unknown): Promise<T> {
              check(method, "params", params ?? {});
              const result = await host.call(method, params);
              check(method, "result", result);
              return result as T;
            },
            async fails(method, params, code) {
              await assert.rejects(host.call(method, params), (error: unknown) => {
                const rpc = error as { code?: unknown; data?: { code?: unknown } };
                assert.equal(rpc.code, code, `${method}: ${String(error)}`);
                assert.match(String(rpc.data?.code), /^croft-/);
                return true;
              });
            },
          });
        } finally {
          await host.close();
        }
      });
    }
  }
}
