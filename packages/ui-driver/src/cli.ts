#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { writeFile } from "node:fs/promises";
import { createInterface } from "node:readline";
import { UiDriver } from "./driver.js";
import { handle, UiTools } from "./mcp.js";

const USAGE = `croft-ui: drive the Croft shell in headless Chromium (on its fake core)

  croft-ui serve            an MCP server on stdio: ui_open, ui_snapshot, ui_screenshot,
                            ui_click, ui_type, ui_wait, ui_close
  croft-ui shot <out.png> [path]
                            open a page (default /?platform=mac) and save a screenshot

PLAYWRIGHT_CHANNEL=chrome uses an installed Chrome instead of Playwright's Chromium.`;

async function serve(): Promise<void> {
  const tools = new UiTools((options) => UiDriver.launch(options));
  const lines = createInterface({ input: process.stdin });
  // One message per line, as MCP's stdio transport has it. Replies keep the order of the calls.
  let queue = Promise.resolve();
  lines.on("line", (line) => {
    queue = queue.then(async () => {
      let message: Record<string, unknown>;
      try {
        message = JSON.parse(line) as Record<string, unknown>;
      } catch {
        process.stdout.write(
          `${JSON.stringify({ jsonrpc: "2.0", id: null, error: { code: -32700, message: "Not JSON." } })}\n`,
        );
        return;
      }
      const reply = await handle(tools, message);
      if (reply !== null) process.stdout.write(`${JSON.stringify(reply)}\n`);
    });
  });
  await new Promise<void>((done) => lines.once("close", done));
  await queue;
  await tools.close();
}

async function shot(out: string | undefined, path: string | undefined): Promise<void> {
  if (!out) throw new Error("croft-ui shot needs a file to write.");
  const driver = await UiDriver.launch();
  try {
    await driver.open(path);
    await writeFile(out, await driver.screenshot());
    process.stdout.write(`Saved ${out}\n`);
  } finally {
    await driver.close();
  }
}

const [command, ...rest] = process.argv.slice(2);
try {
  if (command === "serve") await serve();
  else if (command === "shot") await shot(rest[0], rest[1]);
  else process.stdout.write(`${USAGE}\n`);
} catch (error) {
  process.stderr.write(`croft-ui: ${error instanceof Error ? error.message : error}\n`);
  process.exitCode = 1;
}
