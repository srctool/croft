// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The shared file tree of the active project (FR-4). A sprout's workbench shows it, hides it, or
 * replaces it with its own side view (slot `replacement`); the selection is the project's and
 * survives all three.
 */

import type { CamoTreeNode } from "@srctool/camouflage-core";
import { css, html, LitElement, nothing, type PropertyValues } from "lit";
import { customElement, property, state } from "lit/decorators.js";
import { keyed } from "lit/directives/keyed.js";
import type { ProjectInfo, Projects, TreeEntry } from "../projects.ts";
import { type Decorate, treeNodes } from "./nodes.ts";

export type TreeMode = "show" | "hide" | "replace";

interface Loaded {
  readonly id: string;
  readonly folders: ReadonlyMap<string, readonly TreeEntry[]>;
  readonly expanded: ReadonlySet<string>;
  readonly selection: ReadonlySet<string>;
}

@customElement("croft-file-tree")
export class CroftFileTree extends LitElement {
  static override styles = css`
    :host {
      display: flex;
      flex-direction: column;
      min-height: 0;
      overflow: auto;
      box-sizing: border-box;
      padding: 4px 6px 12px;
      --camo-tree-row-height: 24px;
      --camo-tree-indent: 14px;
      --camo-tree-icon-size: 16px;
    }
    :host([mode="hide"]) {
      display: none;
    }
    h2 {
      margin: 0;
      padding: 8px 8px 8px;
      font-size: 11px;
      letter-spacing: 0.06em;
      text-transform: uppercase;
      font-weight: 600;
      color: var(--camo-color-on-surface-variant);
    }
    p {
      margin: 8px;
    }
  `;

  @property({ attribute: false }) projects!: Projects;
  @property({ attribute: false }) project: ProjectInfo | null = null;
  @property({ reflect: true }) mode: TreeMode = "show";
  @property({ attribute: false }) decorate?: Decorate;
  @state() private loaded: Loaded | null = null;
  @state() private failed = false;
  /** Settles when the project last asked for has been read. */
  private ready: Promise<void> = Promise.resolve();

  override willUpdate(changed: PropertyValues): void {
    const before = changed.get("project") as ProjectInfo | null | undefined;
    if (changed.has("project") && before?.id !== this.project?.id) this.ready = this.load();
  }

  override updated(changed: PropertyValues): void {
    // Whoever lays the tree out has to know when it takes no space.
    if (changed.has("mode")) {
      this.dispatchEvent(new CustomEvent("croft-tree-mode", { detail: this.mode }));
    }
  }

  /** Reads the active project's root and the folders that were open when it was last shown. */
  private async load(): Promise<void> {
    const id = this.project?.id;
    this.loaded = null;
    this.failed = false;
    if (!id) return;
    performance.mark("croft:project-switch");
    try {
      const saved = await this.projects.treeState(id);
      const folders = new Map([["", await this.projects.list(id, "")]]);
      // Parents sort before their children, and a folder that is gone is skipped.
      for (const folder of [...saved.expanded].sort()) {
        const entries = await this.projects.list(id, folder).catch(() => null);
        if (entries) folders.set(folder, entries);
      }
      // Another switch may have happened while this one was reading.
      if (this.project?.id !== id) return;
      this.loaded = {
        id,
        folders,
        expanded: new Set(saved.expanded.filter((f) => folders.has(f))),
        selection: new Set(saved.selection),
      };
      await this.updateComplete;
      performance.measure("croft:project-restored", "croft:project-switch");
    } catch (error) {
      console.error("croft: couldn't read the project's files", error);
      this.failed = true;
    }
  }

  /** Selects a file, opening the folders above it. */
  async reveal(path: string): Promise<void> {
    const id = this.project?.id;
    if (!id) return;
    await this.ready;
    if (this.loaded?.id !== id) return;
    const folders = new Map(this.loaded.folders);
    const expanded = new Set(this.loaded.expanded);
    const parts = path.split("/").slice(0, -1);
    for (let depth = 1; depth <= parts.length; depth++) {
      const folder = parts.slice(0, depth).join("/");
      if (!folders.has(folder)) folders.set(folder, await this.projects.list(id, folder));
      expanded.add(folder);
    }
    if (this.loaded?.id !== id) return;
    this.loaded = { id, folders, expanded, selection: new Set([path]) };
    this.save();
  }

  private save(): void {
    const loaded = this.loaded;
    if (!loaded) return;
    void this.projects.saveTreeState(loaded.id, {
      selection: [...loaded.selection],
      expanded: [...loaded.expanded],
    });
  }

  private async loadFolder(node: CamoTreeNode): Promise<void> {
    const id = this.loaded?.id;
    if (!id) return;
    const entries = await this.projects.list(id, node.key).catch(() => []);
    if (this.loaded?.id !== id) return;
    this.loaded = { ...this.loaded, folders: new Map(this.loaded.folders).set(node.key, entries) };
  }

  private keys(name: "expanded" | "selection", keys: readonly string[]): void {
    if (!this.loaded) return;
    this.loaded = { ...this.loaded, [name]: new Set(keys) };
    this.save();
    if (name === "selection") {
      this.dispatchEvent(
        new CustomEvent("croft-selection-changed", {
          detail: [...keys],
          bubbles: true,
          composed: true,
        }),
      );
    }
  }

  override render() {
    if (this.mode === "replace") return html`<slot name="replacement"></slot>`;
    if (!this.project) return nothing;
    const loaded = this.loaded;
    return html`<h2>${this.project.name}</h2>
      ${this.failed ? html`<p role="alert">Couldn’t read this folder.</p>` : nothing}
      ${
        loaded && loaded.folders.get("")?.length === 0
          ? html`<p>This folder is empty.</p>`
          : nothing
      }
      ${
        loaded
          ? keyed(
              loaded.id,
              html`<camo-tree
                caption=${`Files of ${this.project.name}`}
                speed-search="filter"
                .nodes=${treeNodes(loaded.folders, "", this.decorate)}
                .expanded=${loaded.expanded}
                .selected=${loaded.selection}
                @camo-expanded-change=${(e: CustomEvent<{ keys: string[] }>) =>
                  this.keys("expanded", e.detail.keys)}
                @camo-selected-change=${(e: CustomEvent<{ keys: string[] }>) =>
                  this.keys("selection", e.detail.keys)}
                @camo-load-children=${(e: CustomEvent<{ node: CamoTreeNode }>) =>
                  void this.loadFolder(e.detail.node)}
              ></camo-tree>`,
            )
          : nothing
      }`;
  }
}
