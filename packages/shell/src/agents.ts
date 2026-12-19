// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The shell's side of `croft-core::mcp` (FR-45, ADR-28): the agents that connect to Croft's MCP
 * server, the tools they could use, and what they did. Settings › Agents draws it.
 */

export type AgentState = "pending" | "allowed" | "blocked";

export interface AgentInfo {
  readonly name: string;
  readonly state: AgentState;
  /** Its `act` tools run without asking. */
  readonly act: boolean;
}

export interface AgentTool {
  readonly name: string;
  readonly title: string;
  readonly sprout_name: string;
  readonly kind: "read" | "act";
  readonly on: boolean;
}

export interface AgentActivity {
  readonly time: number;
  readonly agent: string;
  readonly tool: string;
  /** `ok`, `error`, `refused` or `declined`. */
  readonly result: string;
}

export interface AgentsPage {
  readonly agents: readonly AgentInfo[];
  readonly tools: readonly AgentTool[];
  readonly activity: readonly AgentActivity[];
  /** What an agent is configured to run. */
  readonly command: string;
}

export interface Agents {
  page(field: string): Promise<AgentsPage>;
  set(field: string, agent: string, state: AgentState | "forget"): Promise<void>;
  setAct(field: string, agent: string, on: boolean): Promise<void>;
  setTool(field: string, tool: string, on: boolean): Promise<void>;
  /** Disconnects every agent. */
  stop(): Promise<void>;
}

const commands = async () => (await import("./bindings.ts")).commands;

export const appAgents: Agents = {
  page: async (field) => (await (await commands()).agentsPage(field)) as AgentsPage,
  set: async (field, agent, state) => {
    await (await commands()).agentsSet(field, agent, state);
  },
  setAct: async (field, agent, on) => {
    await (await commands()).agentsSetAct(field, agent, on);
  },
  setTool: async (field, tool, on) => {
    await (await commands()).agentsSetTool(field, tool, on);
  },
  stop: async () => {
    await (await commands()).agentsStop();
  },
};

/** A browser has no MCP server: an empty page. */
export function createFakeAgents(): Agents {
  return {
    page: async () => ({ agents: [], tools: [], activity: [], command: "croft mcp" }),
    set: async () => {},
    setAct: async () => {},
    setTool: async () => {},
    stop: async () => {},
  };
}
