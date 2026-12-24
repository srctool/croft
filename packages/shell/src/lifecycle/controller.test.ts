// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { describe, expect, it } from "vitest";
import { createFakeLifecycle } from "../fake-core/lifecycle.ts";
import type { Opening } from "../lifecycle.ts";
import { type CompanionSurface, Controller, keyOf, type Saved, type Stage } from "./controller.ts";

/** Views as plain objects: what they hold is their state. */
class FakeStage implements Stage {
  readonly views = new Map<string, { text: string; shown: boolean }>();
  readonly log: string[] = [];
  /** What `saveState` does for a sprout; saving is the default. */
  readonly answers = new Map<string, Saved["kind"]>();

  has(key: string): boolean {
    return this.views.has(key);
  }
  open(key: string, opening: Opening): void {
    const text = opening.state ? (JSON.parse(opening.state) as { text: string }).text : "";
    this.views.set(key, { text, shown: false });
    this.log.push(`open ${short(key)}`);
  }
  show(key: string | null): void {
    for (const [other, view] of this.views) view.shown = other === key;
  }
  async save(key: string): Promise<Saved> {
    const kind = this.answers.get(short(key)) ?? "saved";
    if (kind !== "saved") return { kind };
    return { kind, state: JSON.stringify({ text: this.views.get(key)?.text }) };
  }
  unload(key: string): void {
    this.views.delete(key);
    this.log.push(`unload ${short(key)}`);
  }
  view(sprout: string, project = "p1") {
    return this.views.get(keyOf({ sprout, project }));
  }
  write(sprout: string, text: string): void {
    const view = this.view(sprout);
    if (view) view.text = text;
  }
}

const short = (key: string): string => key.split("\n")[0] ?? "";

const setup = (budget = 600) => {
  const core = createFakeLifecycle({}, budget);
  const stage = new FakeStage();
  const controller = new Controller(core, stage);
  const focus = (sprout: string | null, project = "p1", field = "work") =>
    controller.show(field, project, sprout);
  return { core, stage, controller, focus };
};

describe("FR-5 switching focus", () => {
  it("keeps each sprout's views while both fit, showing only the focused one", async () => {
    const { stage, focus } = setup();
    await focus("a");
    stage.write("a", "first");
    await focus("b");
    await focus("a");
    expect(stage.view("a")).toEqual({ text: "first", shown: true });
    expect(stage.view("b")?.shown).toBe(false);
    expect(stage.log).toEqual(["open a", "open b"]);
  });

  it("restores a frozen sprout's state", async () => {
    const { stage, focus } = setup(50);
    await focus("a");
    stage.write("a", "kept");
    await focus("b");
    expect(stage.view("a")).toBeUndefined();
    await focus("a");
    expect(stage.view("a")?.text).toBe("kept");
    // The room is made before the new views.
    expect(stage.log).toEqual(["open a", "unload a", "open b", "unload b", "open a"]);
  });

  it("keeps one state per project and brings it back", async () => {
    const { stage, focus } = setup();
    await focus("a");
    stage.write("a", "one");
    await focus("a", "p2");
    expect(stage.view("a")).toBeUndefined();
    expect(stage.view("a", "p2")?.text).toBe("");
    await focus("a");
    expect(stage.view("a")?.text).toBe("one");
  });

  it("unloads the other field's sprouts", async () => {
    const { stage, focus, controller } = setup();
    await focus("a");
    await focus("b", "p1", "home");
    expect(stage.view("a")).toBeUndefined();
    expect(controller.liveCount).toBe(1);
  });
});

describe("FR-27 freezing", () => {
  it("a failing saveState keeps the view live", async () => {
    const { stage, focus, core } = setup(50);
    stage.answers.set("a", "failed");
    await focus("a");
    stage.write("a", "unsaved");
    await focus("b");
    expect(stage.view("a")?.text).toBe("unsaved");
    expect((await core.running()).find((r) => r.instance.sprout === "a")?.state).toBe("hidden");
  });

  it("a sprout without hooks is always live, in every project it was opened in", async () => {
    const { stage, focus, core } = setup(50);
    stage.answers.set("a", "no-hooks");
    await focus("a");
    stage.write("a", "here");
    await focus("a", "p2");
    expect(stage.view("a")?.text).toBe("here");
    expect(stage.view("a", "p2")?.text).toBe("");
    expect((await core.running()).some((r) => r.always_live)).toBe(true);
  });

  it("the Memory page's Freeze and Stop leave the focused sprout alone", async () => {
    const { stage, focus, controller } = setup();
    await focus("a");
    await focus("b");
    await controller.freeze(keyOf({ sprout: "b", project: "p1" }));
    await controller.stop(keyOf({ sprout: "b", project: "p1" }));
    expect(stage.view("b")).toBeDefined();
    await controller.freeze(keyOf({ sprout: "a", project: "p1" }));
    expect(stage.view("a")).toBeUndefined();
  });

  it("closing the window stores what every live view holds", async () => {
    const { stage, focus, controller, core } = setup();
    await focus("a");
    stage.write("a", "last words");
    await controller.saveAll();
    const again = new Controller(core, new FakeStage());
    await core.close({ sprout: "a", project: "p1" });
    const opening = await core.focus("work", "p1", "a");
    expect(opening.state).toBe(JSON.stringify({ text: "last words" }));
    expect(again.liveCount).toBe(0);
  });

  it("a sprout that was turned off is unloaded without being asked", async () => {
    const { stage, focus, controller } = setup();
    await focus("a");
    await focus("b");
    await controller.sync(new Map([["b", "1.0.0:main"]]));
    expect(stage.view("a")).toBeUndefined();
    expect(stage.view("b")).toBeDefined();
  });
});

describe("FR-23 parts that change", () => {
  it("makes the focused sprout's views again, keeping its state", async () => {
    const { stage, focus, controller } = setup();
    await controller.sync(new Map([["a", "1:main,sync"]]));
    await focus("a");
    stage.write("a", "kept");
    await controller.sync(new Map([["a", "1:main"]]));
    expect(stage.log).toEqual(["open a", "unload a", "open a"]);
    expect(stage.view("a")).toEqual({ text: "kept", shown: true });
    await controller.sync(new Map([["a", "1:main"]]));
    expect(stage.log).toHaveLength(3);
  });

  it("drops a hidden sprout's views until it is focused again", async () => {
    const { stage, focus, controller } = setup();
    await controller.sync(
      new Map([
        ["a", "1:main"],
        ["b", "1:main"],
      ]),
    );
    await focus("a");
    await focus("b");
    await controller.reload("a");
    expect(stage.view("a")).toBeUndefined();
    expect(stage.view("b")?.shown).toBe(true);
  });
});

/** Companion frames as plain objects: what they hold is their state. */
class FakeCompanions implements CompanionSurface {
  readonly frames = new Map<string, { text: string }>();
  has(key: string): boolean {
    return this.frames.has(key);
  }
  async save(key: string): Promise<Saved> {
    return { kind: "saved", state: JSON.stringify({ text: this.frames.get(key)?.text }) };
  }
  unload(key: string): void {
    this.frames.delete(key);
  }
}

describe("FR-48 companions are frozen on their own", () => {
  const withCompanion = () => {
    const core = createFakeLifecycle({}, 100);
    const stage = new FakeStage();
    const controller = new Controller(core, stage);
    const companions = new FakeCompanions();
    controller.attachCompanions(companions);
    return { core, stage, controller, companions };
  };

  it("freezes the hidden workbench and leaves the shown companion running", async () => {
    const { stage, controller, companions } = withCompanion();
    await controller.show("work", "p1", "graft");
    companions.frames.set("graft/changes", { text: "typing" });
    await controller.showCompanion("work", "graft", "changes");
    // Beside another sprout the companion stays shown; Graft's own workbench is what goes.
    await controller.show("work", "p1", "tend");
    expect(stage.view("graft")).toBeUndefined();
    expect(companions.frames.get("graft/changes")).toEqual({ text: "typing" });
    expect(stage.view("tend")?.shown).toBe(true);
  });

  it("freezes a hidden companion while its workbench stays live, and restores it later", async () => {
    const { stage, controller, companions } = withCompanion();
    await controller.show("work", "p1", "graft");
    companions.frames.set("graft/changes", { text: "typing" });
    await controller.showCompanion("work", "graft", "changes");
    await controller.hideCompanions();
    // Over budget with the companion the least recently used hidden view: it is saved and unloaded.
    await controller.show("work", "p1", "tend");
    await controller.show("work", "p1", "graft");
    expect(companions.frames.has("graft/changes")).toBe(false);
    expect(stage.view("graft")?.shown).toBe(true);
    // Shown again, it is given what it saved.
    const state = await controller.showCompanion("work", "graft", "changes");
    expect(JSON.parse(state ?? "{}")).toEqual({ text: "typing" });
  });

  it("stops counting a companion that left the rail", async () => {
    const { core, controller, companions } = withCompanion();
    companions.frames.set("graft/changes", { text: "" });
    await controller.showCompanion("work", "graft", "changes");
    await controller.companionGone("graft", "changes");
    expect(await core.running()).toEqual([]);
  });

  it("the Memory page can freeze and stop a hidden companion by its own row", async () => {
    const { core, controller, companions } = withCompanion();
    await controller.show("work", "p1", "graft");
    companions.frames.set("graft/changes", { text: "typing" });
    await controller.showCompanion("work", "graft", "changes");
    await controller.hideCompanions();
    const key = keyOf({ sprout: "graft", project: null, companion: "changes" });
    expect(key).not.toBe(keyOf({ sprout: "graft", project: null }));
    await controller.freeze(key);
    expect(companions.frames.has("graft/changes")).toBe(false);
    const row = (await core.running()).find((r) => r.instance.companion === "changes");
    expect(row?.state).toBe("frozen");
    await controller.stop(key);
    expect((await core.running()).some((r) => r.instance.companion === "changes")).toBe(false);
  });
});

describe("FR-5 a window-scoped sprout stays through a field switch (ADR-62)", () => {
  const withWindowSprout = () => {
    const core = createFakeLifecycle({ chat: { scope: "window" } }, 600);
    const stage = new FakeStage();
    const controller = new Controller(core, stage);
    return { core, stage, controller };
  };

  it("keeps its views, and the field it was opened under, when the window shows another field", async () => {
    const { stage, controller } = withWindowSprout();
    await controller.show("work", "p1", "chat");
    const view = stage.views.get(keyOf({ sprout: "chat", project: null }));
    if (view) view.text = "a running task";
    // The window switches to the other field and focuses another sprout there.
    await controller.show("home", "p9", "notes");
    expect(stage.views.has(keyOf({ sprout: "chat", project: null }))).toBe(true);
    expect(stage.log).toEqual(["open chat", "open notes"]);
    // It is still shown when focus comes back, under the field it started in, with no second open.
    await controller.show("home", "p9", "chat");
    expect(stage.views.get(keyOf({ sprout: "chat", project: null }))).toEqual({
      text: "a running task",
      shown: true,
    });
    expect(stage.log).toEqual(["open chat", "open notes"]);
    expect(controller.focused?.field).toBe("work");
  });

  it("stays when the new field's dock doesn't list it, and a sprout of the old field still goes", async () => {
    const { stage, controller } = withWindowSprout();
    await controller.show("work", "p1", "chat");
    await controller.show("work", "p1", "notes");
    await controller.show("home", "p9", "tasks");
    // `notes` belonged to the old field and is dropped; `chat` is the window's.
    expect(stage.log).toContain("unload notes");
    // The new field's dock lists neither.
    await controller.sync(new Map([["tasks", "1:"]]));
    expect(stage.views.has(keyOf({ sprout: "chat", project: null }))).toBe(true);
  });
});
