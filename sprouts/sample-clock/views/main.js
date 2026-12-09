// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

// The Clock view: the time and a stopwatch with laps. The stopwatch is the state Croft keeps:
// it comes back after the view was frozen, or Croft was closed.
import { connectView } from "./sdk/view.js";

const croft = connectView();
const $ = (id) => document.getElementById(id);

// `since` is when it was last started; a running stopwatch keeps counting while frozen.
let watch = { elapsed: 0, since: null, laps: [] };

const total = () => watch.elapsed + (watch.since === null ? 0 : Date.now() - watch.since);

const text = (ms) => {
  const seconds = ms / 1000;
  const minutes = Math.floor(seconds / 60);
  return `${String(minutes).padStart(2, "0")}:${(seconds % 60).toFixed(1).padStart(4, "0")}`;
};

function tick() {
  $("now").textContent = new Date().toLocaleTimeString();
  $("elapsed").textContent = text(total());
}

function draw() {
  $("start").textContent = watch.since === null ? "Start" : "Stop";
  $("laps").replaceChildren(
    ...watch.laps.map((lap) => Object.assign(document.createElement("li"), { textContent: lap })),
  );
  tick();
}

$("start").addEventListener("click", () => {
  watch =
    watch.since === null
      ? { ...watch, since: Date.now() }
      : { ...watch, elapsed: total(), since: null };
  draw();
});
$("lap").addEventListener("click", () => {
  watch = { ...watch, laps: [...watch.laps, text(total())] };
  draw();
});
$("reset").addEventListener("click", () => {
  watch = { elapsed: 0, since: null, laps: [] };
  draw();
});

// A hidden view has nothing to redraw.
let timer = setInterval(tick, 100);
croft.onNotification("lifecycle.hidden", () => {
  clearInterval(timer);
});
croft.onNotification("lifecycle.shown", () => {
  clearInterval(timer);
  timer = setInterval(tick, 100);
  tick();
});

croft.handle("lifecycle.saveState", () => ({ state: watch }));
croft.handle("lifecycle.restoreState", ({ state }) => {
  watch = { ...watch, ...state };
  draw();
  return null;
});

const apply = (tokens) => {
  for (const [name, value] of Object.entries(tokens ?? {})) {
    document.documentElement.style.setProperty(name, value);
  }
};
croft.onNotification("events.event", ({ topic, payload }) => {
  if (topic === "theme.changed") apply(payload.tokens);
});
croft.ready.then((init) => apply(init.theme));

draw();
