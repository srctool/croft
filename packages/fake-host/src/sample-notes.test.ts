// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import assert from "node:assert/strict";
import { type ChildProcess, spawn } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { stdioTransport } from "@srctool/sprout";
import { bridge } from "./bridge.js";
import { type Endpoint, FakeHost, type FakeManifest } from "./host.js";

const sprout = resolve(dirname(fileURLToPath(import.meta.url)), "../../../sprouts/sample-notes");

function fixtures(): Record<string, string> {
  const root = join(sprout, "dev/project");
  const out: Record<string, string> = {};
  const walk = (dir: string) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const path = join(dir, entry.name);
      if (entry.isDirectory()) walk(path);
      // Project paths use "/" on every OS; a Windows path has "\\".
      else out[relative(root, path).split(sep).join("/")] = readFileSync(path, "utf8");
    }
  };
  walk(root);
  return out;
}

const manifest: FakeManifest = {
  id: "srctool.sample-notes",
  name: "Notes",
  version: "0.0.0",
  permissions: ["fs.read", "fs.write"],
  views: [{ id: "list", entry: "views/index.html" }],
  sidecar: true,
};

test("US-7 sample-notes' Node sidecar runs against the fake host and counts the notes for the view", async () => {
  const host = new FakeHost({ manifest, files: fixtures() });
  const events: Array<{ topic: string; payload: unknown }> = [];
  const view: Endpoint = {
    request: async () => null,
    notify: (method, params) => {
      if (method === "events.event") events.push(params as { topic: string; payload: unknown });
    },
  };
  host.attach("view", view);
  await host.call({ endpoint: "view" }, "events.subscribe", {
    topic: "srctool.sample-notes.count",
  });

  const child: ChildProcess = spawn(process.execPath, ["sidecar.mjs"], {
    cwd: sprout,
    stdio: ["pipe", "pipe", "inherit"],
  });
  const exited = new Promise<number | null>((done) => child.on("exit", (code) => done(code)));
  if (!child.stdout || !child.stdin) throw new Error("no stdio");
  bridge(host, "sidecar", stdioTransport(child.stdout, child.stdin));

  assert.deepEqual(await host.start("sidecar"), { capabilities: { notes: true } });
  const counts = () =>
    events.filter((event) => event.topic === "srctool.sample-notes.count").map((e) => e.payload);
  await until(() => counts().length === 1);
  assert.deepEqual(counts(), [{ count: 2 }]);

  // The view saves a new note and says so; the sidecar counts again.
  await host.call({ endpoint: "view" }, "fs.write", {
    uri: "croft://local/demo/notes/third.md",
    content: "# Third",
  });
  await host.call({ endpoint: "view" }, "events.publish", {
    topic: "srctool.sample-notes.changed",
    payload: {},
  });
  await until(() => counts().length === 2);
  assert.deepEqual(counts().at(-1), { count: 3 });

  // The host asks the sidecar directly, as it does for sidecar methods.
  assert.deepEqual(await host.request("sidecar", "notes.count"), { count: 3 });

  await host.stop("sidecar");
  assert.equal(await exited, 0);
  // Nothing the sidecar asked for was denied: it declared what it needs.
  assert.deepEqual(
    host.calls.filter((call) => call.outcome !== "ok"),
    [],
  );
});

async function until(condition: () => boolean, timeoutMs = 5000): Promise<void> {
  const start = Date.now();
  while (!condition()) {
    if (Date.now() - start > timeoutMs) throw new Error("timed out waiting");
    await new Promise((done) => setTimeout(done, 10));
  }
}
