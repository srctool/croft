// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

// Builds the Clock's sidecar for this computer and puts it where `sprout.toml` looks for it.
// Kept out of `pnpm build`, which needs no Rust.
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "../..");
const run = (command, args) => execFileSync(command, args, { cwd: root, encoding: "utf8" });

execFileSync("cargo", ["build", "--release", "-p", "sample-clock-sidecar"], {
  cwd: root,
  stdio: "inherit",
});
const target = /^host: (.+)$/m.exec(run("rustc", ["-vV"]))[1];
const built = JSON.parse(run("cargo", ["metadata", "--no-deps", "--format-version=1"]));
const name = `sample-clock-sidecar${process.platform === "win32" ? ".exe" : ""}`;
const into = join(here, "sidecar", target);
mkdirSync(into, { recursive: true });
copyFileSync(join(built.target_directory, "release", name), join(into, name));
