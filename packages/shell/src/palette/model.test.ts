// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { readFileSync } from "node:fs";
import { expect, test } from "vitest";
import { HOST_COMMANDS } from "../fake-core/commands.ts";
import { parseQuery, rank, rankFiles } from "./model.ts";

test.each([
  ["", "files", ""],
  ["main", "files", "main"],
  ["> new", "commands", "new"],
  [">", "commands", ""],
  ["@croft", "projects", "croft"],
  ["#soft", "fields", "soft"],
])("FR-10 each prefix lists its kind: %j", (query, kind, term) => {
  expect(parseQuery(query)).toEqual({ kind, term });
});

const FILES = [
  "docs/main-ideas.md",
  "src/domain.rs",
  "src/main.rs",
  "src/map_index.rs",
  "mobile/AppMain.kt",
];

test.each([
  ["main", ["src/main.rs", "docs/main-ideas.md"]],
  ["mi", ["src/map_index.rs", "docs/main-ideas.md"]],
  ["am", ["mobile/AppMain.kt"]],
  ["srcdom", ["src/domain.rs"]],
])("FR-10 fuzzy ranking: %s", (term, first) => {
  expect(rankFiles(FILES, term).slice(0, first.length)).toEqual(first);
});

test("FR-10 nothing matches letters out of order, and no term keeps the order", () => {
  expect(rankFiles(FILES, "zzz")).toEqual([]);
  expect(rank(["b", "a"], "", (x) => x)).toEqual(["b", "a"]);
});

test("FR-10 the browser's command list is the core's", () => {
  const rust = readFileSync(
    new URL("../../../../crates/croft-core/src/commands.rs", import.meta.url),
    "utf8",
  );
  const start = rust.indexOf("pub const HOST_COMMANDS");
  const block = rust.slice(start, rust.indexOf("];", start));
  const core = [...block.matchAll(/\("(croft\.[^"]+)", "([^"]+)"\)/g)].map((m) => [m[1], m[2]]);
  expect(core).toEqual(HOST_COMMANDS.map((c) => [...c]));
});
