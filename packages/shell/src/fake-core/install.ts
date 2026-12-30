// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { InstalledSprout, Installer, Review } from "../install.ts";
import { FAKE_PARTS } from "./sprouts.ts";

const stem = (path: string): string =>
  (path.split(/[/\\]/).filter(Boolean).at(-1) ?? path).replace(/\.(sprout|croft-field)$/, "");

const title = (name: string): string => `${name.charAt(0).toUpperCase()}${name.slice(1)}`;

/**
 * Sample sprouts named after the file: `notes.sprout` is signed by a new key, a name containing
 * `unsigned` isn't signed, and `broken` fails its check.
 */
export function createFakeInstaller(
  installed: Record<string, InstalledSprout[]> = {},
): Installer & { nextPick: string[]; nextFolder: string[] } {
  const fake: Installer & { nextPick: string[]; nextFolder: string[] } = {
    nextPick: ["/downloads/notes.sprout"],
    nextFolder: [],
    classify: async (path) => {
      if (path.endsWith(".sprout")) return "sprout";
      if (path.endsWith(".croft-field")) return "field";
      if (path.endsWith("-dev")) return "dev";
      return path.includes(".") ? "other" : "folder";
    },
    inspect: async (path) => {
      const kind = await fake.classify(path);
      if (kind !== "sprout" && kind !== "dev") {
        throw {
          code: "croft-installer-inspect-notASprout",
          message: "This isn't a Croft sprout or field.",
        };
      }
      const name = stem(path);
      if (name.includes("broken")) {
        throw {
          code: "croft-package-verify-badSignature",
          message: "The signature doesn't match the file.",
        };
      }
      const review: Review = {
        path,
        id: `acme.${name}`,
        name: title(name),
        version: "1.0.0",
        change: "new",
        from: null,
        trust: kind === "dev" ? "dev" : name.includes("unsigned") ? "unsigned" : "new",
        key: name.includes("unsigned") ? null : "RWQsampleKey",
        size: 2 * 1024 * 1024,
        parts: FAKE_PARTS,
        warnings: [],
        icon: null,
        digest: path,
        adds_computer: false,
      };
      return review;
    },
    install: async (field, review, choice) => {
      if (review.trust === "unsigned" && !choice.unsigned) {
        throw { code: "croft-package-verify-unsigned", message: "This sprout isn't signed." };
      }
      const rest = (installed[field] ?? []).filter((s) => s.id !== review.id);
      installed[field] = [
        ...rest,
        {
          id: review.id,
          name: review.name,
          version: review.version,
          dev: review.trust === "dev",
          parts: [...choice.parts],
        },
      ];
    },
    pick: async () => [...fake.nextPick],
    pickFolder: async () => [...fake.nextFolder],
    inField: async (field) => [...(installed[field] ?? [])],
    readField: async () => ({
      spec: {
        name: "Streaming kit",
        icon: "podcasts",
        color: "purple",
        purpose: "",
        mode: "project",
        look: {
          skin: "material",
          density: "compact",
          theme: "one-dark",
          keymap: "default",
          accent: "",
          font: "",
        },
      },
      sprouts: [{ id: "acme.notes", parts: ["main"] }],
    }),
  };
  return fake;
}
