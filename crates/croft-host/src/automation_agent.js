// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

// The automation agent (headless Croft, H4). The app injects this into every frame of the real
// window, and only when it was started with CROFT_AUTOMATION=1. The top frame takes an operation
// from the host (`window.__croftAutomation.run`), runs it in the shell or hands it to a sprout's
// view frame by postMessage, and reports the result to the host's `automation_result` command.
//
// An operation: { op, sprout?, selector? | text? | role? (+ name?), value?, submit?, state?,
// timeoutMs? } with op one of snapshot, click, type, wait. Results are plain JSON:
// { ok: true, ... } or { ok: false, error }.
//
// The agent answers a permission prompt or an install dialog like any other element (Wiki's
// ruling, srctool/croft#221). The only gate is the host's: this script exists only in a run with
// CROFT_AUTOMATION=1, and its tools are `act` tools the user turned on for that agent.

(() => {
  "use strict";
  if (window.__croftAutomationInstalled) return;
  window.__croftAutomationInstalled = true;

  const FRAME_TIMEOUT_MS = 20000;
  const MAX_LINES = 3000;
  const POLL_MS = 50;

  const IMPLICIT = {
    a: (el) => (el.hasAttribute("href") ? "link" : null),
    button: () => "button",
    select: () => "combobox",
    textarea: () => "textbox",
    img: () => "img",
    nav: () => "navigation",
    main: () => "main",
    dialog: () => "dialog",
    ul: () => "list",
    ol: () => "list",
    li: () => "listitem",
    table: () => "table",
    h1: () => "heading",
    h2: () => "heading",
    h3: () => "heading",
    h4: () => "heading",
    h5: () => "heading",
    h6: () => "heading",
    input: (el) => {
      const type = (el.getAttribute("type") || "text").toLowerCase();
      if (["button", "submit", "reset"].includes(type)) return "button";
      if (type === "checkbox") return "checkbox";
      if (type === "radio") return "radio";
      if (type === "range") return "slider";
      if (type === "hidden") return null;
      return "textbox";
    },
  };

  /** Every root in the document, shadow roots included, in tree order. */
  function* roots(root = document) {
    yield root;
    for (const el of root.querySelectorAll("*")) {
      if (el.shadowRoot) yield* roots(el.shadowRoot);
    }
  }

  function* elements() {
    for (const root of roots()) yield* root.querySelectorAll("*");
  }

  const parentOf = (el) => el.parentElement || (el.getRootNode() instanceof ShadowRoot ? el.getRootNode().host : null);

  /**
   * A window nobody is looking at may have no layout at all (every rectangle is 0), and the CI
   * run of this agent saw exactly that: then the styles are all there is to go by.
   */
  const layoutless = () => document.documentElement.getBoundingClientRect().width === 0;

  function visible(el) {
    for (let at = el; at; at = parentOf(at)) {
      if (getComputedStyle(at).display === "none") return false;
    }
    const style = getComputedStyle(el);
    if (style.visibility === "hidden") return false;
    // `display: contents` has no box, so its rectangle is 0 while its children show.
    if (style.display === "contents") return true;
    const rect = el.getBoundingClientRect();
    return (rect.width > 0 && rect.height > 0) || layoutless();
  }

  const squash = (text) => (text || "").replace(/\s+/g, " ").trim();

  function role(el) {
    const given = (el.getAttribute("role") || "").split(/\s+/)[0];
    if (given) return given;
    const implicit = IMPLICIT[el.localName];
    return implicit ? implicit(el) : null;
  }

  function name(el) {
    const label = el.getAttribute("aria-label");
    if (label) return squash(label);
    const by = el.getAttribute("aria-labelledby");
    if (by) {
      const text = by
        .split(/\s+/)
        .map((id) => el.getRootNode().getElementById?.(id)?.textContent || "")
        .join(" ");
      if (squash(text)) return squash(text);
    }
    if (el.localName === "img") return squash(el.getAttribute("alt"));
    if (el.localName === "input") {
      const type = (el.getAttribute("type") || "text").toLowerCase();
      if (["button", "submit", "reset"].includes(type)) return squash(el.value);
      return squash(el.getAttribute("placeholder") || el.getAttribute("title"));
    }
    return squash(el.textContent) || squash(el.getAttribute("title"));
  }

  /** Visible text of the element itself, without what its child elements show. */
  function ownText(el) {
    let text = "";
    for (const node of el.childNodes) {
      if (node.nodeType === Node.TEXT_NODE) text += node.textContent;
    }
    return squash(text);
  }

  /**
   * The elements a CSS selector matches, shadow roots included. A selector with spaces is read as
   * descendant steps and each step may start in a shadow root of the one before, which is how the
   * shell's parts are written (`croft-sprout-button .fab`); other combinators stay in one root.
   */
  function bySelector(selector) {
    const direct = [];
    for (const root of roots()) direct.push(...root.querySelectorAll(selector));
    if (direct.length > 0 || !/\s/.test(selector.trim()) || /[>+~]/.test(selector)) return direct;
    let scopes = [document];
    for (const step of selector.trim().split(/\s+/)) {
      const next = [];
      for (const scope of scopes) {
        const inside = scope instanceof Document || scope instanceof ShadowRoot ? [scope] : [scope, ...(scope.shadowRoot ? [scope.shadowRoot] : [])];
        for (const at of inside) {
          for (const root of roots(at)) next.push(...root.querySelectorAll(step));
        }
      }
      scopes = [...new Set(next)];
    }
    return scopes;
  }

  /** The elements a target names, in tree order. */
  function find(target) {
    const given = ["selector", "text", "role"].filter((key) => target[key] !== undefined);
    if (given.length !== 1) throw new Error("Give exactly one of `selector`, `text` or `role`.");
    if (target.selector !== undefined) return bySelector(target.selector);
    if (target.text !== undefined) {
      const wanted = target.text.toLowerCase();
      return [...elements()].filter(
        (el) =>
          !["script", "style"].includes(el.localName) &&
          ownText(el).toLowerCase().includes(wanted),
      );
    }
    const wanted = (target.name || "").toLowerCase();
    return [...elements()].filter(
      (el) => role(el) === target.role && name(el).toLowerCase().includes(wanted),
    );
  }

  /** The first match that can be used: visible ones first. */
  function pick(target) {
    const found = find(target);
    return found.find(visible) || found[0] || null;
  }

  const missing = (target) => ({
    ok: false,
    error: `Nothing at ${JSON.stringify(target)} could be used.`,
  });

  function targetOf(op) {
    const target = {};
    for (const key of ["selector", "text", "role", "name"]) {
      if (op[key] !== undefined) target[key] = op[key];
    }
    if (target.name !== undefined && target.role === undefined) {
      throw new Error("`name` goes with `role`.");
    }
    return target;
  }

  function click(op) {
    const target = targetOf(op);
    const el = pick(target);
    if (!el || !visible(el)) return missing(target);
    el.scrollIntoView({ block: "center", inline: "center" });
    el.focus?.();
    const rect = el.getBoundingClientRect();
    const at = { bubbles: true, composed: true, clientX: rect.x + rect.width / 2, clientY: rect.y + rect.height / 2 };
    for (const type of ["pointerdown", "mousedown", "pointerup", "mouseup"]) {
      const Event = type.startsWith("pointer") ? PointerEvent : MouseEvent;
      el.dispatchEvent(new Event(type, at));
    }
    el.click();
    return { ok: true };
  }

  function setValue(el, value) {
    const proto = el.localName === "textarea" ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
    const setter = Object.getOwnPropertyDescriptor(proto, "value")?.set;
    if (setter) setter.call(el, value);
    else el.value = value;
  }

  function type(op) {
    const target = targetOf(op);
    const el = pick(target);
    if (!el || !visible(el)) return missing(target);
    if (typeof op.value !== "string") return { ok: false, error: "`value` is the text to type." };
    el.focus?.();
    if (el.isContentEditable) {
      el.textContent = op.value;
    } else if ("value" in el) {
      setValue(el, op.value);
    } else {
      return { ok: false, error: "That element can't be typed into." };
    }
    el.dispatchEvent(new InputEvent("input", { bubbles: true, composed: true, data: op.value, inputType: "insertText" }));
    el.dispatchEvent(new Event("change", { bubbles: true, composed: true }));
    if (op.submit) {
      for (const kind of ["keydown", "keypress", "keyup"]) {
        el.dispatchEvent(new KeyboardEvent(kind, { key: "Enter", code: "Enter", bubbles: true, composed: true }));
      }
    }
    return { ok: true };
  }

  async function wait(op) {
    const target = targetOf(op);
    const state = op.state || "visible";
    if (!["visible", "hidden", "attached", "detached"].includes(state)) {
      return { ok: false, error: "`state` is visible, hidden, attached or detached." };
    }
    const deadline = Date.now() + (op.timeoutMs ?? 5000);
    for (;;) {
      const found = find(target);
      const done =
        state === "visible" ? found.some(visible)
        : state === "hidden" ? !found.some(visible)
        : state === "attached" ? found.length > 0
        : found.length === 0;
      if (done) return { ok: true };
      if (Date.now() > deadline) return missing(target);
      await new Promise((tick) => setTimeout(tick, POLL_MS));
    }
  }

  /** The page as an indented list of roles and names, for an agent that can't see pixels. */
  function snapshot() {
    const lines = [];
    const walk = (node, depth) => {
      if (lines.length >= MAX_LINES || node.nodeType !== Node.ELEMENT_NODE) return;
      if (["script", "style", "template"].includes(node.localName) || !visible(node)) return;
      const kind = role(node);
      let next = depth;
      if (kind) {
        const label = name(node);
        lines.push(`${"  ".repeat(depth)}- ${kind}${label ? ` "${label.slice(0, 120)}"` : ""}`);
        next = depth + 1;
      } else {
        const own = ownText(node);
        if (own) {
          lines.push(`${"  ".repeat(depth)}- text "${own.slice(0, 120)}"`);
          next = depth + 1;
        }
      }
      for (const child of node.shadowRoot ? node.shadowRoot.children : []) walk(child, next);
      for (const child of node.children) walk(child, next);
    };
    walk(document.body, 0);
    return { ok: true, text: lines.join("\n") + (lines.length >= MAX_LINES ? "\n… (cut)" : "") };
  }

  /** What the window looks like to the script, for the self-test's log when a step fails. */
  function info() {
    const body = document.body.getBoundingClientRect();
    return {
      ok: true,
      text: JSON.stringify({
        inner: [window.innerWidth, window.innerHeight],
        body: [body.width, body.height],
        visibility: document.visibilityState,
        elements: [...elements()].length,
        roots: [...roots()].length,
        title: document.title,
        // What shell this is, when a wait finds nothing: which of its own parts are there at all.
        parts: [...new Set([...elements()].map((el) => el.localName).filter((tag) => tag.includes("-")))].slice(0, 60),
        sproutButtons: bySelector("croft-sprout-button").length,
        fabs: bySelector("croft-sprout-button .fab").length,
        hiddenCustom: [...elements()]
          .filter((el) => el.localName.includes("-") && !visible(el))
          .map((el) => el.localName)
          .slice(0, 20),
      }),
    };
  }

  const OPERATIONS = { click, type, wait, snapshot, info };

  async function runHere(op) {
    const operation = OPERATIONS[op.op];
    if (!operation) return { ok: false, error: `Unknown operation ${JSON.stringify(op.op)}.` };
    try {
      return await operation(op);
    } catch (error) {
      return { ok: false, error: error instanceof Error ? error.message : String(error) };
    }
  }

  // A sprout's view is a sandboxed frame of its own: it answers the shell, and only the shell.
  if (window.top !== window) {
    window.addEventListener("message", async (event) => {
      const data = event.data;
      if (event.source !== window.parent || !data || data.croftAutomation !== "op") return;
      const result = await runHere(data.op);
      window.parent.postMessage({ croftAutomation: "result", id: data.id, result }, "*");
    });
    return;
  }

  const waiting = new Map();
  window.addEventListener("message", (event) => {
    const data = event.data;
    const pending = data && data.croftAutomation === "result" ? waiting.get(data.id) : undefined;
    if (!pending || event.source !== pending.frame) return;
    waiting.delete(data.id);
    pending.done(data.result);
  });

  function frameOf(sprout) {
    const wanted = `.instance[data-sprout="${sprout.replaceAll('"', '\\"')}"] iframe`;
    for (const root of roots()) {
      const frame = root.querySelector(wanted);
      if (frame) return frame;
    }
    return null;
  }

  function inFrame(id, sprout, op) {
    const frame = frameOf(sprout);
    if (!frame?.contentWindow) {
      return Promise.resolve({ ok: false, error: `${sprout} has no view open.` });
    }
    return new Promise((done) => {
      const timer = setTimeout(() => {
        waiting.delete(id);
        done({ ok: false, error: `${sprout}'s view didn't answer.` });
      }, (op.timeoutMs ?? 0) + FRAME_TIMEOUT_MS);
      waiting.set(id, {
        frame: frame.contentWindow,
        done: (result) => {
          clearTimeout(timer);
          done(result);
        },
      });
      const { sprout: _sprout, ...inside } = op;
      frame.contentWindow.postMessage({ croftAutomation: "op", id, op: inside }, "*");
    });
  }

  window.__croftAutomation = {
    /** Runs `op`, then tells the host the result under `id`. */
    async run(id, op) {
      const result = op.sprout ? await inFrame(id, op.sprout, op) : await runHere(op);
      await window.__TAURI_INTERNALS__.invoke("automation_result", {
        id,
        result: JSON.stringify(result),
      });
    },
  };
})();
