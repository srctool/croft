// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The shell's side of `croft-core::broker`: the run-time prompt (H18) and what Settings ›
 * Permissions reads and changes. Typed commands and one event in the app.
 */

export type PermissionAnswer = "once" | "session" | "always" | "no";

export interface PermissionAsk {
  readonly id: number;
  /** The sprout's name. */
  readonly sprout: string;
  readonly permission: string;
  /** The program, host or file name. */
  readonly subject: string | null;
  /** An executable or script type: it can't be allowed for later. */
  readonly once_only: boolean;
}

export interface Grant {
  readonly sprout: string;
  readonly project: string;
  readonly what: string;
  readonly words: string;
  /** Given in the project on screen. */
  readonly here: boolean;
}

export interface PermissionsPage {
  /** Whether the project on screen is trusted; `null` without one. */
  readonly trusted: boolean | null;
  readonly sprouts: readonly {
    readonly id: string;
    readonly name: string;
    readonly permissions: readonly string[];
    readonly grants: readonly Grant[];
  }[];
}

export interface Permissions {
  page(field: string, project: string | null): Promise<PermissionsPage>;
  trust(project: string, trusted: boolean): Promise<void>;
  revoke(grant: Grant): Promise<void>;
  answer(id: number, answer: PermissionAnswer): Promise<void>;
  /** Calls `handler` for each question this window should ask. */
  watch(handler: (ask: PermissionAsk) => void): Promise<void>;
}

/** The question in plain words. */
export function question({ sprout, permission, subject }: PermissionAsk): string {
  if (permission === "network") return `${sprout} wants to connect to ${subject}.`;
  if (permission === "process") return `${sprout} wants to run ${subject}.`;
  if (permission === "process.cwd") return `${sprout} wants to run a program in ${subject}.`;
  if (permission === "projects.open") return `${sprout} wants to open ${subject} as a project.`;
  if (permission === "fs.copy") return `${sprout} wants to copy a file to ${subject}.`;
  if (permission === "system.open") {
    return `${sprout} wants to open ${subject} in its default app.`;
  }
  return `${sprout} asks for ${permission}.`;
}

const bindings = () => import("./bindings.ts");
const commands = async () => (await bindings()).commands;

/** `label` is this window's, so a question is asked in one window only. */
export function appPermissions(label: string): Permissions {
  return {
    page: async (field, project) => (await commands()).permissionsPage(field, project),
    trust: async (project, trusted) => {
      await (await commands()).permissionsTrust(project, trusted);
    },
    revoke: async (grant) => {
      await (await commands()).permissionsRevoke(grant.sprout, grant.project, grant.what);
    },
    answer: async (id, answer) => {
      await (await commands()).permissionsAnswer(id, answer);
    },
    watch: async (handler) => {
      await (await bindings()).events.permissionAsked.listen(({ payload }) => {
        if (payload.window === label) {
          handler({ ...payload, subject: payload.subject ?? null });
        }
      });
    },
  };
}
