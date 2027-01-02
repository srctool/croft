// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The shell's side of `ui` (L2-4e): what sprouts ask the host to draw (a pick, an input, a
 * confirmation, the resource menu), what needs no answer (toasts, progress, badges, status items)
 * and full screen. Typed events and commands in the app; nothing in a browser, which has no router.
 */

export type AskKind = "quickPick" | "input" | "confirm" | "resourceMenu" | "fullScreen";

export interface UiAsk {
  readonly id: number;
  readonly field: string;
  readonly sprout: string;
  readonly kind: AskKind;
  readonly params: Record<string, unknown>;
}

export interface UiShown {
  readonly field: string;
  readonly sprout: string;
  readonly kind: "notify" | "progress" | "badge" | "statusItem" | "tabs";
  readonly params: Record<string, unknown>;
}

export interface Ui {
  /** `label` is this window's, so a question is asked in one window only. */
  watch(
    onAsk: (ask: UiAsk) => void,
    onShown: (shown: UiShown) => void,
    onFullScreen: (on: boolean) => void,
  ): Promise<void>;
  /** `null` dismisses (for `fullScreen`: refuses). */
  answer(id: number, answer: unknown): Promise<void>;
  /** The user left full screen with Esc. */
  exitFullScreen(): Promise<void>;
  /** The user used a sprout's tab strip; the sprout is told (`ui.tabActivated` and the others). */
  /** Shift was pressed twice with the focus outside the sprout's views (`ui.doubleShift`). */
  doubleShift(field: string, sprout: string): Promise<void>;
  tabEvent(
    field: string,
    sprout: string,
    kind: "activated" | "closed" | "requested",
    id?: string,
  ): Promise<void>;
}

const parse = (text: string): Record<string, unknown> => {
  try {
    const value: unknown = JSON.parse(text);
    return value !== null && typeof value === "object" ? (value as Record<string, unknown>) : {};
  } catch {
    // The core sends JSON it wrote itself; unreadable params count as none.
    return {};
  }
};

export function appUi(label: string): Ui {
  const bindings = () => import("./bindings.ts");
  return {
    watch: async (onAsk, onShown, onFullScreen) => {
      const { events } = await bindings();
      await events.uiAsked.listen(({ payload }) => {
        if (payload.window !== label) return;
        onAsk({
          id: payload.id,
          field: payload.field,
          sprout: payload.sprout,
          kind: payload.kind as AskKind,
          params: parse(payload.params),
        });
      });
      await events.uiShown.listen(({ payload }) => {
        onShown({
          field: payload.field,
          sprout: payload.sprout,
          kind: payload.kind as UiShown["kind"],
          params: parse(payload.params),
        });
      });
      await events.fullScreenChanged.listen(({ payload }) => {
        if (payload.window === label) onFullScreen(payload.on);
      });
    },
    answer: async (id, answer) => {
      await (await bindings()).commands.uiAnswer(
        id,
        answer === null ? null : JSON.stringify(answer),
      );
    },
    exitFullScreen: async () => {
      await (await bindings()).commands.uiExitFullScreen(label);
    },
    doubleShift: async (field, sprout) => {
      await (await bindings()).commands.uiDoubleShift(field, sprout);
    },
    tabEvent: async (field, sprout, kind, id) => {
      await (await bindings()).commands.uiTabEvent(field, sprout, kind, id ?? null);
    },
  };
}

export const noUi: Ui = {
  watch: async () => {},
  answer: async () => {},
  exitFullScreen: async () => {},
  doubleShift: async () => {},
  tabEvent: async () => {},
};
