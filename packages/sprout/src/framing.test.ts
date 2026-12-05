// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import assert from "node:assert/strict";
import { test } from "node:test";
import {
  DEFAULT_MAX_FRAME_LEN,
  encodeFrame,
  FrameDecoder,
  FrameError,
  MAX_HEADER_LEN,
} from "./framing.js";

const enc = new TextEncoder();
const dec = new TextDecoder();
const bytes = (text: string) => enc.encode(text);

function decodeAll(decoder: FrameDecoder, chunks: Uint8Array[]): string[] {
  return chunks.flatMap((chunk) => decoder.push(chunk).map((body) => dec.decode(body)));
}

test("FR-26 a frame round-trips and starts with its Content-Length header", () => {
  const frame = encodeFrame('{"a":1}');
  assert.ok(dec.decode(frame).startsWith("Content-Length: 7\r\n\r\n"));
  assert.deepEqual(decodeAll(new FrameDecoder(), [frame]), ['{"a":1}']);
});

test("FR-26 a frame split byte by byte decodes once it is whole", () => {
  const frame = encodeFrame('{"é":"ü"}');
  const decoder = new FrameDecoder();
  const out: string[] = [];
  frame.forEach((byte, i) => {
    const got = decoder.push(Uint8Array.of(byte)).map((body) => dec.decode(body));
    if (got.length > 0) assert.equal(i, frame.length - 1);
    out.push(...got);
  });
  assert.deepEqual(out, ['{"é":"ü"}']);
});

test("FR-26 frames split at every point decode the same", () => {
  const bodies = ['{"a":1}', '{"b":[1,2,3]}', "{}"];
  const stream = new Uint8Array(bodies.flatMap((body) => [...encodeFrame(body)]));
  for (let cut = 0; cut <= stream.length; cut++) {
    const decoder = new FrameDecoder();
    const out = decodeAll(decoder, [stream.slice(0, cut), stream.slice(cut)]);
    assert.deepEqual(out, bodies, `cut at ${cut}`);
  }
});

test("FR-26 other headers are accepted and ignored", () => {
  const raw = bytes(
    "Content-Type: application/vscode-jsonrpc; charset=utf-8\r\ncontent-length:  2\r\nX-Trace: 1\r\n\r\n{}",
  );
  assert.deepEqual(decodeAll(new FrameDecoder(), [raw]), ["{}"]);
});

test("FR-26 an empty body is a frame", () => {
  assert.deepEqual(decodeAll(new FrameDecoder(), [bytes("Content-Length: 0\r\n\r\n")]), [""]);
});

test("FR-26 an oversized frame is refused before its body arrives", () => {
  const decoder = new FrameDecoder(10);
  assert.throws(
    () => decoder.push(bytes("Content-Length: 11\r\n\r\n")),
    (error: unknown) =>
      error instanceof FrameError && error.code === "croft-protocol-framing-frameTooLarge",
  );
  assert.deepEqual(
    decodeAll(new FrameDecoder(10), [bytes("Content-Length: 10\r\n\r\n0123456789")]),
    ["0123456789"],
  );
});

test("FR-26 the default limit is 16 MiB and the encoder refuses what the peer would", () => {
  assert.equal(DEFAULT_MAX_FRAME_LEN, 16 * 1024 * 1024);
  assert.throws(() => encodeFrame("1234", 3), FrameError);
});

test("FR-26 a header without an end is bounded", () => {
  assert.throws(
    () => new FrameDecoder().push(new Uint8Array(MAX_HEADER_LEN + 1).fill(97)),
    FrameError,
  );
  assert.deepEqual(new FrameDecoder().push(new Uint8Array(MAX_HEADER_LEN).fill(97)), []);
});

test("FR-26 malformed headers are refused with the same codes as the Rust codec", () => {
  const cases: Array<[string, string]> = [
    ["Content-Type: x\r\n\r\n{}", "croft-protocol-framing-missingContentLength"],
    ["Content-Length: -1\r\n\r\n", "croft-protocol-framing-invalidContentLength"],
    ["Content-Length: 1e3\r\n\r\n", "croft-protocol-framing-invalidContentLength"],
    ["Content-Length:\r\n\r\n", "croft-protocol-framing-invalidContentLength"],
    [
      "Content-Length: 99999999999999999999999\r\n\r\n",
      "croft-protocol-framing-invalidContentLength",
    ],
    [
      "Content-Length: 2\r\nContent-Length: 2\r\n\r\n{}",
      "croft-protocol-framing-duplicateContentLength",
    ],
    ["Content-Length 2\r\n\r\n{}", "croft-protocol-framing-malformedHeader"],
    [": 2\r\n\r\n{}", "croft-protocol-framing-malformedHeader"],
    ['{"jsonrpc":"2.0"}\r\n\r\n', "croft-protocol-framing-malformedHeader"],
  ];
  for (const [raw, code] of cases) {
    assert.throws(
      () => new FrameDecoder().push(bytes(raw)),
      (error: unknown) => error instanceof FrameError && error.code === code,
      raw,
    );
  }
  assert.throws(
    () =>
      new FrameDecoder().push(
        Uint8Array.of(...bytes("Content-L"), 0xc3, 0xa9, ...bytes("ngth: 2\r\n\r\n{}")),
      ),
    (error: unknown) =>
      error instanceof FrameError && error.code === "croft-protocol-framing-malformedHeader",
  );
});
