// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors
// L2-4a spike, the shell's side: opens one sandboxed sprout frame and passes on what it reports.

const invoke = window.__TAURI__.core.invoke;
const log = (text) => {
  document.getElementById("log").textContent += `\n${text}`;
};

let done = false;
function finish(result) {
  if (done) return;
  done = true;
  invoke("finish", { result });
}

const frame = document.createElement("iframe");
// The app's sandbox: scripts only, never `allow-same-origin` (ADR-18).
frame.setAttribute("sandbox", "allow-scripts");
frame.style.cssText = "width:660px;height:380px;border:0";
addEventListener("message", (event) => {
  if (event.source !== frame.contentWindow) return;
  if (event.data?.kind === "log") log(event.data.text);
  if (event.data?.kind === "result") finish(event.data.result);
  // The view's `streams.read`, passed to the host as the app's bridge would.
  if (event.data?.kind === "read") {
    const { id, params } = event.data;
    invoke("stream_read", params).then(
      (result) => frame.contentWindow.postMessage({ id, result }, "*"),
      (error) => frame.contentWindow.postMessage({ id, error: String(error) }, "*"),
    );
  }
});
frame.src = navigator.userAgent.includes("Windows")
  ? "http://sprout.localhost/spike.streams/view.html"
  : "sprout://spike.streams/view.html";
document.getElementById("frames").append(frame);
setTimeout(() => finish({ pass: false, error: "no answer from the frame in 180 s" }), 180000);
