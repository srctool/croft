// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The real host, as the suite sees it: `croft-core`'s plugin API behind the `contract_host`
 * example, which reads one JSON request per line and answers one per line. The example runs it
 * two ways: the API on its own (the app's), and inside the headless host (`croft serve --headless`).
 */

import { spawn, spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import type { Endpoint, Fixture, Host, OpenHost, Received } from "./host.js";

const root = fileURLToPath(new URL("../../../", import.meta.url));
const binary = fileURLToPath(
  new URL(
    `../../../target/debug/examples/contract_host${process.platform === "win32" ? ".exe" : ""}`,
    import.meta.url,
  ),
);

let built: string | undefined;

/** Builds the host once, unless `CROFT_CONTRACT_HOST` names one already built. */
function executable(): string {
  const given = process.env.CROFT_CONTRACT_HOST;
  if (given) return given;
  built ??= build();
  return built;
}

function build(): string {
  const result = spawnSync(
    "cargo",
    ["build", "--quiet", "-p", "croft-core", "--example", "contract_host"],
    {
      cwd: root,
      stdio: ["ignore", "inherit", "inherit"],
    },
  );
  if (result.status !== 0 || !existsSync(binary)) {
    throw new Error("the real host (croft-core's contract_host example) did not build");
  }
  return binary;
}

interface Reply {
  id: number;
  result?: unknown;
  error?: { code: number; message: string; data?: { code: string } };
}

/** `app` is `croft-core`'s API alone; `headless` is the same API behind `croft serve --headless`'s host. */
function opener(mode: "app" | "headless"): OpenHost {
  return (fixture) => open(fixture, mode);
}

export const openReal: OpenHost = opener("app");
export const openHeadless: OpenHost = opener("headless");

const open = async (fixture: Fixture, mode: "app" | "headless"): Promise<Host> => {
  const child = spawn(executable(), [JSON.stringify(fixture), mode], {
    stdio: ["pipe", "pipe", "inherit"],
  });
  const waiting = new Map<number, (reply: Reply) => void>();
  createInterface({ input: child.stdout }).on("line", (line) => {
    const reply = JSON.parse(line) as Reply;
    waiting.get(reply.id)?.(reply);
    waiting.delete(reply.id);
  });
  let next = 0;
  const ask = (request: Record<string, unknown>): Promise<Reply> =>
    new Promise((resolve, reject) => {
      const id = ++next;
      waiting.set(id, resolve);
      child.once("error", reject);
      child.stdin.write(`${JSON.stringify({ id, ...request })}\n`);
    });
  const host: Host = {
    async call(method: string, params?: unknown, endpoint: Endpoint = "view") {
      const reply = await ask({ method, params: params ?? null, endpoint });
      if (reply.error) throw reply.error;
      return reply.result;
    },
    async received() {
      return ((await ask({ received: true })).result ?? []) as Received[];
    },
    async close() {
      child.stdin.end();
      await new Promise((resolve) => child.once("exit", resolve));
    },
  };
  return host;
};
