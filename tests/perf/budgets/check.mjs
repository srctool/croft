#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

// Judges a results file: a budget fails when the value is over it by more than 10%
// (Development › CI). Prints a table, writes it to the job summary, exits 1 on a failure.

import { appendFileSync, readFileSync } from "node:fs";

const TOLERANCE = 1.1;
const file = process.argv[2] ?? "perf-results.jsonl";
const results = readFileSync(file, "utf8")
  .split("\n")
  .filter((line) => line.trim())
  .map((line) => JSON.parse(line.replace(/^perf /, "")));

const rows = [];
let failed = false;
for (const r of results) {
  let verdict;
  if (r.notMeasured) verdict = `not measured: ${r.notMeasured}`;
  else if (r.informational) {
    // Visible, not silent: the reader sees what the verdict would have been.
    const would = r.value <= r.budget ? "within budget" : "over budget";
    verdict = `informational, not judged (${would})${r.note ? `: ${r.note}` : ""}`;
  }
  else if (r.value <= r.budget) verdict = "ok";
  else if (r.value <= r.budget * TOLERANCE) verdict = "over budget, within 10%";
  else {
    verdict = "FAIL";
    failed = true;
  }
  rows.push(
    `| ${r.name} | ${r.where} | ${r.value ?? ""} ${r.value === undefined ? "" : r.unit} | ${r.budget} ${r.unit} | ${verdict} |`,
  );
}
const table = ["| Budget | Where | Measured | Budget | Result |", "|---|---|---|---|---|", ...rows].join("\n");
console.log(table);
if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${table}\n`);
process.exit(failed ? 1 : 0);
