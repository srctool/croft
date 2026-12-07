// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import type { InstalledSprout, Installer, Review } from "../install.ts";

const stem = (path: string): string =>
  (path.split(/[/\\]/).filter(Boolean).at(-1) ?? path).replace(/\.(sprout|croft-field)$/, "");

const title = (name: string): string => `${name.charAt(0).toUpperCase()}${name.slice(1)}`;

/**
 * Sample sprouts named after the file: `notes.sprout` is signed by a new key, a name containing
 * `unsigned` isn't signed, and `broken` fails its check.
 */
export function createFakeInstaller(
  installed: Record<string, InstalledSprout[]> = {},
): Installer & { nextPick: string[] } {
  const fake: Installer & { nextPick: string[] } = {
    nextPick: ["/downloads/notes.sprout"],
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
        parts: [
          {
            id: "main",
            title: "Main",
            required: true,
            default: true,
            needs: [],
            supported: true,
            permissions: ["Read files in your project"],
            memory_mb: 40,
          },
          {
            id: "sync",
            title: "Sync",
            required: false,
            default: true,
            needs: [],
            supported: true,
            permissions: ["Connect to: example.com"],
            memory_mb: 10,
          },
        ],
        warnings: [],
        digest: path,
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
        { id: review.id, name: review.name, version: review.version, dev: review.trust === "dev" },
      ];
    },
    pick: async () => [...fake.nextPick],
    inField: async (field) => [...(installed[field] ?? [])],
    readField: async () => ({
      spec: {
        name: "Streaming kit",
        icon: "podcasts",
        color: "purple",
        purpose: "",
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
