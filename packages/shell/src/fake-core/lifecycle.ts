// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { Instance, Lifecycle, Running, ViewInfo } from "../lifecycle.ts";

/** What a fake sprout is like; sprouts not listed save their state and follow the project. */
export interface FakeSprout {
  /** `false` plays a sprout without `saveState`. */
  readonly hooks?: boolean;
  readonly scope?: "project" | "field" | "window";
  /** The sprout asks for `ui.pictureInPicture`. */
  readonly pictureInPicture?: boolean;
  /** A real sprout's folder under `sprouts/`, whose views are loaded instead of the stand-in. */
  readonly folder?: string;
}

export interface FakeLifecycle extends Lifecycle {
  /** The live memory budget in MB; each fake sprout counts 50. */
  budget: number;
}

const MB = 50;

/** The sample sprouts' views, as their manifests list them; the browser test serves the files. */
function samples(folder: string, parts: readonly string[]): ViewInfo[] {
  const view = (id: string, file: string, area: ViewInfo["area"]): ViewInfo => ({
    id,
    entry: `views/${file}`,
    area,
    src: `/sprouts/${folder}/views/${file}`,
  });
  if (folder === "sample-clock") return [view("clock", "index.html", "main")];
  return [
    view("list", "index.html", "main"),
    ...(parts.includes("preview") ? [view("preview", "preview.html", "bottom")] : []),
  ];
}

/** The core's focus and freeze policy in memory, over one small view per sprout. */
export function createFakeLifecycle(
  sprouts: Record<string, FakeSprout> = {},
  budget = 600,
  /** The parts a field has on; the part `sync` adds a view at the bottom, `history` one at the side. */
  partsOn: (field: string, sprout: string) => readonly string[] = () => [],
): FakeLifecycle {
  interface Entry {
    instance: Instance;
    state: Running["state"];
    kept: "no-hooks" | "failed" | null;
    used: number;
  }
  const entries = new Map<string, Entry>();
  const saved = new Map<string, string>();
  const focused = new Map<string, string>();
  const key = (i: Instance): string => `${i.sprout}\n${i.project ?? ""}\n${i.companion ?? ""}`;
  let clock = 0;
  /** Hides what is shown of one kind: the workbench, or the companions. */
  const hideShown = (companions: boolean): void => {
    for (const entry of entries.values()) {
      if (entry.state === "active" && Boolean(entry.instance.companion) === companions) {
        entry.state = "hidden";
      }
    }
  };
  const blur = (): void => hideShown(false);
  const fake: FakeLifecycle = {
    budget,
    focus: async (field, project, sprout) => {
      const like = sprouts[sprout] ?? {};
      const instance = {
        sprout,
        project: like.scope === "field" || like.scope === "window" ? null : project,
      };
      focused.set(`${field}/${project ?? "_none"}`, sprout);
      const before = entries.get(key(instance));
      blur();
      clock += 1;
      entries.set(key(instance), {
        instance,
        state: "active",
        kept: before?.kept === "no-hooks" ? "no-hooks" : null,
        used: clock,
      });
      const was = !before ? "new" : before.state === "frozen" ? "frozen" : "live";
      const name = sprout.split(".").at(-1) ?? sprout;
      return {
        instance,
        name: name.charAt(0).toUpperCase() + name.slice(1),
        version: "0.2.0",
        picture_in_picture: like.pictureInPicture ?? false,
        window_scoped: like.scope === "window",
        layouts: [],
        layout: null,
        views: like.folder
          ? samples(like.folder, partsOn(field, sprout))
          : [
              {
                id: "main",
                entry: "view.html",
                area: "main",
                src: `/e2e/fixtures/view.html?sprout=${sprout}${like.hooks === false ? "&hooks=0" : ""}`,
              },
              ...(partsOn(field, sprout).includes("history")
                ? [
                    {
                      id: "history",
                      entry: "view.html",
                      area: "side" as const,
                      src: "/e2e/fixtures/view.html?sprout=history",
                    },
                  ]
                : []),
              ...(partsOn(field, sprout).includes("sync")
                ? [
                    {
                      id: "sync",
                      entry: "view.html",
                      area: "bottom" as const,
                      src: "/e2e/fixtures/view.html?sprout=sync",
                    },
                  ]
                : []),
            ],
        was,
        state: saved.get(`${field}/${key(instance)}`) ?? null,
      };
    },
    blur: async () => blur(),
    companionShow: async (field, sprout, companion) => {
      const instance: Instance = { sprout, project: null, companion };
      hideShown(true);
      clock += 1;
      entries.set(key(instance), { instance, state: "active", kept: null, used: clock });
      return saved.get(`${field}/${key(instance)}`) ?? null;
    },
    companionHide: async () => hideShown(true),
    remembered: async (field, project) => focused.get(`${field}/${project ?? "_none"}`) ?? null,
    nextFreeze: async () => {
      const live = [...entries.values()].filter((e) => e.state !== "frozen");
      if (live.length * MB <= fake.budget) return null;
      const next = live
        .filter((e) => e.state === "hidden" && e.kept === null)
        .sort((a, b) => a.used - b.used)[0];
      return next?.instance ?? null;
    },
    save: async (field, instance, state) => {
      saved.set(`${field}/${key(instance)}`, state);
    },
    frozen: async (instance) => {
      const entry = entries.get(key(instance));
      if (entry?.state === "hidden") entry.state = "frozen";
    },
    kept: async (instance, noHooks) => {
      const entry = entries.get(key(instance));
      if (entry) entry.kept = noHooks ? "no-hooks" : "failed";
    },
    close: async (instance) => {
      entries.delete(key(instance));
    },
    running: async () =>
      [...entries.values()]
        .sort((a, b) => b.used - a.used)
        .map((e) => ({
          instance: e.instance,
          state: e.state,
          mb: MB,
          always_live: e.kept === "no-hooks",
        })),
  };
  return fake;
}
