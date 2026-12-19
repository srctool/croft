// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The shell's side of `croft-core::sidecars` (FR-12, FR-26): where each sprout's helper process
 * stands, what a sidecar published, and the three buttons of the recovery panel. Typed commands
 * and two events in the app.
 */

export type SidecarState = "sleeping" | "running" | "restarting" | "crashed" | "off";

export interface SidecarStatus {
  readonly field: string;
  readonly sprout: string;
  readonly state: SidecarState;
  /** While restarting: which restart this is. */
  readonly attempt: number | null;
  /** While restarting: milliseconds until it starts again. */
  readonly retryInMs: number | null;
}

/** `events.publish` from a sidecar, for the sprout's views. */
export interface SidecarEvent {
  readonly field: string;
  readonly sprout: string;
  readonly topic: string;
  readonly payload: unknown;
}

export type RecoveryAction = "restart" | "show-log" | "turn-off";

export interface Sidecars {
  state(): Promise<SidecarStatus[]>;
  /** Calls the handlers for what happens from now on. */
  watch(
    onStatus: (status: SidecarStatus) => void,
    onEvent: (event: SidecarEvent) => void,
  ): Promise<void>;
  act(action: RecoveryAction, field: string, sprout: string): Promise<void>;
}

/** What the recovery panel says and offers (Host Screens H24). */
export interface RecoveryPanel {
  readonly message: string;
  /** `alert` when it needs the user; `status` while Croft is already trying. */
  readonly role: "alert" | "status";
  readonly actions: readonly { readonly id: RecoveryAction; readonly label: string }[];
}

/** The panel for a sprout's helper, or `null` while it needs none. */
export function recoveryPanel(
  name: string,
  status: SidecarStatus | undefined,
): RecoveryPanel | null {
  switch (status?.state) {
    case "restarting": {
      const seconds = Math.max(1, Math.ceil((status.retryInMs ?? 0) / 1000));
      return {
        message: `${name}'s helper stopped. Starting it again in ${seconds} s.`,
        role: "status",
        actions: [
          { id: "restart", label: "Restart" },
          { id: "show-log", label: "Show log" },
          { id: "turn-off", label: "Turn the part off" },
        ],
      };
    }
    case "crashed":
      return {
        message: `${name}'s helper keeps stopping, so Croft stopped trying.`,
        role: "alert",
        actions: [
          { id: "restart", label: "Restart" },
          { id: "show-log", label: "Show log" },
          { id: "turn-off", label: "Turn the part off" },
        ],
      };
    case "off":
      return {
        message: `${name}'s helper is turned off.`,
        role: "status",
        actions: [
          { id: "restart", label: "Turn on" },
          { id: "show-log", label: "Show log" },
        ],
      };
    default:
      return null;
  }
}

/** Where a status is kept: one helper per sprout and field. */
export function sidecarKey(field: string, sprout: string): string {
  return `${field}/${sprout}`;
}

const bindings = () => import("./bindings.ts");
const commands = async () => (await bindings()).commands;

function status(raw: {
  field: string;
  sprout: string;
  state: string;
  attempt?: number | null;
  retry_in_ms?: number | null;
}): SidecarStatus {
  return {
    field: raw.field,
    sprout: raw.sprout,
    state: raw.state as SidecarState,
    attempt: raw.attempt ?? null,
    retryInMs: raw.retry_in_ms ?? null,
  };
}

export const appSidecars: Sidecars = {
  state: async () => (await (await commands()).sidecarsState()).map(status),
  watch: async (onStatus, onEvent) => {
    const { events } = await bindings();
    await events.sidecarChanged.listen(({ payload }) => onStatus(status(payload.status)));
    await events.sidecarEvent.listen(({ payload }) => {
      let value: unknown = null;
      try {
        value = JSON.parse(payload.payload);
      } catch {
        // The core sends JSON it wrote itself; an unreadable payload reaches the view as null.
      }
      onEvent({
        field: payload.field,
        sprout: payload.sprout,
        topic: payload.topic,
        payload: value,
      });
    });
  },
  act: async (action, field, sprout) => {
    const c = await commands();
    if (action === "restart") await c.sidecarRestart(field, sprout);
    else if (action === "turn-off") await c.sidecarTurnOff(field, sprout);
    else await c.sidecarShowLog(field, sprout);
  },
};
