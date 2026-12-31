// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import { createFakeSettingsButtons } from "../fake-core/settings-buttons.ts";
import { createFakeUsage } from "../fake-core/usage.ts";
import { ACCENTS, FIELD_COLORS, themeFor } from "../theme/compact.ts";
import { bySprout, formatBytes, GROUPS, LATER } from "./model.ts";

/** WCAG relative luminance of `#rrggbb`. */
function luminance(hex: string): number {
  const [r, g, b] = [1, 3, 5].map((at) => {
    const c = Number.parseInt(hex.slice(at, at + 2), 16) / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  }) as [number, number, number];
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a: string, b: string): number {
  const [high, low] = [luminance(a), luminance(b)].sort((x, y) => y - x) as [number, number];
  return (high + 0.05) / (low + 0.05);
}

const colors = (scheme: "dark" | "light", accent: string) =>
  themeFor({ theme: "", density: "compact", accent, font: "" })[scheme]?.colors as Record<
    string,
    string
  >;

const TEXT_ON: readonly [text: string, surface: string][] = [
  ["onSurface", "surface"],
  ["onSurface", "surfaceContainerHigh"],
  ["onSurfaceVariant", "surface"],
  ["onSurfaceVariant", "surfaceContainerLow"],
  ["onSurfaceVariant", "surfaceContainerHigh"],
  ["onSecondaryContainer", "secondaryContainer"],
  ["onPrimary", "primary"],
  ["onError", "error"],
  ["primary", "surface"],
  ["error", "surface"],
];

test.each(["dark", "light"] as const)("NFR-8 contrast is 4.5:1 in the %s theme", (scheme) => {
  const bad: string[] = [];
  for (const accent of ["", ...Object.keys(FIELD_COLORS)]) {
    const c = colors(scheme, accent);
    for (const [text, surface] of TEXT_ON) {
      const ratio = contrast(c[text] ?? "", c[surface] ?? "");
      if (ratio < 4.5) bad.push(`${accent || "theme"} ${text}/${surface} ${ratio.toFixed(2)}`);
    }
  }
  expect(bad).toEqual([]);
});

test("FR-11 every field color is an accent in both schemes", () => {
  for (const scheme of ["dark", "light"] as const) {
    expect(Object.keys(ACCENTS[scheme])).toEqual(Object.keys(FIELD_COLORS));
  }
});

test("FR-11 density, accent and font change the theme", () => {
  const compact = themeFor({ theme: "one-dark", density: "compact", accent: "", font: "" });
  const roomy = themeFor({
    theme: "one-dark",
    density: "comfortable",
    accent: "green",
    font: "Inter",
  });
  const parts = (set: typeof compact) =>
    set.dark as unknown as {
      components: Record<string, Record<string, string>>;
      typography: Record<string, Record<string, string>>;
      colors: Record<string, string>;
    };
  expect(parts(compact).components.tree?.rowHeight).toBe("24px");
  expect(parts(roomy).components.tree).toBeUndefined();
  expect(parts(roomy).typography.bodyLarge?.size).toBeUndefined();
  expect(parts(roomy).typography.bodyLarge?.family).toContain('"Inter"');
  expect(parts(roomy).colors.primary).toBe(ACCENTS.dark.green);
});

test("FR-11 the pages are the settings map, and each unbuilt one says what will be there", () => {
  expect(GROUPS.map((g) => g.title)).toEqual(["This field", "Croft"]);
  const built = [
    "look",
    "keymap",
    "integrations",
    "sprouts",
    "permissions",
    "options",
    "appearance",
    "storage",
    "memory",
    "agents",
    "about",
  ];
  for (const [page] of GROUPS.flatMap((g) => g.pages)) {
    expect(built.includes(page) || Boolean(LATER[page])).toBe(true);
  }
});

test("FR-11 sizes are written in the largest unit that fits", () => {
  expect([0, 900, 2048, 5 * 1024 ** 2, 3.5 * 1024 ** 3].map(formatBytes)).toEqual([
    "0 B",
    "900 B",
    "2.0 KB",
    "5.0 MB",
    "3.5 GB",
  ]);
});

test("FR-11 clearing a cache and removing a rollback version change the numbers", async () => {
  const usage = createFakeUsage();
  await usage.clearCache("srctool.graft");
  await usage.removePrevious("srctool.graft");
  await usage.clearTools();
  const storage = await usage.storage();
  expect(storage.sprouts[0]).toMatchObject({ cache: 0, previous_version: null });
  expect(storage.tool_cache).toBe(0);
});

test("FR-11 a sprout's buttons are listed with their status text, and pressing runs its command", async () => {
  const fake = createFakeSettingsButtons();
  const [button] = await fake.list("f1");
  expect(button).toMatchObject({
    label: "Download ffmpeg",
    command: "acme.keeper.download",
    status: "Not installed",
  });
  await fake.press("f1", button?.command ?? "");
  expect(fake.pressed).toEqual([["f1", "acme.keeper.download"]]);
  // The sprout writes the setting; the next read shows its text.
  fake.setStatus("Installed 7.1");
  expect((await fake.list("f1"))[0]?.status).toBe("Installed 7.1");
});

test("FR-11 buttons are grouped by sprout, in the order the sprouts appear", () => {
  const b = (sprout: string, id: string) => ({
    sprout,
    sprout_name: sprout,
    id,
    label: id,
    command: `${sprout}.${id}`,
    status: null,
  });
  expect(bySprout([b("a", "1"), b("b", "1"), b("a", "2")]).map((g) => g.map((x) => x.id))).toEqual([
    ["1", "2"],
    ["1"],
  ]);
  expect(bySprout([])).toEqual([]);
});

test("FR-11 a sprout's settings of each kind are listed, saved when they fit and refused when not", async () => {
  const fake = createFakeSettingsButtons();
  const items = await fake.items("f1");
  expect(items.map((i) => [i.key, i.kind, i.value])).toEqual([
    ["fontSize", "number", "13"],
    ["shell", "choice", '"zsh"'],
    ["ligatures", "switch", "false"],
  ]);
  await fake.set("f1", "acme.keeper", "fontSize", "16");
  await fake.set("f1", "acme.keeper", "shell", '"bash"');
  expect(fake.saved).toEqual([
    ["acme.keeper", "fontSize", "16"],
    ["acme.keeper", "shell", '"bash"'],
  ]);
  expect((await fake.items("f1"))[0]?.value).toBe("16");
  await expect(fake.set("f1", "acme.keeper", "fontSize", "99")).rejects.toThrow("range");
  await expect(fake.set("f1", "acme.keeper", "shell", '"fish"')).rejects.toThrow("choices");
  await expect(fake.set("f1", "acme.keeper", "nope", "1")).rejects.toThrow("declared");
});

import { filterGroups, parseSettingsLink } from "./model.ts";

test("FR-65 the search finds a page by its name or by what it is about", () => {
  const ids = (q: string) => filterGroups(q).flatMap((g) => g.pages.map(([id]) => id));
  expect(ids("")).toContain("look");
  expect(ids("keyboard")).toEqual(["keymap"]);
  expect(ids("DARK theme")).toEqual(["look"]);
  expect(ids("memory")).toEqual(["memory"]);
  expect(ids("zzz")).toEqual([]);
});

test("FR-65 a settings link names a page, and anything else is refused", () => {
  expect(parseSettingsLink("croft://settings/keymap")).toBe("keymap");
  expect(parseSettingsLink("memory")).toBe("memory");
  expect(parseSettingsLink("croft://settings/nope")).toBeNull();
  expect(parseSettingsLink("croft://projects/keymap")).toBeNull();
});
