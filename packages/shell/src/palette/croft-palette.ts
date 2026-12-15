// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * H12, `mod+shift+P` (FR-10): files with no prefix, `>` commands grouped by source, `@` projects,
 * `#` fields. Drawn and driven by `camo-command-palette`; this decides what it lists.
 */

import type { CamoCommandItem, CamoCommandSource } from "@srctool/camouflage-core";
import { html, LitElement } from "lit";
import { customElement, property, query, state } from "lit/decorators.js";
import type { CommandInfo, Commands } from "../commands.ts";
import type { Core, FieldDto } from "../core.ts";
import type { Projects, ProjectsState } from "../projects.ts";
import { deepActiveElement } from "../title-bar/croft-project-menu.ts";
import { type PaletteKind, parseQuery, rank, rankFiles } from "./model.ts";

export type PaletteChoice =
  | { readonly kind: "command"; readonly id: string }
  | { readonly kind: "file"; readonly path: string }
  | { readonly kind: "project"; readonly id: string }
  | { readonly kind: "recent"; readonly path: string }
  | { readonly kind: "field"; readonly id: string };

const LIMIT = 50;

@customElement("croft-palette")
export class CroftPalette extends LitElement {
  @property({ attribute: false }) core!: Core;
  @property({ attribute: false }) projects!: Projects;
  @property({ attribute: false }) commands!: Commands;
  @property({ attribute: false }) mac = false;
  /** False until the field has a sprout: there is no project switcher to drive. */
  @property({ type: Boolean }) showProjects = true;
  @state() private sources: readonly CamoCommandSource[] = [];
  @query("camo-command-palette") private palette!: HTMLElement & { open: boolean };

  private returnTo: HTMLElement | null = null;

  async show(): Promise<void> {
    if (this.palette.open) return;
    this.returnTo = deepActiveElement();
    this.sources = await this.build();
    await this.updateComplete;
    this.palette.open = true;
  }

  private choose(choice: PaletteChoice): void {
    this.dispatchEvent(new CustomEvent("croft-palette-choice", { detail: choice }));
  }

  /** What each command needs to make sense; the others are always offered. */
  private offered(
    command: CommandInfo,
    state: ProjectsState,
    fields: readonly FieldDto[],
    field: FieldDto | null,
  ): boolean {
    if (command.id.startsWith("croft.project.") && !this.showProjects) return false;
    if (command.id === "croft.project.next") return state.open.length > 1;
    if (command.id === "croft.project.open") return field !== null && this.projects.available;
    if (command.id.startsWith("croft.project.")) return state.active !== null;
    if (command.id === "croft.field.new") return true;
    if (command.id === "croft.field.delete") return field !== null && fields.length > 1;
    if (command.id.startsWith("croft.field.")) return field !== null;
    return true;
  }

  private hint(id: string): string | undefined {
    const hints: Record<string, [mac: string, other: string]> = {
      "croft.project.next": ["⌃Tab", "Ctrl+Tab"],
      "croft.field.new": ["⌥⌘N", "Ctrl+Alt+N"],
      "croft.field.newWindow": ["⇧⌘N", "Ctrl+Shift+N"],
    };
    return hints[id]?.[this.mac ? 0 : 1];
  }

  /** A group that only answers queries of its kind. */
  private source(
    title: string,
    kind: PaletteKind,
    rows: (term: string) => Promise<CamoCommandItem[]>,
  ): CamoCommandSource {
    return {
      title,
      limit: LIMIT,
      search: async (typed) => {
        const asked = parseQuery(typed);
        return asked.kind === kind ? rows(asked.term) : [];
      },
    };
  }

  private async build(): Promise<CamoCommandSource[]> {
    const [state, fields, field, commands] = await Promise.all([
      this.projects.state(),
      this.core.fieldsList(),
      this.core.windowField(),
      this.commands.list(),
    ]);
    const offered = commands.filter((c) => this.offered(c, state, fields, field));
    // Read once per opening, and only if files are searched.
    let files: Promise<string[]> | undefined;

    const groups = [...new Set(offered.map((c) => c.source))].map((source) =>
      this.source(source, "commands", async (term) =>
        rank(
          offered.filter((c) => c.source === source),
          term,
          (c) => c.title,
        ).map((c) => {
          const shortcut = this.hint(c.id);
          return {
            id: c.id,
            title: c.title,
            ...(shortcut ? { shortcut } : {}),
            onSelect: () => this.choose({ kind: "command", id: c.id }),
          };
        }),
      ),
    );
    return [
      this.source("Files", "files", async (term) => {
        if (!state.active) return [];
        files ??= this.projects.files(state.active);
        return rankFiles(await files, term)
          .slice(0, LIMIT)
          .map((path) => {
            const slash = path.lastIndexOf("/");
            return {
              id: `file:${path}`,
              title: path.slice(slash + 1),
              ...(slash < 0 ? {} : { subtitle: path.slice(0, slash) }),
              onSelect: () => this.choose({ kind: "file", path }),
            };
          });
      }),
      ...groups,
      this.source("Projects", "projects", async (term) =>
        rank(
          [
            ...state.open.map((p) => ({ ...p, open: true })),
            ...state.recent.map((p) => ({ ...p, id: p.path, open: false })),
          ],
          term,
          (p) => p.name,
        ).map((p) => ({
          id: `project:${p.path}`,
          title: p.name,
          subtitle: p.open ? p.path : `Recent · ${p.path}`,
          onSelect: () =>
            this.choose(p.open ? { kind: "project", id: p.id } : { kind: "recent", path: p.path }),
        })),
      ),
      this.source("Fields", "fields", async (term) =>
        rank(fields, term, (f) => f.spec.name).map((f) => ({
          id: `field:${f.id}`,
          title: f.spec.name,
          icon: f.spec.icon,
          ...(f.id === field?.id ? { subtitle: "This window" } : {}),
          onSelect: () => this.choose({ kind: "field", id: f.id }),
        })),
      ),
    ];
  }

  override render() {
    return html`<camo-command-palette
      label="Command palette"
      placeholder="Search files · > commands · @ projects · # fields"
      .sources=${this.sources}
      @camo-close=${() => this.returnTo?.focus()}
    ></camo-command-palette>`;
  }
}
