// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The shell's side of the `openers.open` hand-off (L2-5, ADR-67): the host asks this window to
 * show a sprout and give it a resource through `openers.handle`. Typed events and a command in
 * the app; nothing in a browser.
 */

export interface Handoff {
  readonly id: number;
  readonly field: string;
  readonly sprout: string;
  /** The `openers.handle` params. */
  readonly params: Record<string, unknown>;
}

export interface Openers {
  /** `label` is this window's, so a hand-off is done by one window only. */
  watch(onHandoff: (handoff: Handoff) => void): Promise<void>;
  /** Whether the sprout took the resource. */
  answer(id: number, handled: boolean): Promise<void>;
}

export function appOpeners(label: string): Openers {
  const bindings = () => import("./bindings.ts");
  return {
    watch: async (onHandoff) => {
      const { events } = await bindings();
      await events.handoffAsked.listen(({ payload }) => {
        if (payload.window !== label) return;
        let params: Record<string, unknown> = {};
        try {
          params = JSON.parse(payload.params) as Record<string, unknown>;
        } catch {
          // The core sends JSON it wrote itself; unreadable params are not handed over.
          void (async () => (await bindings()).commands.openersHandled(payload.id, false))();
          return;
        }
        onHandoff({ id: payload.id, field: payload.field, sprout: payload.sprout, params });
      });
    },
    answer: async (id, handled) => {
      await (await bindings()).commands.openersHandled(id, handled);
    },
  };
}

export const noOpeners: Openers = {
  watch: async () => {},
  answer: async () => {},
};
