#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

// NFR-1, NFR-2 and NFR-4 on the built app. NFR-3 is `packages/shell/e2e/perf.spec.ts`.
//
//   node tests/perf/budgets/run.mjs --app target/release/croft --bundle target/release/bundle \
//        --out results.jsonl
//
// One JSON line per result: { name, where, unit, budget, value, ... }; `check.mjs` judges them.

import { spawn } from "node:child_process";
import { appendFileSync, mkdtempSync, readdirSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { MB, median, osName, privateMemory, round, webkitPids } from "./lib.mjs";

const { values: args } = parseArgs({
  options: {
    app: { type: "string" },
    bundle: { type: "string" },
    out: { type: "string", default: "perf-results.jsonl" },
    runs: { type: "string", default: "7" },
    // A sprout with a view and a Rust sidecar, built for this computer (`build:helper`).
    sample: { type: "string", default: "sprouts/sample-clock" },
  },
});
if (!args.app) {
  console.error("usage: run.mjs --app <croft binary> [--bundle <dir>] [--out file] [--runs n]");
  process.exit(2);
}
const app = resolve(args.app);
const runs = Number(args.runs);
const where = osName();

const emit = (result) => {
  const line = JSON.stringify({ where, ...result });
  console.log(`perf ${line}`);
  appendFileSync(args.out, `${line}\n`);
};

/** Starts the app with a throwaway home; resolves once the shell says it is ready. */
function launch(extraEnv = {}, marker = "croft: shell-ready") {
  const home = mkdtempSync(join(tmpdir(), "croft-perf-"));
  const started = performance.now();
  const child = spawn(app, [], {
    env: { ...process.env, CROFT_HOME: home, ...extraEnv },
    stdio: ["ignore", "pipe", "inherit"],
  });
  const ready = new Promise((ok, fail) => {
    let text = "";
    child.stdout.on("data", (chunk) => {
      text += chunk;
      if (text.includes(marker)) ok(performance.now() - started);
    });
    child.on("exit", (code) => fail(new Error(`croft exited early (${code})`)));
    setTimeout(() => fail(new Error("croft didn't become ready in 60 s")), 60_000);
  });
  const stop = () => {
    child.removeAllListeners("exit");
    child.kill();
    try {
      rmSync(home, { recursive: true, force: true });
    } catch {}
  };
  return { child, ready, stop };
}

// ---- NFR-1: installer size ----------------------------------------------------------------

function walk(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) =>
    entry.isDirectory() ? walk(join(dir, entry.name)) : [join(dir, entry.name)],
  );
}

if (args.bundle) {
  const installers = walk(resolve(args.bundle)).filter((f) =>
    /\.(dmg|msi|deb|rpm|AppImage)$|-setup\.exe$/.test(f),
  );
  // The installer a person downloads: .dmg, the NSIS setup, .deb. The others are reported.
  const primary = { macOS: /\.dmg$/, Windows: /-setup\.exe$/, Linux: /\.deb$/ }[where];
  for (const file of installers) {
    const mb = round(statSync(file).size / MB, 2);
    const isPrimary = primary.test(file);
    emit({
      name: "NFR-1 installer size",
      unit: "MB",
      budget: 20,
      value: mb,
      file: file.split(/[\\/]/).pop(),
      ...(isPrimary ? {} : { informational: true }),
    });
  }
  if (!installers.length) console.error("perf: no installer found under", args.bundle);
}

// ---- NFR-2: cold start to the welcome tab --------------------------------------------------

{
  const times = [];
  for (let i = 0; i < runs; i++) {
    const run = launch({ CROFT_SMOKE: "1" });
    try {
      times.push(await run.ready);
    } finally {
      run.stop();
    }
  }
  emit({
    name: "NFR-2 cold start to the welcome tab",
    unit: "ms",
    budget: 1000,
    // macOS CI is informational (user ruling on #107): its shared runners are loaded for whole
    // runs (817 ms in one, 2.4 s in the next), so the gate is a real-hardware measurement noted in
    // plans/L1-18-budgets.md. The result is still reported, and check.mjs prints it as such.
    ...(where === "macOS" ? { informational: true, note: "macOS CI runner: reported, not judged" } : {}),
    // Judged on the best launch (user ruling on #107): shared CI runners stall for whole runs, and
    // the median and every sample are reported so a real regression still shows.
    value: round(Math.min(...times)),
    median: round(median(times)),
    first: round(times[0]),
    samples: times.map((t) => round(t)),
  });
}

// ---- NFR-4: memory with no sprouts ---------------------------------------------------------

let baselineMb;
{
  const before = webkitPids();
  const run = launch();
  try {
    await run.ready;
    // Let the webview finish what it does after the first paint.
    await new Promise((ok) => setTimeout(ok, 5000));
    const { totalMb, processes } = privateMemory(run.child.pid, before);
    baselineMb = totalMb;
    emit({
      name: "NFR-4 memory with no sprouts",
      unit: "MB",
      // Linux has its own budget (user ruling on #107): WebKitGTK's web process alone holds ~200 MB
      // private under a virtual display with software rendering. Windows and macOS stay at 150 MB.
      budget: where === "Linux" ? 350 : 150,
      value: round(totalMb),
      processes,
    });
  } finally {
    run.stop();
  }
}

// ---- NFR-4: an extra live view and an idle sidecar -----------------------------------------
// The app starts with the sample sprout enabled and focused (`CROFT_SMOKE_SPROUT`, L2-14b) and
// stays up (`CROFT_SMOKE_HOLD`) once the view's first call has reached the host. The view is the
// total less the empty app and less the sidecar; the sidecar is its own process, idle between
// the view's calls.

{
  const before = webkitPids();
  const run = launch(
    {
      CROFT_SMOKE: "1",
      CROFT_SMOKE_SPROUT: resolve(args.sample),
      CROFT_SMOKE_HOLD: "1",
    },
    "croft: view-ready",
  );
  try {
    await run.ready;
    await new Promise((ok) => setTimeout(ok, 5000));
    const { totalMb, processes } = privateMemory(run.child.pid, before);
    const sidecar = processes.find((p) => /sample-clock-sidecar/.test(p.name));
    if (sidecar) {
      emit({
        name: "NFR-4 idle Rust sidecar",
        unit: "MB",
        budget: 20,
        value: round(sidecar.mb),
      });
    } else {
      emit({
        name: "NFR-4 idle Rust sidecar",
        unit: "MB",
        budget: 20,
        notMeasured: "the sample's sidecar wasn't running (run `pnpm --filter ./sprouts/sample-clock build:helper`)",
        processes,
      });
    }
    emit({
      name: "NFR-4 each extra live view",
      unit: "MB",
      budget: 50,
      value: round(totalMb - baselineMb - (sidecar?.mb ?? 0)),
      withView: round(totalMb),
      baseline: baselineMb,
      processes,
    });
  } finally {
    run.stop();
  }
}
