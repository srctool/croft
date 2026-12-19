// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The shell's side of `croft-core::menu` (FR-47, ADR-51). The core builds the menu for the field
 * and the focused sprout. On macOS the host makes it the menu bar; elsewhere the title bar draws
 * it from this model (a ≡ button, and `Alt` for a row).
 */

export interface MenuItem {
  /** `command`, `separator` or `submenu`. */
  readonly kind: string;
  readonly id: string | null;
  readonly title: string;
  /** The key as the keymap writes it (`mod+alt+p`). */
  readonly key: string | null;
  readonly enabled: boolean;
  readonly checked: boolean | null;
  readonly items: readonly MenuItem[];
}

export interface Menu {
  readonly id: string;
  readonly title: string;
  readonly items: readonly MenuItem[];
}

export interface AppMenu {
  /** The menu for the field and the focused sprout; on macOS the host also shows it natively. */
  sync(field: string, sprout: string | null, hasProject: boolean): Promise<Menu[]>;
  /** An item was chosen: the host delivers a sprout's, and answers Croft's own through `watch`. */
  run(field: string, id: string): Promise<void>;
  /** Calls `handler` with the id of a Croft item chosen in the native menu or by `run`. */
  watch(handler: (id: string) => void): Promise<void>;
}

const bindings = () => import("./bindings.ts");
const commands = async () => (await bindings()).commands;

export const appMenu: AppMenu = {
  sync: async (field, sprout, hasProject) => (await commands()).menuSync(field, sprout, hasProject),
  run: async (field, id) => {
    await (await commands()).menuRun(field, id);
  },
  watch: async (handler) => {
    await (await bindings()).events.menuAction.listen(({ payload }) => handler(payload.id));
  },
};

const item = (id: string, title: string, key: string | null = null): MenuItem => ({
  kind: "command",
  id,
  title,
  key,
  enabled: true,
  checked: null,
  items: [],
});

/** What a browser shows, so the title bar can be seen without the app. */
export function createFakeMenu(): AppMenu {
  const handlers: ((id: string) => void)[] = [];
  const bar: Menu[] = [
    {
      id: "file",
      title: "File",
      items: [
        item("croft.field.newWindow", "New Window with Field…", "mod+shift+n"),
        item("croft.field.new", "New Field…", "mod+alt+n"),
        item("croft.project.open", "Open Folder…"),
        item("croft.settings.open", "Settings…", "mod+,"),
      ],
    },
    { id: "edit", title: "Edit", items: [] },
    {
      id: "view",
      title: "View",
      items: [item("croft.palette.open", "Command Palette…", "mod+shift+p")],
    },
    {
      id: "go",
      title: "Go",
      items: [
        item("croft.sprout.next", "Next Sprout", "mod+alt+]"),
        item("croft.project.quickSwitch", "Projects…", "mod+p"),
      ],
    },
    { id: "window", title: "Window", items: [item("croft.window.close", "Close Window")] },
    { id: "help", title: "Help", items: [item("croft.settings.keymap", "Keyboard Shortcuts")] },
  ];
  return {
    sync: async () => bar,
    run: async (_field, id) => {
      for (const handler of handlers) handler(id);
    },
    watch: async (handler) => {
      handlers.push(handler);
    },
  };
}
