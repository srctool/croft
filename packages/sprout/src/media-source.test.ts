// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { fragmentTime, readInit, seekTarget, walkBoxes } from "./media-source.js";

// The L2-4a spike's clip, remuxed into one fragment per second: a real file, not a built one.
const clip = new Uint8Array(
  readFileSync(
    fileURLToPath(
      new URL("../../../tests/perf/spike-streams/fixture/clip-frag.mp4", import.meta.url),
    ),
  ),
);

const name = (bytes: Uint8Array, at: number) =>
  String.fromCharCode(...bytes.subarray(at + 4, at + 8));

test("FR-49 walkBoxes lists the top-level boxes of a fragmented MP4 and ends at the file's end", () => {
  const boxes = [...walkBoxes(clip)];
  assert.deepEqual(
    boxes.slice(0, 2).map((box) => box.type),
    ["ftyp", "moov"],
  );
  assert.ok(boxes.filter((box) => box.type === "moof").length > 3);
  const last = boxes[boxes.length - 1];
  assert.ok(last);
  assert.equal(last.start + last.size, clip.length);
});

test("FR-49 readInit finds the codecs of the clip and where the first fragment starts", () => {
  const init = readInit(clip);
  // The spike played this clip as `avc1.42000D`.
  assert.equal(init.mime, 'video/mp4; codecs="avc1.42000D"');
  const firstMoof = [...walkBoxes(clip)].find((box) => box.type === "moof");
  assert.ok(firstMoof);
  assert.equal(init.end, firstMoof.start);
  assert.equal(name(clip, init.end), "moof");
});

test("FR-49 readInit refuses a file that isn't fragmented", () => {
  const boxes = [...walkBoxes(clip)];
  const moov = boxes.find((box) => box.type === "moov");
  assert.ok(moov);
  // Rename `mvex` so the movie says it has no fragments.
  const plain = clip.slice(0, moov.start + moov.size);
  const at = Buffer.from(plain).indexOf("mvex");
  assert.ok(at > 0);
  plain.set(new TextEncoder().encode("free"), at);
  assert.throws(() => readInit(plain), /fragmented/);
});

test("FR-49 fragmentTime reads each fragment's start from its tfdt, one second apart", () => {
  const init = readInit(clip);
  const moofs = [...walkBoxes(clip)].filter((box) => box.type === "moof");
  const times = moofs.map((box) =>
    fragmentTime(clip.subarray(box.start, box.start + box.size), init),
  );
  assert.equal(times[0], 0);
  for (let i = 1; i < times.length; i++) {
    const before = times[i - 1];
    const now = times[i];
    assert.ok(before !== undefined && now !== undefined);
    assert.ok(Math.abs(now - before - 1) < 0.1, `fragment ${i} starts at ${now}`);
  }
});

test("FR-49 seekTarget picks the last fragment at or before the time", () => {
  const index = [
    { offset: 100, time: 0 },
    { offset: 200, time: 2 },
    { offset: 300, time: 4 },
  ];
  assert.equal(seekTarget(index, 0)?.offset, 100);
  assert.equal(seekTarget(index, 3.9)?.offset, 200);
  assert.equal(seekTarget(index, 4)?.offset, 300);
  assert.equal(seekTarget(index, 99)?.offset, 300);
  assert.equal(seekTarget([], 1), undefined);
});

// The player, against a host that serves the real clip and a stand-in for the webview's Media
// Source (Node has none): it records what is appended, which is what the element would get.
import { playFragmented } from "./media-source.js";
import { RpcPeer } from "./rpc.js";
import { messagePortTransport } from "./transports.js";

class FakeBuffer extends EventTarget {
  updating = false;
  appended: Uint8Array[] = [];
  aborts = 0;
  appendBuffer(data: ArrayBuffer) {
    this.appended.push(new Uint8Array(data));
    this.updating = true;
    queueMicrotask(() => {
      this.updating = false;
      this.dispatchEvent(new Event("updateend"));
    });
  }
  abort() {
    this.aborts += 1;
  }
}

class FakeSource extends EventTarget {
  static buffer: FakeBuffer;
  static supported = true;
  static isTypeSupported = () => FakeSource.supported;
  readyState = "closed";
  duration = Number.NaN;
  addSourceBuffer() {
    FakeSource.buffer = new FakeBuffer();
    return FakeSource.buffer;
  }
  endOfStream() {
    this.readyState = "ended";
  }
}

function fakeVideo() {
  const video = new EventTarget() as EventTarget & Record<string, unknown>;
  video.currentTime = 0;
  video.buffered = { length: 0, start: () => 0, end: () => 0 };
  return video;
}

function host() {
  const channel = new MessageChannel();
  const view = new RpcPeer(messagePortTransport(channel.port1 as never));
  const server = new RpcPeer(messagePortTransport(channel.port2 as never));
  const opened: number[] = [];
  const positions = new Map<string, number>();
  let next = 0;
  server.handle("fs.read", (params) => {
    const offset = params.offset ?? 0;
    const slice = clip.subarray(offset, offset + (params.length ?? clip.length));
    return {
      content: Buffer.from(slice).toString("base64"),
      encoding: "base64" as const,
      size: clip.length,
    };
  });
  server.handle("streams.open", (params) => {
    const id = `s${++next}`;
    opened.push(params.offset ?? 0);
    positions.set(id, params.offset ?? 0);
    return { streamId: id };
  });
  server.handle("streams.read", (params) => {
    const at = positions.get(params.streamId) ?? clip.length;
    const end = Math.min(clip.length, at + (params.maxBytes ?? 65536));
    positions.set(params.streamId, end);
    return {
      data: Buffer.from(clip.subarray(at, end)).toString("base64"),
      done: end >= clip.length,
    };
  });
  server.handle("streams.close", () => null);
  return {
    view,
    opened,
    close() {
      channel.port1.close();
      channel.port2.close();
    },
  };
}

// Node's `createObjectURL` takes only a Blob; the Media Source's URL is not what these check.
URL.createObjectURL = () => "blob:media-source";
URL.revokeObjectURL = () => undefined;

const settle = () => new Promise((resolve) => setTimeout(resolve, 50));
/** Waits (up to 5 s) for `done`; decoding a megabyte of base64 takes a moment. */
async function until(done: () => boolean) {
  for (let i = 0; i < 100 && !done(); i++) await settle();
}

test("FR-49 playFragmented appends the init segment, then the rest of the file in order", async () => {
  (globalThis as { MediaSource?: unknown }).MediaSource = FakeSource;
  const { view, opened, close } = host();
  const media = await playFragmented(view, "croft://local/p/clip.mp4", clip.length);
  const element = fakeVideo();
  media.attach(element as never);
  const source = (element.srcObject ?? undefined) as FakeSource | undefined;
  assert.ok(source, "the element takes the Media Source as srcObject");
  source.readyState = "open";
  source.dispatchEvent(new Event("sourceopen"));
  await until(() => source.readyState === "ended");
  const { end } = readInit(clip);
  const got = FakeSource.buffer.appended;
  assert.deepEqual(got[0], clip.subarray(0, end));
  const rest = Buffer.concat(got.slice(1));
  assert.equal(rest.length, clip.length - end, `got ${got.length} appends`);
  assert.ok(rest.equals(clip.subarray(end)), "every later byte arrives once, in order");
  assert.deepEqual(opened, [end]);
  assert.equal(source.readyState, "ended");
  media.release();
  close();
});

test("FR-49 a seek outside what is buffered starts again at that fragment", async () => {
  (globalThis as { MediaSource?: unknown }).MediaSource = FakeSource;
  const { view, opened, close } = host();
  const media = await playFragmented(view, "croft://local/p/clip.mp4", clip.length);
  const element = fakeVideo();
  media.attach(element as never);
  const source = element.srcObject as FakeSource;
  source.readyState = "open";
  source.dispatchEvent(new Event("sourceopen"));
  await settle();
  // The element says nothing is buffered at 2 s (the first pass was dropped), so a seek there
  // reads from the fragment that holds 2 s.
  await until(() => source.readyState === "ended");
  const before = opened.length;
  element.currentTime = 2.2;
  element.dispatchEvent(new Event("seeking"));
  await until(() => opened.length > before);
  const moofs = [...walkBoxes(clip)].filter((box) => box.type === "moof");
  const init = readInit(clip);
  const second = moofs.find((box) => {
    const time = fragmentTime(clip.subarray(box.start, box.start + box.size), init);
    return time !== undefined && Math.abs(time - 2) < 0.1;
  });
  assert.ok(second);
  assert.equal(opened[opened.length - 1], second.start);
  assert.ok(FakeSource.buffer.aborts >= 1);
  media.release();
  close();
});

test("FR-49 playFragmented refuses what Media Source can't take", async () => {
  (globalThis as { MediaSource?: unknown }).MediaSource = FakeSource;
  FakeSource.supported = false;
  const { view, close } = host();
  await assert.rejects(playFragmented(view, "croft://local/p/clip.mp4", clip.length), /can't play/);
  FakeSource.supported = true;
  close();
});
