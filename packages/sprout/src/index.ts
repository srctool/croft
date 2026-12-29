// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * @srctool/sprout: the TypeScript client for Croft's plugin API, used by sprout views
 * (over postMessage) and by Node or Bun sidecars (over stdio, from `@srctool/sprout/node`).
 * Spec: docs/design/05 - Host Development/03 - Plugin API.md
 */

/** The plugin API version this SDK speaks. */
export const API_VERSION = "0.10.2";

export * from "./framing.js";
export * from "./generated/api.js";
export * from "./helpers.js";
export * from "./media-source.js";
export * from "./rpc.js";
export * from "./transports.js";
export * from "./view.js";
