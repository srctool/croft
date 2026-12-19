// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors
// L2-4a spike, the sprout's side. Each method gets its own <video>, then has to load, seek forward
// near the end, play and seek back:
//   range     the element asks the stream URL for ranges itself (ADR-65 as accepted)
//   blob      the whole file is pulled with `streams.read` and played from a `blob:` URL
//   mse       the file is pulled and appended to Media Source as it arrives
//   mseJump   Media Source gets later fragments first, then earlier ones, as a seek that reads
//             from an offset would

const tell = (kind, data) => parent.postMessage({ kind, ...data }, "*");
const MIME = 'video/mp4; codecs="avc1.42000D"';

const waiting = new Map();
let calls = 0;
addEventListener("message", (event) => {
  const call = waiting.get(event.data?.id);
  if (event.source !== parent || !call) return;
  waiting.delete(event.data.id);
  if (event.data.error) call.reject(new Error(event.data.error));
  else call.resolve(event.data.result);
});

let streams = 0;
/** Opens a stream of `source`; each call of the result is one `streams.read`. */
function open(source, maxBytes) {
  const streamId = `${source}#${++streams}`;
  return async () => {
    const id = ++calls;
    const answer = new Promise((resolve, reject) => waiting.set(id, { resolve, reject }));
    tell("read", { id, params: { streamId, maxBytes } });
    const { data, done } = await answer;
    return { bytes: decode(data), done };
  };
}

function decode(data) {
  if (Uint8Array.fromBase64) return Uint8Array.fromBase64(data);
  const text = atob(data);
  const bytes = new Uint8Array(text.length);
  for (let i = 0; i < text.length; i += 1) bytes[i] = text.charCodeAt(i);
  return bytes;
}

async function readAll(read) {
  const parts = [];
  for (;;) {
    const { bytes, done } = await read();
    parts.push(bytes);
    if (done) return parts;
  }
}

/** Waits for `event`; a media error or 15 s of silence is a failure that names itself. */
function once(video, event) {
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
 * before the seek can still be delivered after it, so wait for one from the right place. A paused
 * video may then send no further callback (seen on a macOS runner), so after a second without one,
 * play until a picture arrives.
 */
const frameNear = (video, to) =>
  new Promise((resolve) => {
    if (!video.requestVideoFrameCallback) return resolve(null);
    let last = null;
    let nudged = false;
    const done = () => {
      clearTimeout(nudge);
      clearTimeout(timer);
      if (nudged) video.pause();
      resolve(last);
    };
    const nudge = setTimeout(() => {
      nudged = true;
      video.play().catch(() => {});
    }, 1000);
    const timer = setTimeout(done, 3000);
    const next = () =>
      video.requestVideoFrameCallback((_now, meta) => {
        last = meta.mediaTime;
        if (Math.abs(last - to) > 0.5) return next();
        done();
      });
    next();
  });

/** One method's run: its <video>, and the steps it got through. */
function player(name) {
  const video = document.createElement("video");
  Object.assign(video, { muted: true, playsInline: true, preload: "auto", width: 640, height: 360 });
  document.getElementById("player").replaceChildren(video);
  const steps = [];

  async function step(title, action) {
    const started = performance.now();
    const detail = await action();
    steps.push({ name: title, ms: Math.round(performance.now() - started), ...detail });
    tell("log", { text: `${name}, ${title}: ok` });
  }

  const metadata = () =>
    step("metadata", async () => {
      if (video.readyState < 1) await once(video, "loadedmetadata");
      if (Math.abs(video.duration - 20) > 0.5) throw new Error(`duration ${video.duration}`);
      return { duration: video.duration };
    });

  const seekable = () =>
    Array.from({ length: video.seekable.length }, (_, i) => [video.seekable.start(i), video.seekable.end(i)]);

  const seek = (title, to) =>
    step(title, async () => {
      // A first seek right after the metadata once landed at 0 on a macOS runner, likely because
      // the target wasn't seekable yet. Never becoming seekable is still a failure.
      for (let waited = 0; !seekable().some(([from, end]) => from <= to && to <= end); waited += 100) {
        if (waited >= 15000) throw new Error(`${to} s never seekable: ${JSON.stringify(seekable())}`);
        await new Promise((resolve) => setTimeout(resolve, 100));
      }
      const seeked = once(video, "seeked");
      const picture = frameNear(video, to);
      video.currentTime = to;
      await seeked;
      if (Math.abs(video.currentTime - to) > 0.5) throw new Error(`asked ${to} s, at ${video.currentTime} s, seekable ${JSON.stringify(seekable())}`);
      const frameAt = await picture;
      if (frameAt !== null && Math.abs(frameAt - to) > 0.5) throw new Error(`asked ${to} s, shown ${frameAt} s`);
      return { asked: to, at: video.currentTime, frameAt };
    });

  const play = (title) =>
    step(title, async () => {
      const from = video.currentTime;
      await video.play();
      await new Promise((resolve) => setTimeout(resolve, 1000));
      video.pause();
      if (video.currentTime - from < 0.3) throw new Error(`stuck at ${video.currentTime} s`);
      return { from, to: video.currentTime };
    });

  const seeks = async () => {
    await seek("seek forward", 17);
    await play("play after seek");
    await seek("seek back", 3);
    await seek("seek middle", 10.5);
  };

  return { video, steps, step, metadata, seek, play, seeks };
}

/** Whether `source` opens once `attach` has given it to `video`. */
function opens(video, source, attach) {
  return new Promise((resolve) => {
    const settle = (ok) => {
      clearTimeout(timer);
      video.removeEventListener("error", failed);
      resolve(ok);
    };
    const failed = () => settle(false);
    const timer = setTimeout(() => settle(false), 5000);
    source.addEventListener("sourceopen", () => settle(true), { once: true });
    video.addEventListener("error", failed);
    try {
      attach();
    } catch {
      settle(false);
    }
  });
}

/**
 * Media Source on `video`, attached by `blob:` URL or else by `srcObject`: WebKit refuses the URL
 * from the sandboxed frame's opaque origin, and Chromium takes no `srcObject`.
 */
async function mediaSource(video) {
  if (!window.MediaSource) throw new Error("no MediaSource");
  if (!MediaSource.isTypeSupported(MIME)) throw new Error(`MediaSource does not take ${MIME}`);
  let source = new MediaSource();
  let attach = "blob: URL";
  if (!(await opens(video, source, () => (video.src = URL.createObjectURL(source))))) {
    video.removeAttribute("src");
    video.load();
    source = new MediaSource();
    attach = "srcObject";
    if (!(await opens(video, source, () => (video.srcObject = source))))
      throw new Error(`MediaSource never opened (media error ${video.error?.code})`);
  }
  const buffer = source.addSourceBuffer(MIME);
  const append = (bytes) =>
    new Promise((resolve, reject) => {
      const settle = () => {
        buffer.removeEventListener("error", failed);
        buffer.removeEventListener("updateend", ended);
      };
      const failed = () => {
        settle();
        reject(new Error(`append failed (media error ${video.error?.code}: ${video.error?.message})`));
      };
      const ended = () => {
        settle();
        resolve();
      };
      buffer.addEventListener("error", failed);
      buffer.addEventListener("updateend", ended);
      buffer.appendBuffer(bytes);
    });
  return { source, buffer, append, attach };
}

/** The top-level MP4 boxes: the init segment, then one `moof`+`mdat` per second. */
function fragments(bytes) {
  const view = new DataView(bytes.buffer);
  const starts = [];
  for (let at = 0; at + 8 <= bytes.length; at += view.getUint32(at)) {
    if (view.getUint32(at) < 8) throw new Error("bad box size");
    if (String.fromCharCode(...bytes.subarray(at + 4, at + 8)) === "moof") starts.push(at);
  }
  return {
    init: bytes.subarray(0, starts[0]),
    at: (second) => bytes.subarray(starts[second], starts[second + 1] ?? bytes.length),
  };
}

const methods = {
  async range({ video, metadata, seeks }) {
    video.src = ".croft/stream/spike";
    await metadata();
    await seeks();
  },

  async blob({ video, step, metadata, seeks }) {
    await step("pull all", async () => {
      const parts = await readAll(open("progressive", 256 * 1024));
      video.src = URL.createObjectURL(new Blob(parts, { type: "video/mp4" }));
      return { reads: parts.length };
    });
    await metadata();
    await seeks();
  },

  async mse({ video, step, metadata, play, seeks }) {
    const { source, append, attach } = await mediaSource(video);
    const read = open("fragmented", 64 * 1024);
    let done = false;
    let reads = 0;
    const pull = async () => {
      const chunk = await read();
      done = chunk.done;
      reads += 1;
      await append(chunk.bytes);
    };
    await step("first chunks", async () => {
      while (reads < 4 && !done) await pull();
      source.duration = 20;
      return { reads, attach };
    });
    await metadata();
    // The stream is still open here: this is playback before the file has arrived.
    await play("play while pulling");
    await step("pull the rest", async () => {
      while (!done) await pull();
      source.endOfStream();
      return { reads };
    });
    await seeks();
  },

  async mseJump({ video, step, metadata, seek, play }) {
    const { source, buffer, append } = await mediaSource(video);
    const parts = await readAll(open("fragmented", 256 * 1024));
    const file = new Uint8Array(await new Blob(parts).arrayBuffer());
    const { init, at } = fragments(file);
    const appendSeconds = (from, to) =>
      step(`append seconds ${from} to ${to}`, async () => {
        for (let second = from; second < to; second += 1) await append(at(second));
        const ranges = Array.from({ length: buffer.buffered.length }, (_, i) => [
          buffer.buffered.start(i),
          buffer.buffered.end(i),
        ]);
        return { buffered: ranges };
      });
    await append(init);
    source.duration = 20;
    await appendSeconds(16, 20);
    await metadata();
    await seek("seek forward", 17);
    await play("play after seek");
    await appendSeconds(2, 6);
    await seek("seek back", 3);
    await play("play after seek back");
  },
};

/** How fast `streams.read` moves bytes, decoded in the view. */
async function bench() {
  const read = open("bench", 256 * 1024);
  const started = performance.now();
  let bytes = 0;
  for (let done = false; !done; ) {
    const chunk = await read();
    bytes += chunk.bytes.length;
    done = chunk.done;
  }
  const seconds = (performance.now() - started) / 1000;
  return { mib: bytes / 1048576, seconds: +seconds.toFixed(2), mibPerSecond: Math.round(bytes / 1048576 / seconds) };
}

async function run() {
  const result = {
    ua: navigator.userAgent,
    origin: location.origin,
    canPlayMp4: document.createElement("video").canPlayType(MIME),
    mediaSource: window.MediaSource ? MediaSource.isTypeSupported(MIME) : null,
    methods: {},
  };
  for (const [name, method] of Object.entries(methods)) {
    const run = player(name);
    try {
      await method(run);
      result.methods[name] = { pass: true, steps: run.steps };
    } catch (error) {
      result.methods[name] = { pass: false, error: String(error), steps: run.steps };
      tell("log", { text: `${name}: ${error}` });
    }
    run.video.srcObject = null;
    run.video.removeAttribute("src");
    run.video.load();
  }
  try {
    result.bench = await bench();
  } catch (error) {
    result.bench = { error: String(error) };
  }
  tell("result", { result });
}

run();
