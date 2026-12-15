// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

// The Notes view. Everything it does goes through the plugin API (`@srctool/sprout`):
// it never touches a file itself (ADR-6).
import { connectView } from "./sdk/view.js";

const croft = connectView();
const $ = (id) => document.getElementById(id);
const status = (text) => {
  $("status").textContent = text;
};

let roots;
let current = null; // the uri of the open note
let dirty = false; // typed but not saved
const topic = "srctool.sample-notes";

// What only a fuller host offers (notifications, dialogs, deleting) is skipped without fuss.
const optional = (method, params) => croft.request(method, params).catch(() => null);
const show = () =>
  optional("events.publish", {
    topic: `${topic}.shown`,
    payload: { text: $("editor").value },
  });

function present(uri, content, edited) {
  current = uri;
  dirty = edited;
  $("title").textContent = uri === null ? "Pick a note" : uri.split("/").at(-1);
  $("editor").value = content;
  for (const id of ["editor", "save", "delete"]) $(id).disabled = uri === null;
}

// What Croft keeps when the view is frozen: the open note and what wasn't saved yet.
croft.handle("lifecycle.saveState", () => ({
  state: { current, dirty, text: dirty ? $("editor").value : "" },
}));
let restored = null;
croft.handle("lifecycle.restoreState", ({ state }) => {
  restored = state;
  if (state.current && state.dirty) present(state.current, state.text, true);
  return null;
});

const notes = async () => {
  const { entries } = await croft.request("fs.list", { uri: `${roots[0]}notes` });
  return entries.filter((entry) => entry.kind === "file" && entry.name.endsWith(".md"));
};
let counted = false; // the sidecar's count, when there is one, wins

async function refresh() {
  // A project without a notes folder has no notes yet.
  const found = await notes().catch((error) => {
    if (error.code === -32002) return [];
    throw error;
  });
  if (!counted) $("count").textContent = `${found.length} note${found.length === 1 ? "" : "s"}`;
  $("list").replaceChildren(
    ...found.map((entry) => {
      const item = document.createElement("li");
      const button = document.createElement("button");
      button.type = "button";
      button.className = "note";
      button.textContent = entry.name;
      button.setAttribute("aria-current", String(entry.uri === current));
      button.addEventListener("click", () => open(entry.uri));
      item.append(button);
      return item;
    }),
  );
}

async function open(uri) {
  const { content } = await croft.request("fs.read", { uri });
  present(uri, content, false);
  status(`Opened ${$("title").textContent}`);
  await show();
  await refresh();
}

async function changed() {
  // The sidecar listens to this topic and answers with the count.
  await optional("events.publish", { topic: `${topic}.changed`, payload: {} });
  await refresh();
}

const report = (error) => status(error.message);

$("editor").addEventListener("input", () => {
  dirty = true;
  void show();
});

$("save").addEventListener("click", async () => {
  try {
    await croft.request("fs.write", { uri: current, content: $("editor").value });
  } catch (error) {
    report(error);
    return;
  }
  dirty = false;
  void optional("ui.notify", { level: "success", message: `Saved ${$("title").textContent}` });
  status("Saved");
  await changed();
});

$("new").addEventListener("click", async () => {
  const name = $("name").value.trim();
  if (!name) {
    status("Give the note a name first.");
    $("name").focus();
    return;
  }
  const uri = `${roots[0]}notes/${name}.md`;
  try {
    await croft.request("fs.write", { uri, content: `# ${name}\n`, createParents: true });
  } catch (error) {
    report(error);
    return;
  }
  $("name").value = "";
  await changed();
  await open(uri);
});

$("delete").addEventListener("click", async () => {
  try {
    const { confirmed } = await croft.request("ui.confirm", {
      message: `Delete ${$("title").textContent}?`,
      confirmLabel: "Delete",
      destructive: true,
    });
    if (!confirmed) return;
    await croft.request("fs.delete", { uri: current });
  } catch {
    status("Deleting isn’t available yet.");
    return;
  }
  present(null, "", false);
  await show();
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

const apply = (tokens) => {
  for (const [name, value] of Object.entries(tokens ?? {})) {
    document.documentElement.style.setProperty(name, value);
  }
};

croft.onNotification("events.event", ({ topic: name, payload }) => {
  if (name === `${topic}.count`) {
    counted = true;
    $("count").textContent =
      `${payload.count} note${payload.count === 1 ? "" : "s"} (counted by the sidecar)`;
  } else if (name === `${topic}.preview-ready`) {
    void show();
  } else if (name === "theme.changed") {
    apply(payload.tokens);
  }
});

const init = await croft.ready;
apply(init.theme);
await optional("events.subscribe", { topic: `${topic}.count` });
await optional("events.subscribe", { topic: `${topic}.preview-ready` });
try {
  const { project } = await croft.request("projects.active");
  if (!project) {
    status("Open a project to keep notes in it.");
  } else {
    ({ roots } = await croft.request("projects.roots", { projectId: project.id }));
    await refresh();
    // A restored note without edits is read again, so it shows what is on disk.
    if (restored?.current && !restored.dirty) await open(restored.current);
    else await show();
    status(`Ready · locale ${init.locale}`);
  }
} catch (error) {
  report(error);
}
