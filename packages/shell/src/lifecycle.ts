// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The shell's side of `croft-core::lifecycle`: typed commands in the app. */

export interface Instance {
  readonly sprout: string;
  /** `null` for state that follows the field, or when no project is open. */
  readonly project: string | null;
  /** The companion's id, or none for the sprout's workbench (ADR-52). */
  readonly companion?: string | null;
}

export interface ViewInfo {
  readonly id: string;
  readonly entry: string;
  readonly area: "side" | "main" | "bottom";
  /** Only the browser's fake core: where to load the view from. */
  readonly src?: string;
}

export interface Opening {
  readonly instance: Instance;
  readonly name: string;
  readonly version: string;
  /** The views' frames may show video in a picture-in-picture window (`ui.pictureInPicture`). */
  readonly picture_in_picture: boolean;
  /** `[scope] state = "window"`: the sprout belongs to the window and stays across field switches (ADR-62). */
  readonly window_scoped?: boolean;
  readonly views: readonly ViewInfo[];
  /** The layouts the manifest declares (ADR-68); none for a fixed workbench. */
  readonly layouts: readonly { id: string; title: string; views: readonly string[] }[];
  /** The one to show first. */
  readonly layout: string | null;
  readonly was: "new" | "live" | "frozen";
  /** What `saveState` returned last time, as JSON. */
  readonly state: string | null;
}

export interface Running {
  readonly instance: Instance;
  readonly state: "active" | "hidden" | "frozen";
  readonly mb: number;
  readonly always_live: boolean;
}

export interface Lifecycle {
  focus(field: string, project: string | null, sprout: string): Promise<Opening>;
  blur(): Promise<void>;
  /**
   * A companion is shown beside the focused sprout: it is live now and the other companions are
   * hidden. Gives back the state it saved last time, as JSON, or `null`.
   */
  companionShow(field: string, sprout: string, companion: string): Promise<string | null>;
  /** No companion is shown (collapsed, or none beside the focused sprout). */
  companionHide(): Promise<void>;
  /** The sprout that had the focus in this project, last time. */
  remembered(field: string, project: string | null): Promise<string | null>;
  /** What to freeze now, while the live views don't fit the budget. */
  nextFreeze(): Promise<Instance | null>;
  save(field: string, instance: Instance, state: string): Promise<void>;
  frozen(instance: Instance): Promise<void>;
  kept(instance: Instance, noHooks: boolean): Promise<void>;
  close(instance: Instance): Promise<void>;
  running(): Promise<readonly Running[]>;
}

const commands = async () => (await import("./bindings.ts")).commands;

export const appLifecycle: Lifecycle = {
  focus: async (field, project, sprout) =>
    (await (await commands()).lifecycleFocus(field, project, sprout)) as Opening,
  blur: async () => {
    await (await commands()).lifecycleBlur();
  },
  companionShow: async (field, sprout, companion) =>
    (await commands()).lifecycleCompanionShow(field, sprout, companion),
  companionHide: async () => {
    await (await commands()).lifecycleCompanionHide();
  },
  remembered: async (field, project) => (await commands()).lifecycleRemembered(field, project),
  nextFreeze: async () => (await commands()).lifecycleNextFreeze(),
  save: async (field, instance, state) => {
    await (await commands()).lifecycleSave(field, instance, state);
  },
  frozen: async (instance) => {
    await (await commands()).lifecycleFrozen(instance);
  },
  kept: async (instance, noHooks) => {
    await (await commands()).lifecycleKept(instance, noHooks);
  },
  close: async (instance) => {
    await (await commands()).lifecycleClose(instance);
  },
  running: async () => (await (await commands()).lifecycleRunning()) as Running[],
};
