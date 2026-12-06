// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

// The Notes view. Everything it does goes through the plugin API (`@srctool/sprout`):
// it never touches a file itself (ADR-6).
import { connectView } from "@srctool/sprout";

const croft = connectView();
const init = await croft.ready;

const $ = (id) => document.getElementById(id);
const status = (text) => {
  $("status").textContent = text;
};

let roots;
let current = null; // the uri of the open note

const notes = async () => {
  const { entries } = await croft.request("fs.list", { uri: `${roots[0]}notes` });
  return entries.filter((entry) => entry.kind === "file" && entry.name.endsWith(".md"));
};

async function refresh() {
  const list = $("list");
  list.replaceChildren(
    ...(await notes()).map((entry) => {
      const item = document.createElement("li");
      const button = document.createElement("button");
      button.type = "button";
      button.className = "note";
      button.textContent = entry.name;
      button.setAttribute("aria-current", String(entry.uri === current));
      button.addEventListener("click", () => open(entry.uri, entry.name));
      item.append(button);
      return item;
    }),
  );
}

async function open(uri, name) {
  const { content } = await croft.request("fs.read", { uri });
  current = uri;
  $("title").textContent = name;
  $("editor").value = content;
  for (const id of ["editor", "save", "delete"]) $(id).disabled = false;
  status(`Opened ${name}`);
  await refresh();
}

async function changed() {
  // The sidecar listens to this topic and answers with the count.
  await croft.request("events.publish", { topic: "srctool.sample-notes.changed", payload: {} });
  await refresh();
}

$("save").addEventListener("click", async () => {
  await croft.request("fs.write", { uri: current, content: $("editor").value });
  await croft.request("ui.notify", {
    level: "success",
    message: `Saved ${$("title").textContent}`,
  });
  status("Saved");
  await changed();
});

$("new").addEventListener("click", async () => {
  const { value } = await croft.request("ui.input", {
    prompt: "Name of the note",
    value: `note-${Date.now() % 1000}`,
  });
  if (!value) return;
  const uri = `${roots[0]}notes/${value}.md`;
  await croft.request("fs.write", { uri, content: `# ${value}\n`, createParents: true });
  await changed();
  await open(uri, `${value}.md`);
});

$("delete").addEventListener("click", async () => {
  const { confirmed } = await croft.request("ui.confirm", {
    message: `Delete ${$("title").textContent}?`,
    confirmLabel: "Delete",
    destructive: true,
  });
  if (!confirmed) return;
  await croft.request("fs.delete", { uri: current });
  current = null;
  $("title").textContent = "Pick a note";
  $("editor").value = "";
  for (const id of ["editor", "save", "delete"]) $(id).disabled = true;
  await changed();
});

// Shows what a denied call looks like: this sprout never declared `secrets`.
$("secret").addEventListener("click", async () => {
  try {
    await croft.request("secrets.get", { name: "token" });
  } catch (error) {
    $("denied").textContent = `${error.message} (${error.code}): ${error.data?.detail ?? ""}`;
  }
});

croft.onNotification("events.event", ({ topic, payload }) => {
  if (topic === "srctool.sample-notes.count") {
    $("count").textContent =
      `${payload.count} note${payload.count === 1 ? "" : "s"} (counted by the sidecar)`;
  }
});

({ roots } = await croft.request("projects.roots", {
  projectId: (await croft.request("projects.active")).project.id,
}));
await croft.request("events.subscribe", { topic: "srctool.sample-notes.count" });
await refresh();
status(`Ready · locale ${init.locale}`);
