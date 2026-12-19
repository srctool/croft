// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The plugin API's JSON Schemas, read from `croft-protocol`: the contract itself (ADR-44). */

import { readdirSync, readFileSync } from "node:fs";
import { Ajv, type ValidateFunction } from "ajv";

export interface Method {
  kind: "request" | "notification";
  direction: string;
  params?: string;
  result?: string;
}

interface Schema {
  $id: string;
  "x-methods"?: Record<string, Method>;
  definitions?: Record<string, unknown>;
}

const folder = new URL("../../../crates/croft-protocol/schema/api/", import.meta.url);
const schemas = new Map<string, Schema>(
  readdirSync(folder)
    .filter((file) => file.endsWith(".json"))
    .map((file) => [
      file.slice(0, -".json".length),
      JSON.parse(readFileSync(new URL(file, folder), "utf8")) as Schema,
    ]),
);

// Not strict: the schemas carry keywords for the type generators (`tsType`, `x-methods`).
const ajv = new Ajv({ strict: false, allErrors: true });
for (const schema of schemas.values()) ajv.addSchema(schema);

/** Every namespace that has methods. */
export function namespaces(): string[] {
  return [...schemas]
    .filter(([, schema]) => schema["x-methods"])
    .map(([name]) => name)
    .sort();
}

export function methods(namespace: string): Record<string, Method> {
  return schemas.get(namespace)?.["x-methods"] ?? {};
}

/** Throws unless `value` is what the schema says `method` takes or returns. */
export function check(method: string, side: "params" | "result", value: unknown): void {
  const namespace = method.split(".")[0] ?? "";
  const spec = methods(namespace)[method];
  if (!spec) throw new Error(`${method} is not in the schemas`);
  const type = spec[side];
  if (type === undefined) return;
  const owner = schemas.get(namespace)?.definitions?.[type] ? namespace : "common";
  const validate = ajv.getSchema(`${schemas.get(owner)?.$id}#/definitions/${type}`) as
    | ValidateFunction
    | undefined;
  if (!validate) throw new Error(`no schema for ${type}`);
  if (!validate(value)) {
    throw new Error(`${method} ${side} break the contract: ${ajv.errorsText(validate.errors)}`);
  }
}
