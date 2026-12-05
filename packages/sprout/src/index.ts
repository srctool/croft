// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * @srctool/sprout: the TypeScript client for Croft's plugin API, used by sprout views
 * (over postMessage) and by Node or Bun sidecars (over stdio). Built in L0-4.
 * Spec: docs/design/05 - Host Development/03 - Plugin API.md
 */

/** The plugin API version this SDK speaks. */
export const API_VERSION = "0.0.0";

export * from "./generated/api.js";
