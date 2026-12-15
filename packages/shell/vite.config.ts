// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { defineConfig } from "vitest/config";

// Tauri's dev server expects a fixed port (crates/croft-host/tauri.conf.json devUrl).
export default defineConfig({
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  build: { target: "es2022", sourcemap: true },
  // `e2e/` belongs to Playwright.
  test: { include: ["src/**/*.test.ts"] },
});
