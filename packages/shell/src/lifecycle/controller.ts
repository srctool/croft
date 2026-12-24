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

/** The companion area's side of freezing: it owns the companions' frames (ADR-52). */
export interface CompanionSurface {
  /** Whether the companion (`sprout/id`) has a frame loaded. */
  has(key: string): boolean;
  save(key: string): Promise<Saved>;
  unload(key: string): void;
}

/** A workbench is `sprout\nproject`; a companion adds `\ncompanion`, so the two never collide. */
export const keyOf = (instance: Instance): string =>
  `${instance.sprout}\n${instance.project ?? ""}${instance.companion ? `\n${instance.companion}` : ""}`;

/** The companion a key names, if it names one. */
const companionOf = (key: string): Instance | null => {
  const [sprout, , companion] = key.split("\n");
  return sprout && companion ? { sprout, project: null, companion } : null;
};

export interface Open {
  readonly instance: Instance;
  /** The field the views were opened under: a window-scoped sprout keeps it across switches. */
  readonly field: string;
  readonly name: string;
  /** Belongs to the window, not to a field (ADR-62): a field switch leaves it running. */
  readonly windowScoped: boolean;
}

export class Controller {
  /** The instances with views in the stage. */
  readonly #open = new Map<string, Open>();
  /** Names of every instance seen, frozen ones too. */
  readonly #names = new Map<string, string>();
  #focused: string | null = null;
  /** What the focus was last asked for, to open it again after its views were dropped. */
  #asked: { field: string; project: string | null; sprout: string | null } | null = null;
  /** Each sprout's version and parts, as last told. */
  #shapes: ReadonlyMap<string, string> = new Map();
  #queue: Promise<unknown> = Promise.resolve();
  #companions: CompanionSurface | null = null;
  /** The field the companions were last shown in: where their state is kept. */
  #companionField = "";

  constructor(
    private readonly core: Lifecycle,
    private readonly stage: Stage,
    private readonly changed: () => void = () => {},
  ) {}

  get focused(): Open | null {
    return (this.#focused === null ? null : this.#open.get(this.#focused)) ?? null;
  }

  /** The sprout of this window that stays across field switches and has the focus, if any. */
  get focusedWindowSprout(): string | null {
    const open = this.focused;
    return open?.windowScoped ? open.instance.sprout : null;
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
    return this.#then(() => this.#show(field, project, sprout));
  }

  async #show(field: string, project: string | null, sprout: string | null): Promise<void> {
    this.#asked = { field, project, sprout };
    const leaving = [...this.#open].filter(
      ([, open]) =>
        (!open.windowScoped && open.field !== field) ||
        (open.instance.project !== null && open.instance.project !== project),
    );
    // The focused views are among them: only a hidden instance can be frozen.
    if (leaving.length) await this.core.blur();
    for (const [key, open] of leaving) {
      if (open.field !== field && !open.windowScoped) await this.#drop(key);
      else await this.#freeze(key);
    }
    const before = this.#focused;
    if (sprout === null) {
      this.#focused = null;
      this.stage.show(null);
      await this.core.blur();
    } else {
      // A window-scoped sprout that is already open is shown under the field it started in: it
      // may be off in the field the window shows now (ADR-62).
      const window = [...this.#open.values()].find(
        (open) => open.windowScoped && open.instance.sprout === sprout,
      );
      const opening = await this.core.focus(
        window?.field ?? field,
        window ? null : project,
        sprout,
      );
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
          windowScoped: opening.window_scoped ?? false,
        });
        this.stage.open(key, opening, field);
      }
      this.stage.show(key);
    }
    this.changed();
    // Keeps what a hidden sprout had even if Croft stops without asking again.
    if (before !== null && before !== this.#focused) await this.#keep(before);
  }

  /** The Memory page's Freeze. */
  freeze(key: string): Promise<void> {
    return this.#then(async () => {
      const companion = companionOf(key);
      if (companion?.companion) await this.#freezeCompanion(companion, companion.companion);
      else if (key !== this.#focused) await this.#freeze(key);
      this.changed();
    });
  }

  /** The Memory page's Stop: saves what it can, then unloads. */
  stop(key: string): Promise<void> {
    return this.#then(async () => {
      const companion = companionOf(key);
      if (companion?.companion) {
        // Saved if it can be, then unloaded and forgotten by the lifecycle.
        const frame = `${companion.sprout}/${companion.companion}`;
        if (this.#companions?.has(frame)) {
          const saved = await this.#companions.save(frame);
          if (saved.kind === "saved") {
            await this.core.save(this.#companionField, companion, saved.state).catch(() => {});
          }
          this.#companions.unload(frame);
        }
        await this.core.close(companion);
      } else if (key !== this.#focused) await this.#drop(key);
      this.changed();
    });
  }

  /** The companion area says it holds the companions' frames. */
  attachCompanions(surface: CompanionSurface): void {
    this.#companions = surface;
  }

  /**
   * A companion is shown (FR-48). Gives back its saved state, to restore if its frame has to be
   * made; then makes room, which may freeze a hidden view of any kind.
   */
  showCompanion(field: string, sprout: string, companion: string): Promise<string | null> {
    return this.#thenValue(async () => {
      this.#companionField = field;
      const state = await this.core.companionShow(field, sprout, companion);
      await this.#fit();
      this.changed();
      return state;
    });
  }

  /** No companion is shown: the one that was is hidden, and may be frozen. */
  hideCompanions(): Promise<void> {
    return this.#then(async () => {
      await this.core.companionHide();
      await this.#fit();
      this.changed();
    });
  }

  /** A companion left the rail: its views are gone, so it stops counting. */
  companionGone(sprout: string, companion: string): Promise<void> {
    return this.#then(async () => {
      await this.core.close({ sprout, project: null, companion });
      this.changed();
    });
  }

  /** The window is closing. */
  saveAll(): Promise<void> {
    return this.#then(async () => {
      for (const key of [...this.#open.keys()]) await this.#keep(key);
    });
  }

  /**
   * Follows what the field has on, as a version and parts per sprout. Views of a sprout that is
   * gone are unloaded without being asked; one whose version or parts changed is saved and, if
   * focused, opened again, so a part that was turned off takes its views with it.
   */
  sync(shapes: ReadonlyMap<string, string>): Promise<void> {
    return this.#then(async () => {
      const before = this.#shapes;
      this.#shapes = new Map(shapes);
      const changed = new Set<string>();
      for (const [key, open] of [...this.#open]) {
        const { sprout } = open.instance;
        // A window-scoped sprout isn't part of any field's dock, so its absence means nothing.
        if (open.windowScoped) continue;
        if (!shapes.has(sprout)) {
          this.#unload(key);
          await this.core.close(open.instance);
        } else if (before.has(sprout) && before.get(sprout) !== shapes.get(sprout)) {
          changed.add(sprout);
        }
      }
      for (const sprout of changed) await this.#remake(sprout);
      this.changed();
    });
  }

  /** A dev sprout's Reload: its views are made again from the folder. */
  reload(sprout: string): Promise<void> {
    return this.#then(() => this.#remake(sprout));
  }

  async #remake(sprout: string): Promise<void> {
    let focused = false;
    for (const [key, open] of [...this.#open]) {
      if (open.instance.sprout !== sprout) continue;
      focused ||= key === this.#focused;
      await this.#drop(key);
    }
    const asked = this.#asked;
    if (focused && asked) await this.#show(asked.field, asked.project, asked.sprout);
    else this.changed();
  }

  #then(step: () => Promise<void>): Promise<void> {
    return this.#thenValue(step);
  }

  #thenValue<T>(step: () => Promise<T>): Promise<T> {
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
      if (next.companion) {
        await this.#freezeCompanion(next, next.companion);
        continue;
      }
      const key = keyOf(next);
      if (this.#open.has(key)) await this.#freeze(key);
      else await this.core.close(next);
    }
  }

  /** A hidden companion: saved and unloaded like a workbench, or kept if it can't be saved. */
  async #freezeCompanion(instance: Instance, companion: string): Promise<void> {
    const key = `${instance.sprout}/${companion}`;
    const surface = this.#companions;
    if (!surface?.has(key)) {
      await this.core.close(instance);
      return;
    }
    const saved = await surface.save(key);
    if (saved.kind === "saved") {
      try {
        await this.core.save(this.#companionField, instance, saved.state);
      } catch (error) {
        console.error("croft: couldn't keep a companion's state", error);
        await this.core.kept(instance, false);
        return;
      }
      await this.core.frozen(instance);
      surface.unload(key);
    } else {
      await this.core.kept(instance, saved.kind === "no-hooks");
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
