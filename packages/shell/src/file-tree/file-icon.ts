// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** Which icon a file gets, from its name. */

const BY_NAME: Record<string, string> = {
  "cargo.toml": "deployed_code",
  "package.json": "deployed_code",
  "package-lock.json": "lock",
  "pnpm-lock.yaml": "lock",
  license: "license",
  "license.md": "license",
  makefile: "terminal",
  dockerfile: "deployed_code",
};

const EXTENSIONS: Record<string, string> = {
  code: "rs ts tsx jsx kt kts java swift go py rb c h cpp hpp cs dart sql php lua zig",
  javascript: "js mjs cjs",
  html: "html htm vue svelte",
  css: "css scss sass less",
  data_object: "json jsonc toml yaml yml xml",
  article: "md mdx rst adoc",
  description: "txt log",
  image: "png jpg jpeg gif webp svg ico bmp avif",
  movie: "mp4 mov mkv webm avi",
  music_note: "mp3 wav flac ogg m4a",
  terminal: "sh bash zsh fish ps1 bat cmd",
  picture_as_pdf: "pdf",
  folder_zip: "zip tar gz tgz xz bz2 7z rar sprout",
  table: "csv tsv xlsx",
  font_download: "ttf otf woff woff2",
  lock: "lock",
};

const BY_EXTENSION = new Map(
  Object.entries(EXTENSIONS).flatMap(([icon, list]) =>
    list.split(" ").map((ext) => [ext, icon] as const),
  ),
);

export function fileIcon(name: string): string {
  const lower = name.toLowerCase();
  const named = BY_NAME[lower];
  if (named) return named;
  const dot = lower.lastIndexOf(".");
  const extension = dot > 0 ? lower.slice(dot + 1) : "";
  // `.gitignore`, `.nvmrc` and friends are configuration.
  return BY_EXTENSION.get(extension) ?? (lower.startsWith(".") ? "settings" : "draft");
}
