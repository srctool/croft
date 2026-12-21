// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import assert from "node:assert/strict";
import { test } from "node:test";
import { frameSelector, type PageLike, resolve, UiError } from "./target.js";

/** A page that says how it was asked, so the tests need no browser. */
const page: PageLike<string> = {
  locator: (selector) => `css:${selector}`,
  getByText: (text) => `text:${text}`,
  getByRole: (role, options) => `role:${role}:${options?.name ?? ""}`,
  frameLocator: (selector) => ({
    locator: (inner) => `frame[${selector}] css:${inner}`,
    getByText: (text) => `frame[${selector}] text:${text}`,
    getByRole: (role) => `frame[${selector}] role:${role}`,
  }),
};

test("FR-26 a selector, a text and a role each reach the page", () => {
  assert.equal(resolve(page, { selector: "croft-fab" }), "css:croft-fab");
  assert.equal(resolve(page, { text: "Settings" }), "text:Settings");
  assert.equal(resolve(page, { role: "button", name: "Save" }), "role:button:Save");
});

test("FR-26 a sprout id looks inside that sprout's view frame", () => {
  const found = resolve(page, { selector: "#note", sprout: "acme.notes" });
  assert.equal(found, 'frame[croft-stage .instance[data-sprout="acme.notes"] iframe] css:#note');
});

test("FR-26 a quote in a sprout id can't leave the attribute selector", () => {
  assert.equal(
    frameSelector('a"] , body'),
    'croft-stage .instance[data-sprout="a\\"] , body"] iframe',
  );
});

test("FR-26 a target names exactly one thing", () => {
  const bad: object[] = [{}, { selector: "a", text: "b" }, { name: "x" }, { selector: "" }];
  for (const target of bad) assert.throws(() => resolve(page, target), UiError);
});
