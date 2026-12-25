// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Who listens to which topic (`events.subscribe`), for the views the companion area holds. The
 * area keeps them itself because a companion's frame belongs to the area, not to a sprout's
 * workbench: the stage never sees it (srctool/croft#249, #277).
 */
export class Hearers<T> {
  readonly #topics = new Map<T, Set<string>>();

  subscribe(view: T, topic: string): void {
    this.#topics.set(view, (this.#topics.get(view) ?? new Set<string>()).add(topic));
  }

  unsubscribe(view: T, topic: string): void {
    this.#topics.get(view)?.delete(topic);
  }

  /** A view that is gone hears nothing more. */
  drop(view: T): void {
    this.#topics.delete(view);
  }

  /** The views among `views` that listen to `topic`. */
  listening(views: Iterable<T>, topic: string): T[] {
    return [...views].filter((view) => this.#topics.get(view)?.has(topic));
  }
}
