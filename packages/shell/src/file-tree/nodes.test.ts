// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import { createFakeProjects } from "../fake-core/projects.ts";
import { fileIcon } from "./file-icon.ts";
import { treeNodes } from "./nodes.ts";

test("FR-4 loaded folders nest, others wait to be loaded, files are leaves", async () => {
  const projects = createFakeProjects();
  const loaded = new Map([
    ["", await projects.list("p", "")],
    ["src", await projects.list("p", "src")],
  ]);
  const [docs, src, readme] = treeNodes(loaded, "", (path) =>
    path === "src/lib.rs" ? "M" : undefined,
  );
  expect(docs).toMatchObject({ key: "docs", hasChildren: true });
  expect(docs?.children).toBeUndefined();
  expect(src?.children?.map((n) => n.label)).toEqual(["lib.rs M", "main.rs"]);
  expect(readme?.children).toBeNull();
});

test.each([
  ["main.rs", "code"],
  ["index.MJS", "javascript"],
  ["notes.md", "article"],
  ["Cargo.toml", "deployed_code"],
  ["settings.toml", "data_object"],
  ["Cargo.lock", "lock"],
  [".gitignore", "settings"],
  ["photo.PNG", "image"],
  ["LICENSE", "license"],
  ["noextension", "draft"],
])("FR-4 %s gets the %s icon", (name, icon) => {
  expect(fileIcon(name)).toBe(icon);
});

test("FR-4 folders show open or closed, files their type", async () => {
  const loaded = new Map([["", await createFakeProjects().list("p", "")]]);
  expect(treeNodes(loaded).map((n) => n.icon)).toEqual([
    ["folder_open", "folder"],
    ["folder_open", "folder"],
    "article",
  ]);
});
