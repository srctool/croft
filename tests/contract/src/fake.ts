// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { FakeHost } from "@srctool/fake-host";
import type { Endpoint, OpenHost, Received } from "./host.js";

export const openFake: OpenHost = async ({ permissions, project, files }) => {
  const host = new FakeHost({
    manifest: {
      id: "test.contract",
      name: "Contract",
      version: "1.0.0",
      permissions,
      views: [{ id: "main", entry: "index.html" }],
      sidecar: false,
    },
    project,
    files,
  });
  // What the host sends the view and the sidecar, the way the real host's delivery list does.
  const got: Received[] = [];
  for (const name of ["view", "sidecar"]) {
    host.attach(name, {
      request: () => Promise.reject(new Error("the contract suite has no view to ask")),
      notify: (method, params) => {
        got.push({ method, params });
      },
    });
  }
  return {
    call: (method, params, endpoint: Endpoint = "view") => host.call({ endpoint }, method, params),
    received: async () => got.splice(0),
    close: async () => {},
  };
};
