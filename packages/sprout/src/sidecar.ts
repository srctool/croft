// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** A Node or Bun sidecar: the handshake and exit rules of `srctool-sprout`, in TypeScript. */

import type { ProtocolInitializeParams } from "./generated/api.js";
import { RpcPeer } from "./rpc.js";
import { type ByteSink, type ByteSource, type StdioOptions, stdioTransport } from "./transports.js";

export interface SidecarOptions extends StdioOptions {
  /** Entries for the `capabilities` returned from `initialize`. */
  capabilities?: Record<string, unknown>;
  /** The host's end; stdin by default. */
  input?: ByteSource;
  /** Our end; stdout by default. stdout carries the protocol: log to stderr. */
  output?: ByteSink;
}

export interface Sidecar {
  /** Register the sidecar's methods and call the host's API on this. */
  readonly peer: RpcPeer;
  /** What the host said in `initialize`; `undefined` until it has. */
  readonly initialize: ProtocolInitializeParams | undefined;
  /** Settles when the host sends `exit`, or closes stdin: 0 after `shutdown`, else 1 (as LSP). */
  readonly exit: Promise<0 | 1>;
}

/**
 * Starts the protocol on stdio. Answers `initialize` and `shutdown`, ends on `exit`, and
 * leaves everything else to the handlers you add to `peer`. Call `process.exit(await
 * sidecar.exit)` when it settles.
 */
export function createSidecar(options: SidecarOptions = {}): Sidecar {
  const input = options.input ?? (process.stdin as unknown as ByteSource);
  const output = options.output ?? (process.stdout as unknown as ByteSink);
  const peer = new RpcPeer(stdioTransport(input, output, options));
  let initialize: ProtocolInitializeParams | undefined;
  let shutDown = false;
  let finish: (code: 0 | 1) => void = () => {};
  const exit = new Promise<0 | 1>((resolve) => {
    finish = resolve;
  });

  peer.handle("initialize", (params) => {
    initialize ??= params;
    return { capabilities: options.capabilities ?? {} };
  });
  peer.handle("shutdown", () => {
    shutDown = true;
    return null;
  });
  peer.onNotification("exit", () => finish(shutDown ? 0 : 1));
  // The host closing stdin without `exit` ends the sidecar too.
  input.on("end", () => finish(shutDown ? 0 : 1));
  input.on("close", () => finish(shutDown ? 0 : 1));

  return {
    peer,
    get initialize() {
      return initialize;
    },
    exit,
  };
}
