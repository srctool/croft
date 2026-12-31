// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The shell's side of `croft-core::companions` (FR-48, ADR-52 to ADR-54): the rail at the right
 * edge, the companion area beside the focused sprout, and the integrations between sprouts.
 */

export interface Companion {
  /** `sprout/id`. */
  readonly key: string;
  readonly sprout: string;
  readonly sprout_name: string;
  readonly version: string;
  readonly title: string;
  readonly entry: string;
  /** The sprout's icon and color tile art (SVG source), or `null` to draw its initial. */
  readonly icon: string | null;
  readonly icon_art: string | null;
  /** The companion's own one-colour glyph (SVG source), if it declared one. */
  readonly glyph: string | null;
}

export interface CompanionsView {
  /** One rail icon each. */
  readonly rail: readonly Companion[];
  /** The one that shows beside the focused sprout now. */
  readonly shown: string | null;
  readonly keep_open: boolean;
  readonly mode: "docked" | "collapsed";
  readonly width: number | null;
  readonly last: string | null;
}

export type CompanionChange =
  | { readonly kind: "toggle"; readonly key: string }
  | { readonly kind: "keep_open"; readonly on: boolean }
  | { readonly kind: "mode"; readonly mode: "docked" | "collapsed" }
  | { readonly kind: "width"; readonly width: number };

export interface Integration {
  readonly provider: string;
  readonly provider_name: string;
  readonly partner: string;
  readonly partner_name: string;
  readonly interface: string;
  readonly on: boolean;
}

export interface Companions {
  view(field: string, project: string | null, focused: string | null): Promise<CompanionsView>;
  change(
    field: string,
    project: string | null,
    focused: string | null,
    change: CompanionChange,
  ): Promise<CompanionsView>;
  integrations(field: string): Promise<Integration[]>;
  setIntegration(field: string, provider: string, partner: string, on: boolean): Promise<void>;
}

export const NONE: CompanionsView = {
  rail: [],
  shown: null,
  keep_open: false,
  mode: "docked",
  width: null,
  last: null,
};

/** The width the area opens at, and how far it can be dragged (core: `WIDTH_LIMITS`). */
export const WIDTH = { initial: 360, min: 200, max: 800 } as const;

const commands = async () => (await import("./bindings.ts")).commands;

export const appCompanions: Companions = {
  view: async (field, project, focused) =>
    (await (await commands()).companionsView(field, project, focused)) as CompanionsView,
  change: async (field, project, focused, change) =>
    (await (await commands()).companionsChange(field, project, focused, change)) as CompanionsView,
  integrations: async (field) => (await commands()).integrationsList(field),
  setIntegration: async (field, provider, partner, on) => {
    await (await commands()).integrationsSet(field, provider, partner, on);
  },
};

/** A browser has no sprouts to offer: an empty rail, so nothing is drawn. */
export function createFakeCompanions(): Companions {
  return {
    view: async () => NONE,
    change: async () => NONE,
    integrations: async () => [],
    setIntegration: async () => {},
  };
}
