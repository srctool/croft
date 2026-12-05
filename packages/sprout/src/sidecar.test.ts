// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { dirname, resolve } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { RpcPeer } from "./rpc.js";
import { stdioTransport } from "./transports.js";

const sidecarPath = resolve(dirname(fileURLToPath(import.meta.url)), "testing/sample-sidecar.js");

test("US-7 a sample Node sidecar answers initialize over stdio and exits cleanly", async () => {
  const child = spawn(process.execPath, [sidecarPath], { stdio: ["pipe", "pipe", "inherit"] });
  const exited = new Promise<number | null>((resolve) => child.on("exit", (code) => resolve(code)));
  const host = new RpcPeer(stdioTransport(child.stdout, child.stdin));

  // The sidecar asks for a file; the host answers.
  host.handle("fs.read", (params) => ({
    content: `read ${params.uri}`,
    encoding: "utf8" as const,
  }));

  const init = await host.request("initialize", {
    apiVersion: "0.1.0",
    sprout: { id: "srctool.sample-notes", version: "0.1.0" },
    field: { id: "software" },
    device: { id: "local" },
    locale: "id-ID",
    theme: {},
  });
  assert.deepEqual(init, { capabilities: { notes: true } });
  host.notify("initialized");

  assert.deepEqual(await host.request("notes.count"), { count: 3 });
  assert.deepEqual(await host.request("notes.echoLocale"), { locale: "id-ID" });
  assert.deepEqual(await host.request("notes.read", { uri: "croft://local/p/note.md" }), {
    content: "read croft://local/p/note.md",
    encoding: "utf8",
  });

  assert.equal(await host.request("shutdown"), null);
  host.notify("exit");
  assert.equal(await exited, 0);
});

test("FR-26 a Node sidecar whose host closes stdin without shutdown exits with code 1", async () => {
  const child = spawn(process.execPath, [sidecarPath], { stdio: ["pipe", "pipe", "inherit"] });
  const exited = new Promise<number | null>((resolve) => child.on("exit", (code) => resolve(code)));
  child.stdin.end();
  assert.equal(await exited, 1);
});
