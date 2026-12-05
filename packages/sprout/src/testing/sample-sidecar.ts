// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * A sample Node sidecar for the SDK's tests and as a template. It serves `notes.count`
 * and `notes.read` (which calls the host's `fs.read`), then exits with the protocol's code.
 */

import { createSidecar } from "../sidecar.js";

const sidecar = createSidecar({ capabilities: { notes: true } });

sidecar.peer.handle("notes.count", () => ({ count: 3 }));
sidecar.peer.handle("notes.echoLocale", () => ({ locale: sidecar.initialize?.locale ?? null }));
sidecar.peer.handle("notes.read", async (params) => {
  const { uri } = params as { uri: string };
  return await sidecar.peer.request("fs.read", { uri });
});

process.exit(await sidecar.exit);
