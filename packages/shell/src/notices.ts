// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The shell's side of `croft-core::notifications`: typed commands and one event in the app, an
 * in-memory copy of the same rules in a browser.
 */

export type NoticeLevel = "info" | "success" | "warning" | "error";

export interface Notice {
  readonly id: number;
  /** The sprout that posted it; `null` for Croft's own. */
  readonly sprout: string | null;
  readonly level: NoticeLevel;
  readonly title: string | null;
  readonly message: string;
  readonly loudness: "quiet" | "toast" | "sticky";
  readonly read: boolean;
}

export interface Notices {
  /** Newest first. */
  list(): Promise<Notice[]>;
  post(level: NoticeLevel, message: string, title?: string): Promise<void>;
  dismiss(id: number): Promise<void>;
  clear(): Promise<void>;
  markRead(): Promise<void>;
  /** Calls `handler` whenever the list changes, with a notice this window should toast. */
  watch(handler: (toast: Notice | null) => void): Promise<void>;
}

/** `label` is this window's, so a toast is shown by one window only. */
export function appNotices(label: string): Notices {
  const bindings = () => import("./bindings.ts");
  const commands = async () => (await bindings()).commands;
  const notice = (n: { [K in keyof Notice]?: unknown }): Notice => n as Notice;
  return {
    list: async () => (await (await commands()).notificationsList()).map(notice),
    post: async (level, message, title) => {
      await (await commands()).notificationsPost(level, title ?? null, message);
    },
    dismiss: async (id) => {
      await (await commands()).notificationsDismiss(id);
    },
    clear: async () => {
      await (await commands()).notificationsClear();
    },
    markRead: async () => {
      await (await commands()).notificationsMarkRead();
    },
    watch: async (handler) => {
      await (await bindings()).events.notificationsChanged.listen(({ payload }) => {
        handler(payload.toast && payload.window === label ? notice(payload.toast) : null);
      });
    },
  };
}
