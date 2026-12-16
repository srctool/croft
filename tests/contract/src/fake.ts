// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { FakeHost } from "@srctool/fake-host";
import type { OpenHost } from "./host.js";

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
  return {
    call: (method, params) => host.call({ endpoint: "view" }, method, params),
    close: async () => {},
  };
};
