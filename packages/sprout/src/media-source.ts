// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Plays a fragmented MP4 through Media Source, pulling it with `streams` and `fs.read` (ADR-70).
 * This is the path for a file too big for a `blob:` URL where the webview can't play Croft's
 * Range URLs (WebKitGTK on Linux). It needs no host support beyond the 0.2 API.
 *
 * Three parts: reading the boxes of the file (pure, tested on a real clip), a fragment index so a
 * seek can start at the right place, and the player that feeds a `SourceBuffer`.
 */

import { readStream } from "./helpers.js";
import type { RpcPeer } from "./rpc.js";

/** One ISO BMFF box: where it starts, how long it is with its header, and the header's length. */
export interface Box {
  type: string;
  start: number;
  size: number;
  header: number;
}

const text = (bytes: Uint8Array, at: number, length = 4) =>
  String.fromCharCode(...bytes.subarray(at, at + length));

const view = (bytes: Uint8Array) => new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);

/** The boxes of `bytes[from, to)`. A box that runs past `to` is reported with its real size. */
export function* walkBoxes(bytes: Uint8Array, from = 0, to = bytes.length): Generator<Box> {
  const data = view(bytes);
  let at = from;
  while (at + 8 <= to) {
    let size = data.getUint32(at);
    let header = 8;
    if (size === 1) {
      if (at + 16 > to) return;
      size = Number(data.getBigUint64(at + 8));
      header = 16;
    } else if (size === 0) {
      size = to - at;
    }
    if (size < header) return;
    yield { type: text(bytes, at + 4), start: at, size, header };
    at += size;
  }
}

function child(bytes: Uint8Array, box: Box, type: string, skip = 0): Box | undefined {
  const start = box.start + box.header + skip;
  const end = Math.min(box.start + box.size, bytes.length);
  for (const found of walkBoxes(bytes, start, end)) if (found.type === type) return found;
  return undefined;
}

function path(bytes: Uint8Array, box: Box, ...types: string[]): Box | undefined {
  let at: Box | undefined = box;
  for (const type of types) {
    at = at && child(bytes, at, type);
    if (!at) return undefined;
  }
  return at;
}

const hex = (value: number, width = 2) => value.toString(16).toUpperCase().padStart(width, "0");

/** The codec string of one sample entry, or `undefined` for one Media Source can't be given. */
function codecOf(bytes: Uint8Array, entry: Box): string | undefined {
  const data = view(bytes);
  switch (entry.type) {
    case "avc1":
    case "avc3": {
      const config = child(bytes, entry, "avcC", 78);
      if (!config) return undefined;
      const at = config.start + config.header;
      return `${entry.type}.${hex(bytes[at + 1] ?? 0)}${hex(bytes[at + 2] ?? 0)}${hex(bytes[at + 3] ?? 0)}`;
    }
    case "hvc1":
    case "hev1": {
      const config = child(bytes, entry, "hvcC", 78);
      if (!config) return undefined;
      const at = config.start + config.header;
      const first = bytes[at + 1] ?? 0;
      const space = ["", "A", "B", "C"][first >> 6] ?? "";
      let compatible = data.getUint32(at + 2);
      // The compatibility flags are written bit-reversed in the codec string.
      let reversed = 0;
      for (let i = 0; i < 32; i++) {
        reversed = (reversed << 1) | (compatible & 1);
        compatible >>>= 1;
      }
      const constraints = [...bytes.subarray(at + 6, at + 12)];
      while (constraints.length > 1 && constraints[constraints.length - 1] === 0) constraints.pop();
      const tier = first & 0x20 ? "H" : "L";
      return `${entry.type}.${space}${first & 0x1f}.${(reversed >>> 0).toString(16).toUpperCase()}.${tier}${bytes[at + 12] ?? 0}.${constraints.map((byte) => hex(byte)).join(".")}`;
    }
    case "av01": {
      const config = child(bytes, entry, "av1C", 78);
      if (!config) return undefined;
      const at = config.start + config.header;
      const profile = (bytes[at + 1] ?? 0) >> 5;
      const level = (bytes[at + 1] ?? 0) & 0x1f;
      const flags = bytes[at + 2] ?? 0;
      const tier = flags & 0x80 ? "H" : "M";
      const depth = flags & 0x40 ? (flags & 0x20 ? 12 : 10) : 8;
      return `av01.${profile}.${String(level).padStart(2, "0")}${tier}.${String(depth).padStart(2, "0")}`;
    }
    case "mp4a": {
      const esds = child(bytes, entry, "esds", 28);
      if (!esds) return undefined;
      return audioCodec(bytes, esds);
    }
    case "Opus":
      return "opus";
    case "fLaC":
      return "flac";
    default:
      return undefined;
  }
}

/** `mp4a.40.2` and the like, out of an `esds` box's descriptors. */
function audioCodec(bytes: Uint8Array, esds: Box): string | undefined {
  let at = esds.start + esds.header + 4;
  const end = esds.start + esds.size;
  // A descriptor is a tag, a length in 1 to 4 bytes of 7 bits, then its body.
  const descriptor = (): { tag: number; body: number; length: number } | undefined => {
    if (at >= end) return undefined;
    const tag = bytes[at++] ?? 0;
    let length = 0;
    for (let i = 0; i < 4; i++) {
      const byte = bytes[at++] ?? 0;
      length = (length << 7) | (byte & 0x7f);
      if (!(byte & 0x80)) break;
    }
    return { tag, body: at, length };
  };
  const es = descriptor();
  if (es?.tag !== 0x03) return undefined;
  at = es.body + 3; // ES_ID and the flags; the stream flags this sample doesn't use are not read
  const config = descriptor();
  if (config?.tag !== 0x04) return undefined;
  const objectType = bytes[config.body] ?? 0;
  at = config.body + 13;
  const specific = descriptor();
  if (objectType !== 0x40 || specific?.tag !== 0x05) return `mp4a.${hex(objectType)}`;
  let kind = (bytes[specific.body] ?? 0) >> 3;
  if (kind === 31) {
    kind = 32 + ((((bytes[specific.body] ?? 0) & 7) << 3) | ((bytes[specific.body + 1] ?? 0) >> 5));
  }
  return `mp4a.40.${kind}`;
}

/** What the init segment (the `ftyp` and `moov`) says about the file. */
export interface Init {
  /** The MIME type with codecs, for `addSourceBuffer`. */
  mime: string;
  /** Where the init segment ends, which is where the first fragment starts. */
  end: number;
  /** Ticks per second of each track, by track id. */
  timescales: Map<number, number>;
  /** The movie's length in seconds from `mehd`, when it says. */
  duration?: number | undefined;
}

/**
 * Reads an init segment: the codecs of every track, the timescales and the length. Throws a
 * `MediaError`-like message when the file isn't fragmented or has a codec Media Source can't take.
 */
export function readInit(bytes: Uint8Array): Init {
  const data = view(bytes);
  const moov = [...walkBoxes(bytes)].find((box) => box.type === "moov");
  if (!moov || moov.start + moov.size > bytes.length) throw new Error("the movie header is cut");
  const mvex = child(bytes, moov, "mvex");
  if (!mvex) {
    throw new Error("This file isn't fragmented MP4, so it can't be played in pieces.");
  }
  const codecs: string[] = [];
  const timescales = new Map<number, number>();
  for (const trak of walkBoxes(bytes, moov.start + moov.header, moov.start + moov.size)) {
    if (trak.type !== "trak") continue;
    const tkhd = child(bytes, trak, "tkhd");
    const mdhd = path(bytes, trak, "mdia", "mdhd");
    const stsd = path(bytes, trak, "mdia", "minf", "stbl", "stsd");
    if (!tkhd || !mdhd || !stsd) continue;
    const tkhdAt = tkhd.start + tkhd.header;
    const trackId = data.getUint32(tkhdAt + (bytes[tkhdAt] === 1 ? 20 : 12));
    const mdhdAt = mdhd.start + mdhd.header;
    timescales.set(trackId, data.getUint32(mdhdAt + (bytes[mdhdAt] === 1 ? 20 : 12)));
    const entries = walkBoxes(bytes, stsd.start + stsd.header + 8, stsd.start + stsd.size);
    const entry = entries.next().value;
    if (!entry) continue;
    const codec = codecOf(bytes, entry);
    if (!codec) throw new Error(`This file has a track Media Source can't take (${entry.type}).`);
    codecs.push(codec);
  }
  if (codecs.length === 0) throw new Error("This file has no track to play.");
  const first = [...walkBoxes(bytes)].find((box) => box.type === "moof");
  const end = first?.start ?? moov.start + moov.size;
  const mehd = child(bytes, mvex, "mehd");
  let duration: number | undefined;
  const scale = timescales.values().next().value;
  if (mehd && scale) {
    const at = mehd.start + mehd.header;
    const ticks = bytes[at] === 1 ? Number(data.getBigUint64(at + 4)) : data.getUint32(at + 4);
    duration = ticks / scale;
  }
  return { mime: `video/mp4; codecs="${codecs.join(",")}"`, end, timescales, duration };
}

/** The start of a fragment in seconds: the `tfdt` of the first track fragment in its `moof`. */
export function fragmentTime(moof: Uint8Array, init: Init): number | undefined {
  const data = view(moof);
  const top = [...walkBoxes(moof)].find((box) => box.type === "moof");
  if (!top) return undefined;
  const traf = child(moof, top, "traf");
  if (!traf) return undefined;
  const tfhd = child(moof, traf, "tfhd");
  const tfdt = child(moof, traf, "tfdt");
  if (!tfhd || !tfdt) return undefined;
  const trackId = data.getUint32(tfhd.start + tfhd.header + 4);
  const scale = init.timescales.get(trackId);
  if (!scale) return undefined;
  const at = tfdt.start + tfdt.header;
  const ticks = moof[at] === 1 ? Number(data.getBigUint64(at + 4)) : data.getUint32(at + 4);
  return ticks / scale;
}

/** A fragment: the file offset of its `moof` and the time it starts at. */
export interface Fragment {
  offset: number;
  time: number;
}

/** The last fragment that starts at or before `time` (the index is in time order). */
export function seekTarget(index: readonly Fragment[], time: number): Fragment | undefined {
  let low = 0;
  let high = index.length - 1;
  let found: Fragment | undefined;
  while (low <= high) {
    const middle = (low + high) >> 1;
    const fragment = index[middle];
    if (fragment && fragment.time <= time) {
      found = fragment;
      low = middle + 1;
    } else {
      high = middle - 1;
    }
  }
  return found;
}

const decode = (text: string): Uint8Array =>
  Uint8Array.from(atob(text), (char) => char.charCodeAt(0));

async function readBytes(
  peer: RpcPeer,
  uri: string,
  offset: number,
  length: number,
): Promise<Uint8Array> {
  const { content } = await peer.request("fs.read", { uri, offset, length, encoding: "base64" });
  return decode(content);
}

/** How far ahead of the playhead the player keeps appended, in seconds. */
const AHEAD = 30;
/** What one `streams.read` asks for. */
const CHUNK = 1024 * 1024;
/** Enough to hold a `moof` and the header of the `mdat` after it, nearly always. */
const PROBE = 64 * 1024;

/** What `playFragmented` hands back: attach it to an element, and release it when done. */
export interface Fragmented {
  /** Where an element plays from: the Media Source's `blob:` URL (see `attach` for WebKit). */
  url: string;
  /** Attaches to `video`: by `srcObject` where the webview takes it, else by `url`. */
  attach(video: HTMLMediaElement): void;
  release(): void;
}

/**
 * Plays the file at `uri` (a fragmented MP4) through Media Source. It appends from the start,
 * keeps `AHEAD` seconds ahead of the playhead and, on a seek outside what's buffered, starts again
 * at the fragment that holds the time. A background pass reads each `moof` to build the index.
 */
export async function playFragmented(
  peer: RpcPeer,
  uri: string,
  size: number,
  options: { signal?: AbortSignal } = {},
): Promise<Fragmented> {
  const Source = (globalThis as { MediaSource?: typeof MediaSource }).MediaSource;
  if (!Source) throw new Error("This webview has no Media Source.");
  const head = await readBytes(peer, uri, 0, Math.min(size, PROBE));
  let init: Init;
  try {
    init = readInit(head);
  } catch {
    // The movie header can be longer than the probe: read up to the box's end and try again.
    const moov = [...walkBoxes(head)].find((box) => box.type === "moov");
    if (!moov) throw new Error("This file has no movie header near its start.");
    init = readInit(await readBytes(peer, uri, 0, Math.min(size, moov.start + moov.size + PROBE)));
  }
  if (!Source.isTypeSupported(init.mime)) {
    throw new Error(`This webview can't play ${init.mime}.`);
  }
  const initBytes = await readBytes(peer, uri, 0, init.end);

  const source = new Source();
  const url = URL.createObjectURL(source);
  const state = {
    buffer: undefined as SourceBuffer | undefined,
    video: undefined as HTMLMediaElement | undefined,
    feed: 0, // which feed is current; a seek starts a new one and the old one stops
    streamId: undefined as string | undefined,
    released: false,
  };
  const index: Fragment[] = [];

  const append = (bytes: Uint8Array) =>
    new Promise<void>((resolve, reject) => {
      const buffer = state.buffer;
      if (!buffer) return reject(new Error("no buffer"));
      const done = () => {
        buffer.removeEventListener("updateend", ended);
        buffer.removeEventListener("error", failed);
      };
      const ended = () => {
        done();
        resolve();
      };
      const failed = () => {
        done();
        reject(new Error("Media Source refused the data."));
      };
      buffer.addEventListener("updateend", ended);
      buffer.addEventListener("error", failed);
      buffer.appendBuffer(bytes.slice().buffer);
    });

  const ahead = () => {
    const video = state.video;
    if (!video) return 0;
    for (let i = 0; i < video.buffered.length; i++) {
      if (
        video.buffered.start(i) <= video.currentTime + 0.1 &&
        video.buffered.end(i) >= video.currentTime
      ) {
        return video.buffered.end(i) - video.currentTime;
      }
    }
    return 0;
  };

  const closeStream = async () => {
    const id = state.streamId;
    state.streamId = undefined;
    if (id) await peer.request("streams.close", { streamId: id }).catch(() => undefined);
  };

  /** Appends the file from `offset` to its end, stopping when a newer feed starts. */
  const feed = async (offset: number) => {
    const mine = ++state.feed;
    await closeStream();
    const { streamId } = await peer.request("streams.open", { kind: "media", uri, offset });
    state.streamId = streamId;
    try {
      for await (const chunk of readStream(peer, streamId, { maxBytes: CHUNK })) {
        if (state.released || mine !== state.feed) return;
        while (ahead() > AHEAD && !state.released && mine === state.feed) {
          await new Promise((resolve) => setTimeout(resolve, 500));
        }
        if (state.released || mine !== state.feed) return;
        await append(chunk);
      }
      if (mine === state.feed && !state.released && source.readyState === "open") {
        source.endOfStream();
      }
    } catch (error) {
      if (state.released || mine !== state.feed) return;
      throw error;
    }
  };

  /** Reads each `moof` after the init segment and notes where it starts and when. */
  const makeIndex = async () => {
    let at = init.end;
    while (at < size && !state.released) {
      const window = await readBytes(peer, uri, at, Math.min(size - at, PROBE));
      const moof = [...walkBoxes(window)].find((box) => box.type === "moof");
      if (moof?.start !== 0 || moof.size > window.length) break;
      const mdat = [...walkBoxes(window, moof.size)][0];
      const time = fragmentTime(window.subarray(0, moof.size), init);
      if (time !== undefined) index.push({ offset: at, time });
      if (!mdat) break;
      at += moof.size + mdat.size;
    }
    const last = index[index.length - 1];
    if (init.duration === undefined && last && source.readyState === "open" && !state.released) {
      const each = index.length > 1 ? last.time / (index.length - 1) : 1;
      try {
        source.duration = last.time + each;
      } catch {
        // an update is in flight; the duration stays what the fragments grow it to
      }
    }
  };

  const seeking = () => {
    const video = state.video;
    const buffer = state.buffer;
    if (!video || !buffer || state.released) return;
    const time = video.currentTime;
    for (let i = 0; i < video.buffered.length; i++) {
      if (video.buffered.start(i) <= time && video.buffered.end(i) > time) return;
    }
    const target = seekTarget(index, time);
    if (!target) return;
    state.feed += 1; // stops the running feed at its next chunk
    void (async () => {
      try {
        if (buffer.updating) {
          await new Promise((resolve) =>
            buffer.addEventListener("updateend", resolve, { once: true }),
          );
        }
        buffer.abort();
        await feed(target.offset);
      } catch {
        // a feed that fails after the view has gone is not worth reporting
      }
    })();
  };

  const opened = new Promise<void>((resolve) => {
    source.addEventListener("sourceopen", () => resolve(), { once: true });
  });
  let started = false;
  const start = async () => {
    if (started) return;
    started = true;
    await opened;
    state.buffer = source.addSourceBuffer(init.mime);
    if (init.duration !== undefined) source.duration = init.duration;
    await append(initBytes);
    void makeIndex().catch(() => undefined);
    void feed(init.end).catch(() => undefined);
  };

  options.signal?.addEventListener("abort", () => release(), { once: true });

  function release() {
    if (state.released) return;
    state.released = true;
    state.video?.removeEventListener("seeking", seeking);
    void closeStream();
    URL.revokeObjectURL(url);
  }

  return {
    url,
    attach(video) {
      state.video = video;
      video.addEventListener("seeking", seeking);
      // WebKit refuses a Media Source URL from a sandboxed frame; the element takes it directly.
      try {
        video.srcObject = source as unknown as MediaStream;
      } catch {
        video.src = url;
      }
      if (!video.srcObject) video.src = url;
      void start();
    },
    release,
  };
}
