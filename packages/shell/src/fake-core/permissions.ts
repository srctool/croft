// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { Grant, PermissionAnswer, PermissionAsk, Permissions } from "../permissions.ts";

export interface FakePermissions extends Permissions {
  /** Plays a sprout asking. */
  ask(ask: PermissionAsk): void;
  readonly answers: [number, PermissionAnswer][];
}

/** One sprout with one kept grant, for `pnpm shell:dev` and the browser tests. */
export function createFakePermissions(): FakePermissions {
  const trusted = new Set<string>();
  let grants: Grant[] = [
    {
      sprout: "acme.pollen",
      project: "demo",
      what: "network:api.example.com",
      words: "Connect to api.example.com",
      here: false,
    },
  ];
  const answers: [number, PermissionAnswer][] = [];
  let handler: (ask: PermissionAsk) => void = () => {};
  return {
    answers,
    ask: (ask) => handler(ask),
    page: async (_field, project) => ({
      trusted: project ? trusted.has(project) : null,
      sprouts: [
        {
          id: "acme.pollen",
          name: "Pollen",
          permissions: ["Read files in your project"],
          grants,
        },
      ],
    }),
    trust: async (project, yes) => {
      if (yes) trusted.add(project);
      else trusted.delete(project);
    },
    revoke: async (grant) => {
      grants = grants.filter((g) => g.what !== grant.what || g.sprout !== grant.sprout);
    },
    answer: async (id, answer) => {
      answers.push([id, answer]);
    },
    watch: async (next) => {
      handler = next;
    },
  };
}
