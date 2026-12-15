// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { describe, expect, it } from "vitest";
import { FAKE_PARTS } from "../fake-core/sprouts.ts";
import { asked, publisher, signer } from "./model.ts";

describe("FR-21 the permission list follows the chosen parts", () => {
  it("lists only what the chosen parts ask, marking what is new", () => {
    expect(asked(FAKE_PARTS, ["main"], ["main", "sync"])).toEqual([
      { text: "Read files in your project", added: false },
      { text: "Connect to: example.com", added: true },
    ]);
    expect(asked(FAKE_PARTS, ["main", "sync"], ["main"])).toEqual([
      { text: "Read files in your project", added: false },
    ]);
    expect(asked(FAKE_PARTS, [], ["main"])).toEqual([
      { text: "Read files in your project", added: true },
    ]);
  });

  it("says who made a sprout as far as Croft knows", () => {
    expect(signer({ dev: true, key: null })).toBe("Dev folder");
    expect(signer({ dev: false, key: null })).toBe("Not signed");
    expect(signer({ dev: false, key: "RWQ1234567890abcdef" })).toBe("Signed with RWQ123456789…");
    expect(publisher("srctool.graft")).toBe("srctool");
  });
});
