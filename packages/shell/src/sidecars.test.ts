// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { describe, expect, it } from "vitest";
import { recoveryPanel, type SidecarState, type SidecarStatus } from "./sidecars.ts";

const at = (state: SidecarState, retryInMs: number | null = null): SidecarStatus => ({
  field: "f",
  sprout: "acme.clock",
  state,
  attempt: retryInMs === null ? null : 1,
  retryInMs,
});

describe("the recovery panel (FR-12)", () => {
  it("FR-12 shows nothing while the helper sleeps or runs", () => {
    expect(recoveryPanel("Clock", undefined)).toBeNull();
    expect(recoveryPanel("Clock", at("sleeping"))).toBeNull();
    expect(recoveryPanel("Clock", at("running"))).toBeNull();
  });

  it("FR-12 a crashed part shows Restart, Show log and Turn the part off", () => {
    const panel = recoveryPanel("Clock", at("crashed"));
    expect(panel?.role).toBe("alert");
    expect(panel?.actions).toEqual([
      { id: "restart", label: "Restart" },
      { id: "show-log", label: "Show log" },
      { id: "turn-off", label: "Turn the part off" },
    ]);
  });

  it("FR-12 says when Croft will try again, in whole seconds and never 0", () => {
    expect(recoveryPanel("Clock", at("restarting", 2400))?.message).toContain("in 3 s");
    expect(recoveryPanel("Clock", at("restarting", 10))?.message).toContain("in 1 s");
    expect(recoveryPanel("Clock", at("restarting", 2400))?.role).toBe("status");
  });

  it("FR-12 a helper that was turned off can be turned on again", () => {
    const panel = recoveryPanel("Clock", at("off"));
    expect(panel?.actions.map((a) => a.label)).toEqual(["Turn on", "Show log"]);
    expect(panel?.actions[0]?.id).toBe("restart");
  });
});
