// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { type ChildProcess, spawn } from "node:child_process";
import { createServer } from "node:net";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { type Browser, chromium, type Page } from "playwright-core";
import { resolve, type Target, UiError } from "./target.js";

export interface LaunchOptions {
  /** Where the shell is already served; otherwise the driver starts the shell's own dev server. */
  readonly url?: string;
  /** The shell's folder (`packages/shell`); defaults to the sibling of this package. */
  readonly shellDir?: string;
  /** `chrome` uses an installed Chrome; default `$PLAYWRIGHT_CHANNEL`, else Playwright's Chromium. */
  readonly channel?: string;
  /** Visible window, for a person watching. Default headless. */
  readonly headed?: boolean;
}

export type WaitState = "visible" | "hidden" | "attached" | "detached";

const SHELL_DIR = fileURLToPath(new URL("../../shell", import.meta.url));
const START_TIMEOUT_MS = 30_000;
/** The shell enters its fake core with this query (the same one the shell's e2e tests use). */
const DEFAULT_PATH = "/?platform=mac";

/** A free local port: ask the OS, then give it back. */
async function freePort(): Promise<number> {
  return await new Promise((done, fail) => {
    const server = createServer();
    server.once("error", fail);
    server.listen(0, "127.0.0.1", () => {
      const address = server.address();
      server.close(() => {
        if (address && typeof address === "object") done(address.port);
        else fail(new Error("no port"));
      });
    });
  });
}

async function answers(url: string): Promise<boolean> {
  try {
    return (await fetch(url)).ok;
  } catch {
    return false;
  }
}

/**
 * The shell in headless Chromium, on the shell's fake core (a browser has no Tauri). Sprout views
 * run in Chromium here, not WebKit; H4 adds the real window.
 */
export class UiDriver {
  private constructor(
    private readonly browser: Browser,
    private readonly page: Page,
    private readonly base: string,
    private readonly server: ChildProcess | null,
  ) {}

  static async launch(options: LaunchOptions = {}): Promise<UiDriver> {
    let server: ChildProcess | null = null;
    let base = options.url;
    if (base === undefined) {
      const dir = options.shellDir ?? SHELL_DIR;
      const port = await freePort();
      base = `http://127.0.0.1:${port}`;
      server = spawn(
        process.execPath,
        [
          join(dir, "node_modules/vite/bin/vite.js"),
          "--host",
          "127.0.0.1",
          "--port",
          String(port),
          "--strictPort",
        ],

        { cwd: dir, stdio: "ignore" },
      );
      const deadline = Date.now() + START_TIMEOUT_MS;
      while (!(await answers(base))) {
        if (server.exitCode !== null || Date.now() > deadline) {
          server.kill();
          throw new UiError("The shell's dev server didn't start. Is `pnpm install` done?");
        }
        await new Promise((tick) => setTimeout(tick, 200));
      }
    }
    try {
      const channel = options.channel ?? process.env.PLAYWRIGHT_CHANNEL;
      const browser = await chromium.launch({
        headless: !options.headed,
        ...(channel ? { channel } : {}),
      });
      const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
      return new UiDriver(browser, page, base, server);
    } catch (error) {
      server?.kill();
      throw new UiError(
        `The browser didn't start: ${error instanceof Error ? error.message.split("\n")[0] : error}. ` +
          "Install one with `pnpm --filter @srctool/croft-shell exec playwright install chromium`, " +
          "or set PLAYWRIGHT_CHANNEL=chrome.",
      );
    }
  }

  /** Loads a page of the shell and returns its title. */
  async open(path: string = DEFAULT_PATH): Promise<string> {
    if (!path.startsWith("/")) throw new UiError("`path` starts with /, like /?platform=mac.");
    await this.page.goto(new URL(path, this.base).toString());
    return await this.page.title();
  }

  async screenshot(target?: Target): Promise<Buffer> {
    if (target === undefined) return await this.page.screenshot();
    return await resolve(this.page, target).first().screenshot();
  }

  /** The page as the accessibility tree reads it, for an agent that can't look at pixels. */
  async snapshot(sprout?: string): Promise<string> {
    return await resolve(this.page, { selector: "body", ...(sprout ? { sprout } : {}) })
      .first()
      .ariaSnapshot();
  }

  async click(target: Target): Promise<void> {
    await this.run(() => resolve(this.page, target).first().click({ timeout: 5000 }), target);
  }

  async type(target: Target, text: string, submit = false): Promise<void> {
    await this.run(async () => {
      const where = resolve(this.page, target).first();
      await where.fill(text, { timeout: 5000 });
      if (submit) await where.press("Enter");
    }, target);
  }

  async wait(target: Target, state: WaitState = "visible", timeoutMs = 5000): Promise<void> {
    await this.run(
      () => resolve(this.page, target).first().waitFor({ state, timeout: timeoutMs }),
      target,
    );
  }

  async close(): Promise<void> {
    await this.browser.close().catch(() => undefined);
    this.server?.kill();
  }

  /** Playwright's timeout message is long; say what was missing instead. */
  private async run(call: () => Promise<unknown>, target: Target): Promise<void> {
    try {
      await call();
    } catch (error) {
      if (error instanceof UiError) throw error;
      const what = JSON.stringify(target);
      throw new UiError(
        `Nothing at ${what} could be used in time: ${error instanceof Error ? error.message.split("\n")[0] : error}`,
      );
    }
  }
}
