// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Croft's look (ADR-37): Camouflage's Material skin in Atom One colors, with the Compact component
 * sizes. Every override is a `--camo-<component>-<field>` the skin reads (checked against 0.2.0).
 */

import type { CamoTheme, PartialTheme, PartialThemeSet } from "@srctool/camouflage-core";

/**
 * Small items, room around them. The heights are ADR-37's (24 px rows and chips, 32 px menu items
 * and controls); the air comes from the padding and gaps.
 */
export const COMPACT_COMPONENTS = {
  button: { height: "32px", padding: "16px" },
  iconButton: { containerSize: "28px", iconSize: "18px" },
  textField: { height: "32px", padding: "10px", iconSize: "18px" },
  searchField: { height: "32px", padding: "12px", iconSize: "18px" },
  // Lists are menus and pickers here; the file tree has its own 24 px rows.
  listItem: {
    minHeightOneLine: "32px",
    minHeightTwoLines: "44px",
    contentPadding: "12px",
    iconSize: "18px",
  },
  tree: { rowHeight: "24px", indent: "14px", iconSize: "16px" },
  tabs: { height: "32px" },
  topBar: { height: "36px" },
  chip: { height: "24px", padding: "12px", iconPadding: "8px", iconSize: "14px" },
  // Wide enough that "Open in another window" sits beside a field's name.
  menu: {
    itemHeight: "32px",
    minWidth: "320px",
    maxWidth: "360px",
    contentPadding: "6px",
    iconSize: "18px",
    shape: "10px",
  },
  dialog: { shape: "16px", padding: "24px", maxWidth: "440px", sectionGap: "16px" },
  // The divider fills the gap between two panels.
  splitPane: { thickness: "6px" },
} as const;

const text = (size: number, line: number) => ({
  size: `${size / 16}rem`,
  lineHeight: `${line / 16}rem`,
});

/** Desktop text sizes; Material's own are made for touch. */
export const COMPACT_TYPOGRAPHY = {
  bodyLarge: text(13, 18),
  bodyMedium: text(13, 18),
  bodySmall: text(11, 16),
  labelLarge: text(13, 18),
  labelMedium: text(12, 16),
  titleSmall: text(12, 16),
  titleMedium: text(13, 18),
  headlineSmall: text(17, 24),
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
  // Atom's #e06c75 is 4.38:1 on the surface; a lighter step of the same hue (ADR-37).
  error: "#e47a82",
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

/** A field's look names its theme; the provider takes a scheme. */
export function schemeFor(themeName: string | undefined): "light" | "dark" {
  return themeName === "one-light" ? "light" : "dark";
}

/**
 * Comfortable is Material's own sizes (ADR-37). The title bar and status bar keep their heights,
 * so what sits in them stays small enough.
 */
export const COMFORTABLE_COMPONENTS = {
  iconButton: { containerSize: "32px", iconSize: "20px" },
  chip: { height: "32px" },
  menu: { minWidth: "320px", maxWidth: "360px" },
  dialog: { maxWidth: "440px" },
  splitPane: { thickness: "6px" },
} as const;

/** The 8 accents in each scheme: One Dark's hues, and darker ones that stay readable on light. */
export const ACCENTS: Record<"dark" | "light", Record<string, string>> = {
  dark: {
    blue: "#61afef",
    green: "#98c379",
    red: "#e88088",
    orange: "#d19a66",
    purple: "#d291e4",
    teal: "#56b6c2",
    pink: "#e98fc0",
    gray: "#a2a9b5",
  },
  light: {
    blue: "#2a5bd7",
    green: "#2c6e1f",
    red: "#b4232f",
    orange: "#8f4b00",
    purple: "#8a1f88",
    teal: "#0a656d",
    pink: "#a01f63",
    gray: "#50525a",
  },
};

export interface LookChoice {
  readonly theme: string;
  readonly density: string;
  readonly accent: string;
  readonly font: string;
}

const ROLES = [
  "bodyLarge",
  "bodyMedium",
  "bodySmall",
  "labelLarge",
  "labelMedium",
  "titleSmall",
  "titleMedium",
  "headlineSmall",
] as const;

/** The platform's font, or the field's own with the platform's behind it. */
export function fontStack(font: string): string {
  return font ? `"${font}", system-ui, sans-serif` : "system-ui, sans-serif";
}

/** The provider's theme for a field's look. */
export function themeFor(look: LookChoice | undefined): PartialThemeSet {
  const compact = look?.density !== "comfortable";
  const typography = Object.fromEntries(
    ROLES.map((role) => [
      role,
      {
        ...(compact ? COMPACT_TYPOGRAPHY[role] : {}),
        ...(look?.font ? { family: fontStack(look.font) } : {}),
      },
    ]),
  );
  const scheme = (name: "dark" | "light") => {
    const base = name === "dark" ? oneDark : oneLight;
    const accent = look?.accent ? ACCENTS[name][look.accent] : undefined;
    return {
      colors: accent ? { ...base, primary: accent, info: accent } : base,
      components: compact ? COMPACT_COMPONENTS : COMFORTABLE_COMPONENTS,
      typography,
    } as PartialTheme<CamoTheme>;
  };
  return { light: scheme("light"), dark: scheme("dark") };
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

/** The look before a field is chosen: One Dark, compact. */
export const compactTheme: PartialThemeSet = themeFor(undefined);
