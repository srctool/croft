// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

// The Notes sidecar: counts the notes and tells the view through an event. It asks the host
// for files (`fs.list`) like the view does. Log to stderr: stdout carries the protocol.
import { createSidecar } from "@srctool/sprout/node";

const sidecar = createSidecar({ capabilities: { notes: true } });
const { peer } = sidecar;
const topic = "srctool.sample-notes";

async function count() {
  const { project } = await peer.request("projects.active");
  const { entries } = await peer.request("fs.list", { uri: `croft://local/${project.id}/notes` });
  return entries.filter((entry) => entry.kind === "file" && entry.name.endsWith(".md")).length;
}

async function publishCount() {
  const total = await count();
  await peer.request("events.publish", { topic: `${topic}.count`, payload: { count: total } });
  return total;
}

peer.handle("notes.count", async () => ({ count: await count() }));

peer.onNotification("initialized", async () => {
  await peer.request("events.subscribe", { topic: `${topic}.changed` });
  await publishCount();
});
peer.onNotification("events.event", async ({ topic: name }) => {
  if (name === `${topic}.changed`) await publishCount();
});

process.exit(await sidecar.exit);
