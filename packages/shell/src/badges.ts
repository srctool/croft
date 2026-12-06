// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The badges sprouts and the host put on dock icons (ADR-48). The dock (L1-10) draws them. */

export interface Badge {
  readonly count?: number;
  readonly dot?: boolean;
}

export class BadgeStore {
  private readonly badges = new Map<string, Badge>();
  private readonly watchers = new Set<() => void>();

  /** As `ui.badge`: neither a count nor a dot clears it; a count of zero shows nothing. */
  set(sprout: string, badge: Badge): void {
    if (badge.count || badge.dot) this.badges.set(sprout, badge);
    else this.badges.delete(sprout);
    for (const watcher of this.watchers) watcher();
  }

  get(sprout: string): Badge | undefined {
    return this.badges.get(sprout);
  }

  subscribe(watcher: () => void): () => void {
    this.watchers.add(watcher);
    return () => this.watchers.delete(watcher);
  }
}
