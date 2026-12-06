// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * @srctool/fake-host: an in-memory implementation of the plugin API for
 * `sprout dev --browser` and the shell's own tests (ADR-32, ADR-44).
 */

export * from "./bridge.js";
export * from "./host.js";
export * from "./memory-fs.js";
export * from "./permissions.js";
export * from "./uri.js";
