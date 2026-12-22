// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The automation agent the real window injects (`crates/croft-host/src/automation_agent.js`), run
 * in Chromium on a small page with a shadow root and a sprout frame, because WebKit has no CDP and
 * CI has no hidden window. Run with `pnpm --filter @srctool/ui-driver test:browser`.
 */

import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { type Browser, chromium, type Page } from "playwright-core";

const AGENT = fileURLToPath(
  new URL("../../../crates/croft-host/src/automation_agent.js", import.meta.url),
);

/** What the host's `automation_result` command was told. */
interface Told {
  id: number;
  result: string;
}

/** The shell in miniature: a shadow root, a sprout's frame, and a permission prompt. */
function buildShell(): void {
  const view =
    '<!doctype html><body><button id="go">Run it</button><input aria-label="Title"></body>';
  class MyShell extends HTMLElement {
    constructor() {
      super();
      const root = this.attachShadow({ mode: "open" });
      root.innerHTML =
        '<button id="open">Open picker</button><p id="hits">0</p><input aria-label="Name">' +
        '<div style="display:contents"><div style="display:contents"><span>Wrapped words</span></div></div>' +
        '<div class="instance" data-sprout="test.sprout"><iframe></iframe></div>' +
        '<croft-permission-prompt id="ask"></croft-permission-prompt>';
      root.querySelector("iframe")?.setAttribute("srcdoc", view);
      root.getElementById("open")?.addEventListener("click", () => {
        const hits = root.getElementById("hits");
        if (hits) hits.textContent = String(Number(hits.textContent) + 1);
      });
      const ask = root.getElementById("ask");
      ask
        ?.attachShadow({ mode: "open" })
        .appendChild(document.createElement("button"))
        .append("Allow");
    }
  }
  customElements.define("my-shell", MyShell);
  document.body.appendChild(document.createElement("my-shell"));
  const w = window as unknown as { told: unknown[]; __TAURI_INTERNALS__: unknown };
  w.told = [];
  w.__TAURI_INTERNALS__ = {
    invoke: async (name: string, args: object) => {
      w.told.push({ name, ...args });
    },
  };
}

let browser: Browser;
let page: Page;
let next = 0;

before(async () => {
  browser = await chromium.launch({
    headless: true,
    ...(process.env.PLAYWRIGHT_CHANNEL ? { channel: process.env.PLAYWRIGHT_CHANNEL } : {}),
  });
  page = await browser.newPage();
  await page.setContent("<!doctype html><body></body>");
  await page.evaluate(buildShell);
  await page.waitForFunction(
    () =>
      document
        .querySelector("my-shell")
        ?.shadowRoot?.querySelector("iframe")
        ?.contentDocument?.getElementById("go") != null,
  );
  // The real window injects the agent into every frame; here both get it by hand.
  for (const frame of page.frames()) await frame.addScriptTag({ path: AGENT });
});
after(async () => {
  await browser.close();
});

/** Runs an operation the way the host does and reads what the agent reported. */
async function run(op: Record<string, unknown>): Promise<Record<string, unknown>> {
  const id = ++next;
  await page.evaluate(
    ([id, op]) =>
      (
        window as unknown as { __croftAutomation: { run(id: number, op: unknown): Promise<void> } }
      ).__croftAutomation.run(id as number, op),
    [id, op] as const,
  );
  const told = (await page.evaluate(() => (window as unknown as { told: Told[] }).told)) as Told[];
  const mine = told.find((t) => t.id === id);
  assert.ok(mine, "the agent reported nothing");
  return JSON.parse(mine.result) as Record<string, unknown>;
}

test("FR-26 a click reaches a button inside a shadow root, by selector, text and role", async () => {
  assert.deepEqual(await run({ op: "click", selector: "#open" }), { ok: true });
  assert.deepEqual(await run({ op: "click", text: "Open picker" }), { ok: true });
  assert.deepEqual(await run({ op: "click", role: "button", name: "Open picker" }), { ok: true });
  assert.equal(
    await page.evaluate(
      () => document.querySelector("my-shell")?.shadowRoot?.getElementById("hits")?.textContent,
    ),
    "3",
  );
});

test("FR-26 a selector with a space reaches through a shadow root, as the shell's own are written", async () => {
  assert.deepEqual(await run({ op: "wait", selector: "my-shell #open", timeoutMs: 500 }), {
    ok: true,
  });
  assert.deepEqual(await run({ op: "click", selector: "my-shell .instance iframe" }), { ok: true });
});

test("FR-26 typing fills a field and fires the events a framework listens to", async () => {
  await page.evaluate(() => {
    const field = document.querySelector("my-shell")?.shadowRoot?.querySelector("input");
    (window as unknown as { seen: string[] }).seen = [];
    for (const kind of ["input", "change"]) {
      field?.addEventListener(kind, () =>
        (window as unknown as { seen: string[] }).seen.push(kind),
      );
    }
  });
  assert.deepEqual(await run({ op: "type", role: "textbox", name: "Name", value: "Ada" }), {
    ok: true,
  });
  assert.equal(
    await page.evaluate(
      () => document.querySelector("my-shell")?.shadowRoot?.querySelector("input")?.value,
    ),
    "Ada",
  );
  assert.deepEqual(await page.evaluate(() => (window as unknown as { seen: string[] }).seen), [
    "input",
    "change",
  ]);
});

test("FR-26 a target inside a sprout's frame is reached through the shell, and only there", async () => {
  assert.deepEqual(
    await run({ op: "type", sprout: "test.sprout", role: "textbox", name: "Title", value: "Hi" }),
    { ok: true },
  );
  const value = await page.frames()[1]?.evaluate(() => document.querySelector("input")?.value);
  assert.equal(value, "Hi");
  const none = await run({ op: "click", sprout: "no.such", selector: "#go" });
  assert.equal(none.ok, false);
  assert.match(String(none.error), /no\.such has no view open/);
});

test("FR-26 wait ends when the element is there, and names the target when it is not", async () => {
  assert.deepEqual(await run({ op: "wait", selector: "#open", timeoutMs: 500 }), { ok: true });
  const lost = await run({ op: "wait", selector: "#nothing-here", timeoutMs: 200 });
  assert.equal(lost.ok, false);
  assert.match(String(lost.error), /#nothing-here/);
  assert.deepEqual(
    await run({ op: "wait", selector: "#nothing-here", state: "detached", timeoutMs: 200 }),
    { ok: true },
  );
});

test("FR-26 info says how big the window looks to the script", async () => {
  const info = await run({ op: "info" });
  assert.equal(info.ok, true);
  const seen = JSON.parse(String(info.text)) as { inner: number[]; elements: number };
  assert.ok((seen.inner[0] ?? 0) > 0 && seen.elements > 0);
});

test("FR-26 the snapshot lists roles and names, shadow roots and all", async () => {
  const shot = await run({ op: "snapshot" });
  assert.equal(shot.ok, true);
  const text = String(shot.text);
  assert.match(text, /- button "Open picker"/);
  assert.match(text, /- textbox "Name"/);
  // A wrapper with `display: contents` has no box of its own, and the shell is full of them.
  assert.match(text, /Wrapped words/);
});

test("FR-41 the agent answers a permission prompt like any element (Wiki's ruling; the host gates it)", async () => {
  assert.deepEqual(await run({ op: "click", role: "button", name: "Allow" }), { ok: true });
});

test("FR-26 a bad operation is an error, not a hang", async () => {
  assert.equal((await run({ op: "dance" })).ok, false);
  assert.equal((await run({ op: "click", selector: "a", text: "b" })).ok, false);
  assert.equal((await run({ op: "click", name: "x" })).ok, false);
});
