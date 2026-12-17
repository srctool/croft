// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors
// L2-4a spike, the sprout's side: load, seek forward near the end, play, seek back.

const video = document.getElementById("video");
const tell = (kind, data) => parent.postMessage({ kind, ...data }, "*");
const steps = [];

/** Waits for `event`; a media error or 15 s of silence is a failure that names itself. */
function once(event) {
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error(`timeout waiting for ${event}`)), 15000);
    const failed = () => reject(new Error(`media error ${video.error?.code}: ${video.error?.message}`));
    if (video.error) failed();
    video.addEventListener("error", failed, { once: true });
    video.addEventListener(
      event,
      () => {
        clearTimeout(timer);
        resolve();
      },
      { once: true },
    );
  });
}

/**
 * The time of the picture actually shown near `to`, where the engine can say. A picture decoded
 * before the seek can still be delivered after it, so wait for one from the right place.
 */
const frameNear = (to) =>
  new Promise((resolve) => {
    if (!video.requestVideoFrameCallback) return resolve(null);
    let last = null;
    const timer = setTimeout(() => resolve(last), 3000);
    const next = () =>
      video.requestVideoFrameCallback((_now, meta) => {
        last = meta.mediaTime;
        if (Math.abs(last - to) > 0.5) return next();
        clearTimeout(timer);
        resolve(last);
      });
    next();
  });

async function step(name, action) {
  const started = performance.now();
  const detail = await action();
  steps.push({ name, ms: Math.round(performance.now() - started), ...detail });
  tell("log", { text: `${name}: ok` });
}

async function seek(to) {
  const seeked = once("seeked");
  const picture = frameNear(to);
  video.currentTime = to;
  await seeked;
  if (Math.abs(video.currentTime - to) > 0.5) throw new Error(`asked ${to} s, at ${video.currentTime} s`);
  const frameAt = await picture;
  if (frameAt !== null && Math.abs(frameAt - to) > 0.5) throw new Error(`asked ${to} s, shown ${frameAt} s`);
  return { asked: to, at: video.currentTime, frameAt };
}

async function run() {
  await step("metadata", async () => {
    if (video.readyState < 1) await once("loadedmetadata");
    if (Math.abs(video.duration - 20) > 0.5) throw new Error(`duration ${video.duration}`);
    return { duration: video.duration };
  });
  await step("seek forward", () => seek(17));
  await step("play after seek", async () => {
    const from = video.currentTime;
    await video.play();
    await new Promise((resolve) => setTimeout(resolve, 1000));
    video.pause();
    if (video.currentTime - from < 0.3) throw new Error(`stuck at ${video.currentTime} s`);
    return { from, to: video.currentTime };
  });
  await step("seek back", () => seek(3));
  await step("seek middle", () => seek(10.5));
}

const report = (pass, error) =>
  tell("result", {
    result: {
      pass,
      error,
      ua: navigator.userAgent,
      origin: location.origin,
      canPlayMp4: video.canPlayType('video/mp4; codecs="avc1.42E01E"'),
      steps,
    },
  });

run().then(
  () => report(true),
  (error) => report(false, String(error)),
);
