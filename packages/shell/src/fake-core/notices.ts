// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { Notice, NoticeLevel, Notices } from "../notices.ts";

/** In memory, with the core's loudness rules for what the host and a sprout post. */
export function createFakeNotices(): Notices & {
  fromSprout(sprout: string, level: NoticeLevel, message: string): Promise<void>;
} {
  let items: Notice[] = [];
  let next = 0;
  const watchers: ((toast: Notice | null) => void)[] = [];
  const tell = (toast: Notice | null = null): void => {
    for (const watcher of watchers) watcher(toast);
  };
  const add = (
    sprout: string | null,
    level: NoticeLevel,
    message: string,
    title?: string,
  ): void => {
    const loud = sprout === null || level === "warning" || level === "error";
    const notice: Notice = {
      id: ++next,
      sprout,
      level,
      title: title ?? null,
      message,
      loudness: !loud ? "quiet" : sprout === null && level === "error" ? "sticky" : "toast",
      read: false,
    };
    items = [notice, ...items];
    tell(notice.loudness === "quiet" ? null : notice);
  };
  return {
    list: async () => [...items],
    post: async (level, message, title) => add(null, level, message, title),
    fromSprout: async (sprout, level, message) => add(sprout, level, message),
    dismiss: async (id) => {
      items = items.filter((n) => n.id !== id);
      tell();
    },
    clear: async () => {
      items = [];
      tell();
    },
    markRead: async () => {
      if (items.every((n) => n.read)) return;
      items = items.map((n) => ({ ...n, read: true }));
      tell();
    },
    watch: async (handler) => {
      watchers.push(handler);
    },
  };
}
