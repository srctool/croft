// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors
// L1-2 spike driver: opens N sandboxed frames from distinct sprout:// origins and records memory.

const invoke = window.__TAURI__.core.invoke;
const isWindows = navigator.userAgent.includes("Windows");
const log = (t) => {
  document.getElementById("log").textContent += `\n${t}`;
};
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const frames = new Map(); // id -> { el, ready }
const messages = [];

addEventListener("message", (e) => {
  messages.push(e.data);
  const f = frames.get(e.data?.id);
  if (f && e.data.kind === "ready") f.ready(e.data);
});

// URL forms. Windows can't use sprout://: Tauri serves the scheme as http://sprout.localhost.
const forms = isWindows
  ? {
      hostLabel: (o, id, q) => `http://${o}.sprout.localhost/frame.html?id=${id}${q}`,
      pathSegment: (o, id, q) => `http://sprout.localhost/${o}/frame.html?id=${id}${q}`,
    }
  : { hostLabel: (o, id, q) => `sprout://${o}/frame.html?id=${id}${q}` };

// `id` names the frame instance; `origin` (default: the id) picks the sprout:// origin it loads from.
async function openFrame(id, { form, mb = 0, sandbox = "allow-scripts", origin = id }) {
  const el = document.createElement("iframe");
  el.setAttribute("sandbox", sandbox);
  el.style.cssText = "width:120px;height:40px;border:0";
  const t0 = performance.now();
  const ready = new Promise((resolve) => {
    frames.set(id, { el, ready: resolve });
    setTimeout(() => resolve(null), 5000);
  });
  el.src = forms[form](origin, id, mb ? `&mb=${mb}` : "");
  document.getElementById("frames").append(el);
  const info = await ready;
  return { id, ms: Math.round(performance.now() - t0), info };
}

function closeFrame(id) {
  frames.get(id)?.el.remove();
  frames.delete(id);
}

const snap = async (label) => {
  await sleep(700);
  const r = await invoke("report");
  return { label, total_mb: +r.total_mb.toFixed(1), process_count: r.process_count, procs: r.procs };
};

async function run() {
  const out = { ua: navigator.userAgent, isWindows, steps: [], origins: {}, notes: [] };
  const formNames = Object.keys(forms);
  await sleep(2000); // let the webview settle after startup before measuring
  out.steps.push(await snap("baseline"));

  // Which URL form loads at all, with and without allow-same-origin (the origin the frame sees).
  for (const form of formNames) {
    for (const sandbox of ["allow-scripts", "allow-scripts allow-same-origin"]) {
      const id = `probe${Math.random().toString(36).slice(2, 6)}`;
      const r = await openFrame(id, { form, sandbox });
      await sleep(500); // let the module script run before the frame goes away
      const moduleOk = messages.some((m) => m.kind === "module-ok" && m.id === id);
      out.origins[`${form} | ${sandbox}`] = r.info
        ? { loaded: true, ms: r.ms, origin: r.info.origin, canReadParent: r.info.canReadParent, moduleScript: moduleOk, opaque: r.info.opaque, storage: r.info.storage, sawStorageOfAnotherSprout: r.info.previous !== null && r.info.previous !== id }
        : { loaded: false };
      closeFrame(id);
    }
  }
  const form = formNames.find((f) => out.origins[`${f} | allow-scripts`]?.loaded) ?? formNames[0];
  out.chosenForm = form;

  const loadedInfo = [];
  for (const target of [1, 5, 10]) {
    for (let i = frames.size; i < target; i++) {
      const r = await openFrame(`s${i}`, { form });
      loadedInfo.push(r);
    }
    out.steps.push(await snap(`${target} distinct origins`));
  }
  out.frameLoadMs = loadedInfo.map((r) => r.ms);
  out.reporting = loadedInfo[0]?.info
    ? {
        performanceMemory: loadedInfo[0].info.perfMemory,
        measureUserAgentSpecificMemory: loadedInfo[0].info.uaMemory,
      }
    : null;
  for (const id of [...frames.keys()]) closeFrame(id);
  out.steps.push(await snap("all closed"));

  // Same cost with one shared origin (for comparison with a single-origin design).
  for (let i = 0; i < 10; i++) await openFrame(`same${i}`, { form, origin: "shared" });
  out.steps.push(await snap("10 frames from one shared origin"));
  for (const id of [...frames.keys()]) closeFrame(id);

  // Memory accuracy: a frame that really holds 50 MB.
  await sleep(500);
  out.steps.push(await snap("before 50 MB frame"));
  const heavy = await openFrame("heavy", { form, mb: 50 });
  out.heavyLoadMs = heavy.ms;
  out.steps.push(await snap("one frame holding 50 MB"));
  closeFrame("heavy");
  out.steps.push(await snap("50 MB frame closed (frozen)"));

  // Freeze and restore timing for a 50 MB frame: restore is a fresh load of the same page.
  const times = [];
  for (let i = 0; i < 3; i++) {
    const r = await openFrame("restore", { form, mb: 50 });
    times.push(r.ms);
    closeFrame("restore");
  }
  out.restore50MbMs = times;
  out.notes.push("macOS: processes found by name (WebKit XPC services); keep other WebKit apps closed.");
  return out;
}

run()
  .then((result) => invoke("finish", { result }))
  .catch((e) => invoke("finish", { result: { error: String(e) } }));
