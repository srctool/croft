// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Carries out what `lifecycle` decides, on the frames (FR-5, FR-27): focus, freeze and restore.
 * It holds no DOM: a {@link Stage} makes and asks the views. Steps run one at a time, so quick
 * switching can't interleave a save with an unload.
 */

import type { Instance, Lifecycle, Opening } from "../lifecycle.ts";

/** What `saveState` did. */
export type Saved =
  | { readonly kind: "saved"; readonly state: string }
  | { readonly kind: "no-hooks" }
  | { readonly kind: "failed" };

export interface Stage {
  has(key: string): boolean;
  /** Makes the views and gives them their saved state. Resolves once they're in the document. */
  open(key: string, opening: Opening, field: string): void;
  /** Shows one sprout's views and hides the others, telling each; `null` hides all. */
  show(key: string | null): void;
  save(key: string): Promise<Saved>;
  unload(key: string): void;
}

export const keyOf = (instance: Instance): string =>
  `${instance.sprout}\n${instance.project ?? ""}`;

export interface Open {
  readonly instance: Instance;
  readonly field: string;
  readonly name: string;
  readonly fileTree: Opening["file_tree"];
}

export class Controller {
  /** The instances with views in the stage. */
  readonly #open = new Map<string, Open>();
  /** Names of every instance seen, frozen ones too. */
  readonly #names = new Map<string, string>();
  #focused: string | null = null;
  #queue: Promise<unknown> = Promise.resolve();

  constructor(
    private readonly core: Lifecycle,
    private readonly stage: Stage,
    private readonly changed: () => void = () => {},
  ) {}

  get focused(): Open | null {
    return (this.#focused === null ? null : this.#open.get(this.#focused)) ?? null;
  }

  get liveCount(): number {
    return this.#open.size;
  }

  nameOf(instance: Instance): string {
    return this.#names.get(keyOf(instance)) ?? instance.sprout;
  }

  /**
   * Shows a sprout (or none) for a field and project. Views of another project are saved and
   * unloaded first: only the active project is live.
   */
  show(field: string, project: string | null, sprout: string | null): Promise<void> {
    return this.#then(async () => {
      const leaving = [...this.#open].filter(
        ([, open]) =>
          open.field !== field ||
          (open.instance.project !== null && open.instance.project !== project),
      );
      // The focused views are among them: only a hidden instance can be frozen.
      if (leaving.length) await this.core.blur();
      for (const [key, open] of leaving) {
        if (open.field !== field) await this.#drop(key);
        else await this.#freeze(key);
      }
      const before = this.#focused;
      if (sprout === null) {
        this.#focused = null;
        this.stage.show(null);
        await this.core.blur();
      } else {
        const opening = await this.core.focus(field, project, sprout);
        const key = keyOf(opening.instance);
        this.#focused = key;
        this.#names.set(key, opening.name);
        // Before opening, so the memory is free when the new views ask for it.
        await this.#fit();
        if (!this.stage.has(key)) {
          this.#open.set(key, {
            instance: opening.instance,
            field,
            name: opening.name,
            fileTree: opening.file_tree,
          });
          this.stage.open(key, opening, field);
        }
        this.stage.show(key);
      }
      this.changed();
      // Keeps what a hidden sprout had even if Croft stops without asking again.
      if (before !== null && before !== this.#focused) await this.#keep(before);
    });
  }

  /** The Memory page's Freeze. */
  freeze(key: string): Promise<void> {
    return this.#then(async () => {
      if (key !== this.#focused) await this.#freeze(key);
      this.changed();
    });
  }

  /** The Memory page's Stop: saves what it can, then unloads. */
  stop(key: string): Promise<void> {
    return this.#then(async () => {
      if (key !== this.#focused) await this.#drop(key);
      this.changed();
    });
  }

  /** The window is closing. */
  saveAll(): Promise<void> {
    return this.#then(async () => {
      for (const key of [...this.#open.keys()]) await this.#keep(key);
    });
  }

  /** Unloads the views of sprouts that are no longer on, without asking them anything. */
  keepOnly(sprouts: readonly string[]): Promise<void> {
    return this.#then(async () => {
      for (const [key, open] of [...this.#open]) {
        if (sprouts.includes(open.instance.sprout)) continue;
        this.#unload(key);
        await this.core.close(open.instance);
      }
      this.changed();
    });
  }

  #then(step: () => Promise<void>): Promise<void> {
    const next = this.#queue.then(step);
    // A failed step is reported to its caller and doesn't stop the later ones.
    this.#queue = next.catch(() => {});
    return next;
  }

  async #fit(): Promise<void> {
    // Each turn freezes a view or marks it as staying, so this ends; the bound is a backstop.
    for (let turn = 0; turn < 100; turn++) {
      const next = await this.core.nextFreeze();
      if (!next) return;
      const key = keyOf(next);
      if (this.#open.has(key)) await this.#freeze(key);
      else await this.core.close(next);
    }
  }

  /** Saves and stores one instance's state, without unloading it. */
  async #keep(key: string): Promise<Saved["kind"]> {
    const open = this.#open.get(key);
    if (!open) return "failed";
    const saved = await this.stage.save(key);
    if (saved.kind !== "saved") return saved.kind;
    try {
      await this.core.save(open.field, open.instance, saved.state);
    } catch (error) {
      console.error("croft: couldn't keep a sprout's state", error);
      return "failed";
    }
    return "saved";
  }

  /** Freezes if the state is safe; otherwise the views stay, hidden. */
  async #freeze(key: string): Promise<void> {
    const open = this.#open.get(key);
    if (!open) return;
    const kind = await this.#keep(key);
    if (kind === "saved") {
      await this.core.frozen(open.instance);
      this.#unload(key);
    } else {
      await this.core.kept(open.instance, kind === "no-hooks");
    }
  }

  async #drop(key: string): Promise<void> {
    const open = this.#open.get(key);
    if (!open) return;
    await this.#keep(key);
    this.#unload(key);
    await this.core.close(open.instance);
  }

  #unload(key: string): void {
    this.stage.unload(key);
    this.#open.delete(key);
    if (this.#focused === key) this.#focused = null;
  }
}
