// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

// Puts the view side of `@srctool/sprout` inside a sample sprout: a sprout carries its own
// dependencies, and a view can only load its own files. Run from the sprout's folder.
import { copyFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const dist = join(dirname(fileURLToPath(import.meta.url)), "../packages/sprout/dist");
const into = join(process.cwd(), "views/sdk");
mkdirSync(into, { recursive: true });
for (const file of ["view.js", "rpc.js", "transports.js", "framing.js"]) {
  copyFileSync(join(dist, file), join(into, file));
}
