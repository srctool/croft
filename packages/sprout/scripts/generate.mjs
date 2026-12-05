// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

// Writes src/generated/api.ts from the bundle that `cargo run -p croft-codegen` produces
// (crates/croft-protocol/schema/api.bundle.json). With --check, writes nothing and exits 1
// when the checked-in file is stale. Deterministic: no timestamps, sorted keys.

import { readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { compile } from "json-schema-to-typescript";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const bundlePath = resolve(root, "crates/croft-protocol/schema/api.bundle.json");
const outPath = resolve(root, "packages/sprout/src/generated/api.ts");

const bundle = JSON.parse(readFileSync(bundlePath, "utf8"));
const { "x-methods": methods, "x-topics": topics, ...schema } = bundle;

const banner = `// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

// Plugin API v0 types, generated from crates/croft-protocol/schema/api/*.json.
// Do not edit: run \`pnpm --filter @srctool/sprout generate\` and commit the result.
// CI fails when this file is stale.`;

// Without a type of its own, the bundle's definitions are unreachable; ask for them all.
const types = await compile({ ...schema, title: "PluginApiV0" }, "PluginApiV0", {
  additionalProperties: false,
  bannerComment: banner,
  format: false,
  unknownAny: true,
  unreachableDefinitions: true,
  enableConstEnums: false,
});

const direction = {
  "sprout-to-host": "sproutToHost",
  "host-to-sprout": "hostToSprout",
  both: "both",
};
const methodNames = Object.keys(methods).sort();
const lines = [];
lines.push(
  "",
  "/** Whether a method expects an answer. */",
  'export type MethodKind = "request" | "notification";',
);
lines.push(
  "",
  "/** Who may send a method. */",
  'export type MethodDirection = "sproutToHost" | "hostToSprout" | "both";',
);
lines.push("", "/** One method of the plugin API. */");
lines.push(
  "export interface MethodInfo {",
  "  readonly kind: MethodKind;",
  "  readonly direction: MethodDirection;",
  "  /** The params type's name in this module, when the method takes params. */",
  "  readonly params?: string;",
  "  /** The result type's name; absent for a notification. */",
  "  readonly result?: string;",
  "}",
);
lines.push("", "/** Every method of plugin API v0, by name. */", "export const METHODS = {");
for (const name of methodNames) {
  const m = methods[name];
  const fields = [
    `kind: ${JSON.stringify(m.kind)}`,
    `direction: ${JSON.stringify(direction[m.direction])}`,
  ];
  if (m.params) fields.push(`params: ${JSON.stringify(m.params)}`);
  if (m.result) fields.push(`result: ${JSON.stringify(m.result)}`);
  lines.push(`  ${JSON.stringify(name)}: { ${fields.join(", ")} },`);
}
lines.push("} as const satisfies Record<string, MethodInfo>;");
lines.push(
  "",
  "/** The name of any method of the plugin API. */",
  "export type MethodName = keyof typeof METHODS;",
);
lines.push(
  "",
  "/** Each method's params and result types, for typed clients and servers. */",
  "export interface MethodTypes {",
);
for (const name of methodNames) {
  const m = methods[name];
  const params = m.params ?? "undefined";
  const result = m.result ? m.result : "undefined";
  lines.push(`  ${JSON.stringify(name)}: { params: ${params}; result: ${result} };`);
}
lines.push("}");
lines.push(
  "",
  "/** The host's own event topics and their payload types. */",
  "export interface TopicPayloads {",
);
for (const topic of Object.keys(topics).sort())
  lines.push(`  ${JSON.stringify(topic)}: ${topics[topic]};`);
lines.push("}", "");

// The bundle has no type of its own; drop the empty root interface the compiler adds for it.
const withoutRoot = types.replace(
  /\/\*\*(?:(?!\*\/)[\s\S])*\*\/\nexport interface PluginApiV0 \{[^}]*\}\n?/,
  "",
);
const text = `${withoutRoot.trimEnd()}\n${lines.join("\n")}`;

if (process.argv.includes("--check")) {
  let current = "";
  try {
    current = readFileSync(outPath, "utf8");
  } catch {}
  if (current !== text) {
    console.error(`stale: ${outPath} (run \`pnpm --filter @srctool/sprout generate\`)`);
    process.exit(1);
  }
} else {
  writeFileSync(outPath, text);
  console.log(`wrote ${outPath}`);
}
