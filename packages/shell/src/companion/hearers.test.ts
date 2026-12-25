// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { describe, expect, it } from "vitest";
import { Hearers } from "./hearers.ts";

describe("Hearers", () => {
  it("FR-40 only the views that subscribed to a topic hear it", () => {
    const hearers = new Hearers<string>();
    hearers.subscribe("a", "fs.changed");
    hearers.subscribe("b", "project.activated");
    expect(hearers.listening(["a", "b", "c"], "fs.changed")).toEqual(["a"]);
    expect(hearers.listening(["a", "b", "c"], "project.activated")).toEqual(["b"]);
    expect(hearers.listening(["a", "b", "c"], "nothing")).toEqual([]);
  });

  it("FR-40 a view that unsubscribed or is gone hears nothing more", () => {
    const hearers = new Hearers<string>();
    hearers.subscribe("a", "x");
    hearers.subscribe("b", "x");
    hearers.unsubscribe("a", "x");
    expect(hearers.listening(["a", "b"], "x")).toEqual(["b"]);
    hearers.drop("b");
    expect(hearers.listening(["a", "b"], "x")).toEqual([]);
  });
});
