// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

// The optional part: shows the text of the open note, which the list view publishes. Turning
// the part off in Configure parts takes this view away.
import { connectView } from "./sdk/view.js";

const croft = connectView();
const topic = "srctool.sample-notes";
const text = document.getElementById("text");

const apply = (tokens) => {
  for (const [name, value] of Object.entries(tokens ?? {})) {
    document.documentElement.style.setProperty(name, value);
  }
};

croft.onNotification("events.event", ({ topic: name, payload }) => {
  if (name === `${topic}.shown`) text.textContent = payload.text || "Nothing to preview.";
  else if (name === "theme.changed") apply(payload.tokens);
});
// It holds nothing of its own, so there is nothing to keep.
croft.handle("lifecycle.saveState", () => ({ state: {} }));
croft.handle("lifecycle.restoreState", () => null);

const init = await croft.ready;
apply(init.theme);
await croft.request("events.subscribe", { topic: `${topic}.shown` }).catch(() => {});
// The list may have started first: ask it to say what it shows.
await croft
  .request("events.publish", { topic: `${topic}.preview-ready`, payload: {} })
  .catch(() => {});
