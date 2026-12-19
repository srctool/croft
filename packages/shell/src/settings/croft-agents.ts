// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Settings › Agents (H22, FR-45, ADR-28): how to connect an agent, the agents this field knows
 * (allow, block, let `act` tools run without asking), the tools they could use, a log of every
 * call, and one button to disconnect them all. An agent seen for the first time waits here.
 */

import { css, html, LitElement, nothing, type PropertyValues } from "lit";
import { customElement, property, state } from "lit/decorators.js";
import type { AgentState, Agents, AgentsPage } from "../agents.ts";

@customElement("croft-agents")
export class CroftAgents extends LitElement {
  static override styles = css`
    :host {
      display: block;
      max-width: 760px;
    }
    h3 {
      margin: 20px 0 6px;
      font: inherit;
      font-weight: 600;
    }
    code,
    pre {
      font-family: var(--camo-font-mono, monospace);
    }
    pre {
      margin: 4px 0;
      padding: 8px;
      border-radius: 6px;
      background: var(--camo-color-surface-container-high);
      overflow-x: auto;
    }
    .row {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: 8px 16px;
      padding: 4px 0;
    }
    .row > span:first-child {
      flex: 1 1 14em;
    }
    small {
      color: var(--camo-color-on-surface-variant);
    }
    button {
      font: inherit;
      color: var(--camo-color-primary);
      background: transparent;
      border: 1px solid var(--camo-color-outline);
      border-radius: 6px;
      padding: 2px 10px;
      cursor: pointer;
    }
    table {
      border-collapse: collapse;
      width: 100%;
    }
    td {
      padding: 2px 8px 2px 0;
      color: var(--camo-color-on-surface-variant);
    }
  `;

  @property({ attribute: false }) agents!: Agents;
  @property() field = "";
  @state() private data: AgentsPage | null = null;

  protected override willUpdate(changed: PropertyValues<this>): void {
    if (changed.has("field") || changed.has("agents")) void this.load();
  }

  private async load(): Promise<void> {
    if (!this.field || !this.agents) return;
    this.data = await this.agents.page(this.field);
  }

  private async act(change: Promise<void>): Promise<void> {
    await change;
    await this.load();
  }

  private agentRow(agent: AgentsPage["agents"][number]) {
    const set = (state: AgentState | "forget") =>
      this.act(this.agents.set(this.field, agent.name, state));
    return html`<div class="row">
      <span>${agent.name} <small>${agent.state}</small></span>
      ${
        agent.state === "allowed"
          ? html`<label
              ><input
                type="checkbox"
                .checked=${agent.act}
                @change=${(e: Event) =>
                  void this.act(
                    this.agents.setAct(
                      this.field,
                      agent.name,
                      (e.target as HTMLInputElement).checked,
                    ),
                  )}
              />
              Run tools that change things without asking</label
            >`
          : nothing
      }
      ${
        agent.state === "allowed"
          ? nothing
          : html`<button type="button" @click=${() => void set("allowed")}>Allow</button>`
      }
      ${
        agent.state === "blocked"
          ? nothing
          : html`<button type="button" @click=${() => void set("blocked")}>Block</button>`
      }
      <button type="button" @click=${() => void set("forget")}>Forget</button>
    </div>`;
  }

  override render() {
    const data = this.data;
    if (!data) return nothing;
    return html`<h3>Connect an agent</h3>
      <p>
        Give the agent this command to run as an MCP server (Claude Code, Claude Desktop or
        Cursor). Croft has to be running.
      </p>
      <pre>${data.command}</pre>

      <h3>Agents in this field</h3>
      ${
        data.agents.length
          ? data.agents.map((agent) => this.agentRow(agent))
          : html`<p>No agent has connected yet. One that does waits here until you allow it.</p>`
      }
      ${
        data.agents.some((a) => a.state === "allowed")
          ? html`<p>
              <button type="button" @click=${() => void this.act(this.agents.stop())}>
                Disconnect every agent
              </button>
            </p>`
          : nothing
      }

      <h3>Tools</h3>
      ${
        data.tools.length
          ? data.tools.map(
              (tool) => html`<div class="row">
                <span>${tool.name} <small>${tool.title}, ${tool.sprout_name}</small></span>
                <span><small>${tool.kind === "act" ? "asks first" : "looks only"}</small></span>
                <label
                  ><input
                    type="checkbox"
                    .checked=${tool.on}
                    @change=${(e: Event) =>
                      void this.act(
                        this.agents.setTool(
                          this.field,
                          tool.name,
                          (e.target as HTMLInputElement).checked,
                        ),
                      )}
                  />
                  Offered</label
                >
              </div>`,
            )
          : html`<p>No sprout in this field offers tools to agents.</p>`
      }

      <h3>Activity</h3>
      ${
        data.activity.length
          ? html`<table>
              ${data.activity.map(
                (entry) =>
                  html`<tr>
                    <td>${new Date(entry.time).toLocaleString()}</td>
                    <td>${entry.agent}</td>
                    <td><code>${entry.tool}</code></td>
                    <td>${entry.result}</td>
                  </tr>`,
              )}
            </table>`
          : html`<p>Nothing yet.</p>`
      }`;
  }
}
