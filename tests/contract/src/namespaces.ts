// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The place of every namespace in the suite. A namespace with `pending` still has methods
 * without cases, and names the L2 task that adds them.
 */

import { fs } from "./cases/fs.js";
import { commands, events, jobs, lifecycle, settings, storage, tools } from "./cases/in-host.js";
import { projects } from "./cases/projects.js";
import type { Case } from "./suite.js";

export interface Namespace {
  cases: Case[];
  pending?: string;
}

const pending = (task: string): Namespace => ({ cases: [], pending: task });

export const NAMESPACES: Record<string, Namespace> = {
  clipboard: pending("L2-4e"),
  commands: { cases: commands },
  companions: pending("L2-10"),
  events: { cases: events },
  fs: { cases: fs, pending: "L2-4c" },
  http: pending("L2-4d"),
  integrations: pending("L2-10"),
  jobs: { cases: jobs },
  lifecycle: { cases: lifecycle },
  mcp: pending("L2-7"),
  openers: pending("L2-5"),
  process: pending("L2-4d"),
  projects: { cases: projects },
  protocol: pending("L2-2"),
  providers: pending("L2-6"),
  secrets: pending("L2-4d"),
  settings: { cases: settings },
  sidecar: pending("L2-2"),
  storage: { cases: storage },
  streams: pending("L2-4c"),
  switchers: pending("L2-8"),
  terminal: pending("L2-4d"),
  tools: { cases: tools },
  ui: pending("L2-4e"),
  workbench: pending("L2-12"),
};
