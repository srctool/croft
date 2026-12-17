// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The place of every namespace in the suite. A namespace with `pending` still has methods
 * without cases, and names the L2 task that adds them.
 */

import { fs } from "./cases/fs.js";
import { projects } from "./cases/projects.js";
import type { Case } from "./suite.js";

export interface Namespace {
  cases: Case[];
  pending?: string;
}

const pending = (task: string): Namespace => ({ cases: [], pending: task });

export const NAMESPACES: Record<string, Namespace> = {
  clipboard: pending("L2-4e"),
  commands: pending("L2-4b"),
  companions: pending("L2-10"),
  events: pending("L2-4b"),
  fs: { cases: fs, pending: "L2-4c" },
  http: pending("L2-4d"),
  integrations: pending("L2-10"),
  jobs: pending("L2-4b"),
  lifecycle: pending("L2-4b"),
  mcp: pending("L2-7"),
  openers: pending("L2-5"),
  process: pending("L2-4d"),
  projects: { cases: projects, pending: "L2-4b" },
  protocol: pending("L2-2"),
  providers: pending("L2-6"),
  secrets: pending("L2-4d"),
  settings: pending("L2-4b"),
  sidecar: pending("L2-2"),
  storage: pending("L2-4b"),
  streams: pending("L2-4c"),
  switchers: pending("L2-8"),
  terminal: pending("L2-4d"),
  tools: pending("L2-4b"),
  ui: pending("L2-4e"),
  workbench: pending("L2-12"),
};
