// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Croft's look (ADR-37): Camouflage's Material skin in Atom One colors, with the Compact component
 * sizes. Every override is a `--camo-<component>-<field>` the skin reads (checked against 0.2.0).
 */

import type { CamoTheme, PartialTheme, PartialThemeSet } from "@srctool/camouflage-core";

export const COMPACT_COMPONENTS = {
  button: { height: "32px" },
  iconButton: { containerSize: "28px", iconSize: "18px" },
  textField: { height: "32px" },
  listItem: { minHeightOneLine: "24px" },
  tree: { rowHeight: "24px" },
  tabs: { height: "32px" },
  topBar: { height: "36px" },
  chip: { height: "24px" },
  // Wide enough that "Open in another window" sits beside a field's name.
  menu: { itemHeight: "32px", minWidth: "320px", maxWidth: "360px" },
  dialog: { shape: "16px", padding: "24px" },
} as const;

const oneDark = {
  surface: "#282c34",
  surfaceContainerLowest: "#1e2127",
  surfaceContainerLow: "#21252b",
  surfaceContainer: "#21252b",
  surfaceContainerHigh: "#2c313a",
  surfaceContainerHighest: "#333842",
  outline: "#3e4451",
  outlineVariant: "#181a1f",
  onSurface: "#d7dae0",
  onSurfaceVariant: "#abb2bf",
  primary: "#61afef",
  onPrimary: "#1e2127",
  secondaryContainer: "#3e4451",
  onSecondaryContainer: "#d7dae0",
  tertiary: "#c678dd",
  error: "#e06c75",
  onError: "#1e2127",
  warning: "#e5c07b",
  info: "#61afef",
};

// One Light on the same mapping; text colors are a step darker where Atom's own fail WCAG AA.
const oneLight = {
  surface: "#fafafa",
  surfaceContainerLowest: "#ffffff",
  surfaceContainerLow: "#f0f0f1",
  surfaceContainer: "#f0f0f1",
  surfaceContainerHigh: "#e5e5e6",
  surfaceContainerHighest: "#dbdbdc",
  outline: "#c8c8c9",
  outlineVariant: "#dbdbdc",
  onSurface: "#24262c",
  onSurfaceVariant: "#50525a",
  primary: "#2a5bd7",
  onPrimary: "#ffffff",
  secondaryContainer: "#dbdbdc",
  onSecondaryContainer: "#24262c",
  tertiary: "#8a1f88",
  error: "#b4232f",
  onError: "#ffffff",
  warning: "#855a00",
  info: "#2a5bd7",
};

const theme = (colors: typeof oneDark): PartialTheme<CamoTheme> =>
  ({ colors, components: COMPACT_COMPONENTS }) as PartialTheme<CamoTheme>;

export const compactTheme: PartialThemeSet = { light: theme(oneLight), dark: theme(oneDark) };

/** A field's look names its theme; the provider takes a scheme. */
export function schemeFor(themeName: string | undefined): "light" | "dark" {
  return themeName === "one-light" ? "light" : "dark";
}

/** The 8 field colors of `croft_core::fields`, in One Dark's hues. */
export const FIELD_COLORS: Record<string, string> = {
  blue: "#61afef",
  green: "#98c379",
  red: "#e06c75",
  orange: "#d19a66",
  purple: "#c678dd",
  teal: "#56b6c2",
  pink: "#e583b8",
  gray: "#828997",
};
