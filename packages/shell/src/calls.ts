// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * What a sprout view may ask of the host in L1: `croft-core::standin` answers. Errors are thrown
 * as JSON-RPC errors, which the bridge hands back to the view.
 */

export interface CallContext {
  readonly field: string;
  /** The project the view belongs to; `null` when none is open. */
  readonly project: string | null;
  /** Set by the bridge from the frame, never by the view. */
  readonly sprout: string;
}

export type Calls = (context: CallContext, method: string, params: unknown) => Promise<unknown>;

export const appCalls: Calls = async ({ field, project, sprout }, method, params) => {
  const { commands } = await import("./bindings.ts");
  const reply = await commands.sproutCall(
    field,
    project,
    sprout,
    method,
    JSON.stringify(params ?? null),
  );
  if (reply.error) {
    const { code, message, detail } = reply.error;
    throw { code, message, data: { code: detail } };
  }
  return JSON.parse(reply.result ?? "null") as unknown;
};
