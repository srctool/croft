// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The place of every namespace in the suite. A namespace with `pending` still has methods
 * without cases, and names the L2 task that adds them.
 */

import { companions } from "./cases/companions.js";
import { fields, parts } from "./cases/fields.js";
import { fs } from "./cases/fs.js";
import { commands, events, jobs, lifecycle, settings, storage, tools } from "./cases/in-host.js";
import { projects } from "./cases/projects.js";
import { secrets } from "./cases/secrets.js";
import { clipboard, ui } from "./cases/ui.js";
import type { Case } from "./suite.js";

export interface Namespace {
  cases: Case[];
  pending?: string;
}

const pending = (task: string): Namespace => ({ cases: [], pending: task });

export const NAMESPACES: Record<string, Namespace> = {
  clipboard: { cases: clipboard },
  commands: { cases: commands },
  companions: { cases: companions },
  events: { cases: events },
  fields: { cases: fields },
  fs: { cases: fs, pending: "L2-4c" },
  http: pending(
    "L2-4d: needs a server both hosts reach; real host in crates/croft-core/tests/system.rs",
  ),
  integrations: pending("L2-10"),
  jobs: { cases: jobs },
  lifecycle: { cases: lifecycle },
  mcp: pending("L2-7"),
  openers: pending(
    "L2-5: needs a second sprout that opens the resource on both hosts; real host in crates/croft-core/tests/openers.rs",
  ),
  process: pending(
    "L2-4d: needs a program both hosts run; real host in crates/croft-core/tests/system.rs",
  ),
  parts: { cases: parts },
  projects: { cases: projects },
  protocol: pending("L2-2"),
  providers: pending(
    "L2-6: needs two sprouts with interfaces on both hosts; real host in crates/croft-core/tests/providers.rs",
  ),
  secrets: { cases: secrets },
  settings: { cases: settings },
  sidecar: pending("L2-2"),
  storage: { cases: storage },
  streams: pending("L2-4c"),
  switchers: pending(
    "L2-8: needs a manifest with a switcher on both hosts; real host in crates/croft-core/tests/switchers.rs",
  ),
  terminal: pending("L2-4d: needs a PTY; real host in crates/croft-core/tests/system.rs"),
  tools: { cases: tools },
  ui: {
    cases: ui,
    pending:
      "L2-4e: pick, input, confirm, full screen and the menu need a person; real host in crates/croft-core/tests/ui.rs",
  },
  workbench: pending(
    "L2-12: needs a manifest with layouts on both hosts; real host in crates/croft-core/tests/workbench.rs",
  ),
};
