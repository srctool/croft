// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import assert from "node:assert/strict";
import { test } from "node:test";
import { openFake } from "./fake.js";
import { NAMESPACES } from "./namespaces.js";
import { openHeadless, openReal } from "./real.js";
import { methods, namespaces } from "./schemas.js";
import { runSuite } from "./suite.js";

test("FR-40 the suite has a place for every namespace in the schemas", () => {
  assert.deepEqual(Object.keys(NAMESPACES).sort(), namespaces());
  for (const [name, { cases, pending }] of Object.entries(NAMESPACES)) {
    assert.ok(cases.length > 0 || pending, `${name} has neither cases nor a task`);
    if (pending) continue;
    const text = cases.map((item) => item.run.toString()).join("\n");
    for (const [method, spec] of Object.entries(methods(name))) {
      if (spec.direction === "sprout-to-host") {
        assert.ok(text.includes(`"${method}"`), `${method} has no case`);
      }
    }
  }
});

runSuite("fake host", openFake);
runSuite("real host", openReal);
runSuite("headless host", openHeadless);
