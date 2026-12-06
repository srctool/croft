// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { defineConfig, devices } from "@playwright/test";

// `PLAYWRIGHT_CHANNEL=chrome` uses an installed Chrome instead of Playwright's own Chromium.
const channel = process.env.PLAYWRIGHT_CHANNEL;

export default defineConfig({
  testDir: "e2e",
  forbidOnly: !!process.env.CI,
  use: { baseURL: "http://localhost:5174" },
  webServer: {
    command: "node node_modules/vite/bin/vite.js --port 5174 --strictPort",
    url: "http://localhost:5174",
    reuseExistingServer: !process.env.CI,
  },
  projects: [
    { name: "chromium", use: { ...devices["Desktop Chrome"], ...(channel ? { channel } : {}) } },
    { name: "webkit", use: { ...devices["Desktop Safari"] } },
  ],
});
