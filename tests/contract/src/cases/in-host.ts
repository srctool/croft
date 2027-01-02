// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The namespaces the host answers by itself (L2-4b): the same cases run on every host. */

import assert from "node:assert/strict";
import type { Case } from "../suite.js";

const ID = "test.contract";

export const commands: Case[] = [
  {
    name: "FR-40 a command id is owner.area.verb",
    async run({ call, fails }) {
      assert.equal(await call("commands.register", { id: `${ID}.open`, title: "Open" }), null);
      await fails("commands.register", { id: "nodots", title: "Open" }, -32602);
    },
  },
  {
    name: "FR-69 a sprout checks the menu item of its own command",
    async run({ call, fails }) {
      await call("commands.register", { id: `${ID}.view.grid`, title: "Grid" });
      assert.equal(
        await call("commands.setChecked", { id: `${ID}.view.grid`, checked: true }),
        null,
      );
      assert.equal(
        await call("commands.setChecked", { id: `${ID}.view.grid`, checked: false }),
        null,
      );
      await fails("commands.setChecked", { id: `${ID}.view.grid` }, -32602);
    },
  },
  {
    name: "FR-40 a command nobody has is not found",
    async run({ fails }) {
      await fails("commands.execute", { id: `${ID}.nope` }, -32002);
    },
  },
];

export const events: Case[] = [
  {
    name: "FR-40 a sprout publishes under its own id and hears what it listens to",
    async run({ call, received }) {
      await call("events.subscribe", { topic: `${ID}.ping` });
      await call("events.publish", { topic: `${ID}.ping`, payload: { n: 1 } });
      assert.deepEqual(await received(), [
        { method: "events.event", params: { topic: `${ID}.ping`, payload: { n: 1 } } },
      ]);
      await call("events.unsubscribe", { topic: `${ID}.ping` });
      await call("events.publish", { topic: `${ID}.ping`, payload: null });
      assert.deepEqual(await received(), []);
    },
  },
  {
    name: "FR-41 a sprout can't speak for the host or for another sprout",
    async run({ fails }) {
      await fails("events.publish", { topic: "theme.changed", payload: { tokens: {} } }, -32000);
      await fails("events.publish", { topic: "other.sprout.ping", payload: 1 }, -32000);
    },
  },
  {
    // The convention: a topic is `<full sprout id>.<name>`. A short name that leaves the id's first
    // part out (`sample.ping` for `test.sample`) is another sprout's namespace, so it is refused.
    name: "FR-40 a topic starts with the sprout's full id, not a short name of it",
    async run({ fails }) {
      const short = ID.split(".").slice(1).join(".");
      await fails("events.publish", { topic: `${short}.ping`, payload: 1 }, -32000);
      await fails("events.publish", { topic: ID, payload: 1 }, -32000);
    },
  },
  {
    name: "FR-40 a topic is letters, digits and . - _, at most 128 characters",
    async run({ fails }) {
      const bad = [`${ID}.has space`, `${ID}.slash/x`, `${ID}.${"a".repeat(130)}`, ""];
      for (const topic of bad) {
        await fails("events.subscribe", { topic }, -32602);
        await fails("events.publish", { topic, payload: 1 }, -32602);
      }
    },
  },
];

export const settings: Case[] = [
  {
    name: "FR-40 a setting nobody set is null, and a bad name is refused",
    async run({ call, fails }) {
      assert.deepEqual(await call("settings.get", { key: "view.size" }), { value: null });
      await fails("settings.get", { key: "../x" }, -32602);
    },
  },
];

export const storage: Case[] = [
  {
    name: "FR-80 a view is given no path, its sidecar is",
    async run({ callAs, failsAs }) {
      await failsAs("view", "storage.path", {}, -32000);
      await failsAs("view", "storage.cachePath", {}, -32000);
      const data = await callAs<{ path: string }>("sidecar", "storage.path");
      const cache = await callAs<{ path: string }>("sidecar", "storage.cachePath");
      assert.ok(data.path.length > 0 && cache.path.length > 0);
      assert.notEqual(data.path, cache.path);
    },
  },
  {
    name: "FR-40 usage counts bytes, and a view may ask for it",
    async run({ call }) {
      assert.deepEqual(await call("storage.usage"), { dataBytes: 0, cacheBytes: 0 });
    },
  },
];

export const tools: Case[] = [
  {
    name: "FR-40 a tool that isn't in the tool cache is not available",
    async run({ failsAs }) {
      await failsAs("sidecar", "tools.ensure", { toolId: "ffmpeg", version: "7" }, -32004);
      await failsAs("view", "tools.ensure", { toolId: "ffmpeg", version: "7" }, -32004);
    },
  },
];

export const jobs: Case[] = [
  {
    name: "FR-40 a job is started, updated and finished by its own token",
    async run({ call, fails }) {
      const { token } = await call<{ token: string }>("jobs.start", { title: "Index" });
      assert.equal(await call("jobs.update", { token, fraction: 0.5, message: "half" }), null);
      await fails("jobs.update", { token, fraction: 2 }, -32602);
      assert.equal(await call("jobs.finish", { token }), null);
      await fails("jobs.update", { token }, -32002);
      await fails("jobs.finish", { token: "nobody" }, -32002);
    },
  },
];

export const lifecycle: Case[] = [
  {
    name: "FR-40 a sprout can't call the host's half of a notification",
    async run({ fails }) {
      await fails("lifecycle.saveState", {}, -32601);
      await fails("jobs.cancel", { token: "t" }, -32601);
      await fails("settings.changed", { key: "k", value: 1 }, -32601);
    },
  },
];
