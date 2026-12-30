// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { writeFile } from "node:fs/promises";
import type { LaunchOptions, WaitState } from "./driver.js";
import { type Target, UiError } from "./target.js";

/** What the tools need from a driver; `UiDriver` is one, the tests have another. */
export interface Driver {
  open(path?: string): Promise<string>;
  screenshot(target?: Target): Promise<Buffer>;
  snapshot(sprout?: string): Promise<string>;
  click(target: Target): Promise<void>;
  type(target: Target, text: string, submit?: boolean): Promise<void>;
  wait(target: Target, state?: WaitState, timeoutMs?: number): Promise<void>;
  close(): Promise<void>;
}

type Json = Record<string, unknown>;

interface Content {
  type: "text" | "image";
  text?: string;
  data?: string;
  mimeType?: string;
}

const targetProperties = {
  selector: { type: "string", description: "A CSS selector." },
  text: { type: "string", description: "Visible text (substring, ignoring case)." },
  role: { type: "string", description: "An ARIA role such as button or textbox." },
  name: { type: "string", description: "The accessible name, with `role`." },
  sprout: {
    type: "string",
    description: "A sprout's full id: look inside its view frame instead of the shell.",
  },
};

const tool = (
  name: string,
  description: string,
  properties: Json = {},
  required: string[] = [],
) => ({
  name,
  description,
  inputSchema: { type: "object", properties, required, additionalProperties: false },
});

export const TOOLS = [
  tool(
    "ui_open",
    "Start the shell in headless Chromium (on its fake core) and load a page. Sprout views run in Chromium here, not WebKit.",
    { path: { type: "string", description: "A path like /?platform=mac (the default)." } },
  ),
  tool("ui_snapshot", "The page as an accessibility tree, in text.", {
    sprout: targetProperties.sprout,
  }),
  tool(
    "ui_screenshot",
    "A PNG of the page, or of one element; with `path` also saved to that file.",
    { ...targetProperties, path: { type: "string", description: "Where to save the PNG." } },
  ),
  tool(
    "ui_click",
    "Click an element. Give exactly one of selector, text or role.",
    targetProperties,
  ),
  tool(
    "ui_type",
    "Fill a field with text. Give exactly one of selector, text or role.",
    {
      ...targetProperties,
      value: { type: "string", description: "What to type." },
      submit: { type: "boolean", description: "Press Enter afterwards." },
    },
    ["value"],
  ),
  tool("ui_wait", "Wait until an element is visible (or hidden, attached, detached).", {
    ...targetProperties,
    state: { enum: ["visible", "hidden", "attached", "detached"] },
    timeoutMs: { type: "number", description: "Default 5000." },
  }),
  tool("ui_close", "Close the browser and the shell's server."),
];

const str = (args: Json, key: string): string | undefined => {
  const value = args[key];
  if (value === undefined) return undefined;
  if (typeof value !== "string") throw new UiError(`\`${key}\` is a string.`);
  return value;
};

/** Only the keys that are there: `exactOptionalPropertyTypes` forbids `undefined` values. */
function targetOf(args: Json): Target {
  const out: Record<string, string> = {};
  for (const key of ["selector", "text", "role", "name", "sprout"] as const) {
    const value = str(args, key);
    if (value !== undefined) out[key] = value;
  }
  return out;
}

const text = (message: string): Content[] => [{ type: "text", text: message }];

/**
 * The ui_* tools over MCP. The driver starts on the first `ui_open` and ends on `ui_close`; a call
 * before that says so. Anything wrong with a call comes back as an error result the agent can read,
 * never as a crash of the server.
 */
export class UiTools {
  private driver: Driver | null = null;

  constructor(private readonly launch: (options?: LaunchOptions) => Promise<Driver>) {}

  async call(name: string, args: Json): Promise<{ content: Content[]; isError?: boolean }> {
    try {
      return { content: await this.dispatch(name, args) };
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      return { content: text(message), isError: true };
    }
  }

  private open(): Driver {
    if (this.driver === null) throw new UiError("Call ui_open first.");
    return this.driver;
  }

  private async dispatch(name: string, args: Json): Promise<Content[]> {
    switch (name) {
      case "ui_open": {
        this.driver ??= await this.launch();
        const path = str(args, "path");
        const title = await this.driver.open(path);
        return text(`Opened ${path ?? "/?platform=mac"}: ${title}`);
      }
      case "ui_snapshot":
        return text(await this.open().snapshot(str(args, "sprout")));
      case "ui_screenshot": {
        const target = targetOf(args);
        const png = await this.open().screenshot(Object.keys(target).length ? target : undefined);
        const path = str(args, "path");
        if (path !== undefined) await writeFile(path, png);
        return [
          { type: "image", data: png.toString("base64"), mimeType: "image/png" },
          ...(path === undefined ? [] : text(`Saved ${path}`)),
        ];
      }
      case "ui_click":
        await this.open().click(targetOf(args));
        return text("Clicked.");
      case "ui_type": {
        const value = str(args, "value");
        if (value === undefined) throw new UiError("`value` is what to type.");
        await this.open().type(targetOf(args), value, args.submit === true);
        return text("Typed.");
      }
      case "ui_wait": {
        const state = str(args, "state") as WaitState | undefined;
        const timeout = typeof args.timeoutMs === "number" ? args.timeoutMs : undefined;
        await this.open().wait(targetOf(args), state, timeout);
        return text("Found.");
      }
      case "ui_close": {
        await this.driver?.close();
        this.driver = null;
        return text("Closed.");
      }
      default:
        throw new UiError(`No tool called ${name}.`);
    }
  }

  async close(): Promise<void> {
    await this.driver?.close();
    this.driver = null;
  }
}

const PROTOCOL = "2025-06-18";

/** One JSON-RPC message in, the reply out (`null` for a notification). */
export async function handle(tools: UiTools, message: Json): Promise<Json | null> {
  const id = message.id;
  const reply = (result: Json): Json => ({ jsonrpc: "2.0", id: id as never, result });
  const fail = (code: number, text: string): Json => ({
    jsonrpc: "2.0",
    id: (id ?? null) as never,
    error: { code, message: text },
  });
  if (id === undefined) return null;
  const params = (message.params ?? {}) as Json;
  switch (message.method) {
    case "initialize":
      return reply({
        protocolVersion: PROTOCOL,
        capabilities: { tools: {} },
        serverInfo: { name: "croft-ui", version: "0.11.0" },
      });
    case "ping":
      return reply({});
    case "tools/list":
      return reply({ tools: TOOLS });
    case "tools/call": {
      const name = params.name;
      if (typeof name !== "string") return fail(-32602, "`name` is the tool's name.");
      return reply(await tools.call(name, (params.arguments ?? {}) as Json));
    }
    default:
      return fail(-32601, `No method ${String(message.method)}.`);
  }
}
