// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import {
  API_VERSION,
  ErrorCode,
  METHODS,
  type ProtocolInitializeParams,
  RpcError,
} from "@srctool/sprout";
import { MemoryFs } from "./memory-fs.js";
import { type Permission, permissionFor } from "./permissions.js";
import { makeUri, parseUri } from "./uri.js";

/** What `sprout dev` reads from `sprout.toml`. The manifest schema itself is L0-6's. */
export interface FakeManifest {
  id: string;
  name: string;
  version: string;
  api?: string;
  /** Flat permission names: `fs.read`, `fs.write`, `process`, `network`, `secrets`, `terminal`, `clipboard.read`, `clipboard.write`. */
  permissions: string[];
  views: Array<{ id: string; entry: string; area?: "side" | "main" | "bottom" }>;
  /** `[[contributes.commands]]`: registered for the sprout, as the `commands` schema says. */
  commands?: Array<{ id: string; title: string }>;
  /** Whether the manifest declares a sidecar. */
  sidecar: boolean;
  /** `[[contributes.workbench.layouts]]` (ADR-68); the first is current at the start. */
  layouts?: Array<{ id: string; title: string }>;
  /** `[[contributes.openers]]`: `sprout dev --open` hands a resource to the first. */
  openers?: Array<{ id?: string; view?: string }>;
  /** `[[contributes.companions]]`: the views `companions.show` may show (ADR-52). */
  companions?: Array<{ id: string }>;
  /** `[[contributes.windows]]`: the tool windows `ui.openWindow` may open (FR-68). */
  windows?: Array<{ id: string; view: string }>;
}

/** One side of a sprout the fake host talks to: its view, or its sidecar. */
export interface Endpoint {
  request(method: string, params?: unknown): Promise<unknown>;
  notify(method: string, params?: unknown): void;
}

export interface CallContext {
  /** Which half of the sprout calls: the shell bridge sets it, so a frame can't forge it. */
  endpoint: string;
}

export interface CallRecord {
  endpoint: string;
  method: string;
  outcome: "ok" | "denied" | "error";
  /** The JSON-RPC error code, for denied and error. */
  code?: number;
}

export interface FakeHostOptions {
  manifest: FakeManifest;
  project?: { id: string; name: string };
  /** Seeds the project: path inside the project to text content. */
  files?: Record<string, string>;
  /** Seeds binary files (images, video): path inside the project to base64. */
  binaryFiles?: Record<string, string>;
  settings?: Record<string, unknown>;
  locale?: string;
  theme?: Record<string, string>;
  /** The OS folder `fs.localPath` answers inside; a virtual `/croft-fake/<project>` by default. */
  localRoot?: string;
  /** The kind of field the sprout is in (`fields.current`); a project field by default. */
  fieldMode?: "project" | "general";
  /** The paths `storage.path` and `storage.cachePath` return (OS paths, for sidecars). */
  storagePath?: string;
  cachePath?: string;
  /** Answers for `ui.quickPick`, `ui.input` and `ui.confirm`, in order; defaults otherwise. */
  answers?: {
    quickPick?: Array<string[] | null>;
    input?: Array<string | null>;
    confirm?: boolean[];
    /** Answers for `ui.resourceMenu`: the chosen item id, or null for a dismissed menu. */
    resourceMenu?: Array<string | null>;
  };
  /**
   * Whether `fs.streamUrl` serves a URL (the default, as on macOS and Windows) or answers `-32004`
   * as the real host does on Linux (ADR-70), so a sprout can try the pull path in `sprout dev`.
   */
  streamUrls?: boolean;
  now?: () => number;
}

type Handler = (context: CallContext, params: Record<string, unknown>) => unknown;

const textEncoder = new TextEncoder();
const textDecoder = new TextDecoder();

function toBase64(bytes: Uint8Array): string {
  let binary = "";
  for (const byte of bytes) binary += String.fromCharCode(byte);
  return btoa(binary);
}

function fromBase64(text: string): Uint8Array {
  const binary = atob(text);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
  return bytes;
}

const invalid = (message: string) =>
  new RpcError(ErrorCode.InvalidParams, message, { code: "croft-fake-host-params-invalid" });

/** The folder a `file://` address names, or `null` when it is not one on this device. */
function fileUriPath(uri: string): string | null {
  const match = /^file:\/\/(?:localhost)?(\/.*)$/.exec(uri);
  if (!match?.[1]) return null;
  try {
    return decodeURIComponent(match[1]);
  } catch {
    return null;
  }
}

/** The real host's rule for a topic: letters, digits and `.`, `-`, `_`, at most 128 characters. */
function topicOf(params: Record<string, unknown>): string {
  const topic = str(params, "topic");
  if (topic.length > 128 || !/^[A-Za-z0-9._-]+$/.test(topic)) {
    throw invalid("A topic is letters, digits and `.`, `-`, `_`.");
  }
  return topic;
}

function str(params: Record<string, unknown>, key: string): string {
  const value = params[key];
  if (typeof value !== "string" || value === "")
    throw invalid(`\`${key}\` must be a non-empty string`);
  return value;
}

function optStr(params: Record<string, unknown>, key: string): string | undefined {
  const value = params[key];
  if (value === undefined) return undefined;
  if (typeof value !== "string") throw invalid(`\`${key}\` must be a string`);
  return value;
}

/** A path on the sprout's device goes to its sidecar, never to a view (ADR-58). */
function sidecarOnly(context: CallContext, method: string): void {
  if (context.endpoint !== "sidecar") {
    throw new RpcError(ErrorCode.PermissionDenied, "Permission denied", {
      code: "croft-fake-host-call-view",
      detail: `${method} gives a path, which only a sprout's sidecar gets`,
    });
  }
}

function unavailable(what: string): RpcError {
  return new RpcError(ErrorCode.NotAvailable, `The fake host has no ${what}.`, {
    code: "croft-fake-host-notAvailable",
  });
}

/**
 * An in-memory plugin API (ADR-44, FR-40): enough of every namespace for a sprout author to
 * build and test views and sidecars without Croft, with the manifest's permissions
 * enforced. It models nothing the OS does: `process`, `terminal`, `http` and `tools` answer
 * `-32004` once permission is granted.
 */
export class FakeHost {
  readonly manifest: FakeManifest;
  readonly fs: MemoryFs;
  readonly project: { id: string; name: string };
  /** Every call, in order, for tests and the shell's log. */
  readonly calls: CallRecord[] = [];
  readonly notifications: Array<{ level: string; title?: string; message: string }> = [];
  readonly statusItems = new Map<string, Record<string, unknown>>();
  /** The strip the sprout sent with `ui.setTabs`, as the host would draw it (`null`: none sent). */
  tabs: { tabs: readonly Record<string, unknown>[]; activeId?: string } | null = null;
  /** The tool windows the sprout opened, by id, with the params each last got. */
  readonly windows = new Map<string, Record<string, unknown>>();
  readonly commands = new Map<string, { title: string; endpoint: string }>();
  /** The commands whose menu item the sprout checked (`commands.setChecked`). */
  readonly checkedCommands = new Set<string>();
  readonly jobs = new Map<
    string,
    { title: string; fraction?: number; message?: string; done: boolean; error?: string }
  >();
  readonly progress = new Map<string, Record<string, unknown>>();
  readonly streams = new Map<
    string,
    { kind: string; chunks: Uint8Array[]; closed: boolean; read: number; file?: boolean }
  >();
  readonly switchers = new Map<string, { items: unknown[]; current?: string }>();
  readonly companions = new Set<string>();
  /** Files `fs.reveal` was asked to show. */
  readonly revealed: string[] = [];
  /** Every `ui.resourceMenu` call (the fake host draws no menu: the answer comes from `answers`). */
  readonly menus: Array<Record<string, unknown>> = [];
  /** Resources `openers.open` handed to the OS (`target: "system"`). */
  readonly openedBySystem: string[] = [];
  /** The layout ids `workbench.setLayout` switched to, in order, with their params. */
  /** The `open` values `workbench.setSide` was given, in order. */
  readonly sideChanges: boolean[] = [];
  readonly layoutChanges: Array<{ layoutId: string; params?: unknown }> = [];
  /** The text clipboard (`text/plain`). */
  clipboardText: string | undefined;
  /** Whether the host has the view in full screen. */
  fullScreen = false;
  badge: { count?: number; dot?: boolean } = {};

  readonly #options: FakeHostOptions;
  readonly #permissions: Set<string>;
  readonly #endpoints = new Map<string, Endpoint>();
  #selection: string[] = [];
  readonly #kinds = new Set<string>();
  readonly #subscriptions = new Map<string, Set<string>>();
  readonly #watches = new Map<string, { endpoint: string; key: string }>();
  readonly #settings: Map<string, unknown>;
  readonly #secrets = new Map<string, string>();
  readonly #answers: {
    quickPick: Array<string[] | null>;
    input: Array<string | null>;
    confirm: boolean[];
    resourceMenu: Array<string | null>;
  };
  #layout: string | undefined;
  #sideOpen = true;
  #sideWidth = 240;
  readonly #handlers: Record<string, Handler>;
  #nextId = 1;

  constructor(options: FakeHostOptions) {
    this.#options = options;
    this.manifest = options.manifest;
    this.project = options.project ?? { id: "demo", name: "demo" };
    this.fs = new MemoryFs(options.now);
    this.fs.mkdirs(this.project.id);
    for (const [path, content] of Object.entries(options.files ?? {})) {
      this.fs.write(`${this.project.id}/${path}`, textEncoder.encode(content), true);
    }
    for (const [path, content] of Object.entries(options.binaryFiles ?? {})) {
      this.fs.write(`${this.project.id}/${path}`, fromBase64(content), true);
    }
    this.#permissions = new Set(options.manifest.permissions);
    // The sidecar runs a sprout's declared commands; without one, the view does. A half that
    // calls `commands.register` for the same id takes it over.
    const runner = options.manifest.sidecar ? "sidecar" : "view";
    for (const { id, title } of options.manifest.commands ?? []) {
      this.commands.set(id, { title, endpoint: runner });
    }
    this.#settings = new Map(Object.entries(options.settings ?? {}));
    this.#answers = {
      quickPick: [...(options.answers?.quickPick ?? [])],
      input: [...(options.answers?.input ?? [])],
      confirm: [...(options.answers?.confirm ?? [])],
      resourceMenu: [...(options.answers?.resourceMenu ?? [])],
    };
    this.#layout = options.manifest.layouts?.[0]?.id;
    this.#handlers = this.#buildHandlers();
  }

  /** The bytes written to a stream so far, or `undefined` for an unknown id. */
  streamBytes(streamId: string): Uint8Array | undefined {
    const stream = this.streams.get(streamId);
    if (!stream) return undefined;
    const bytes = new Uint8Array(stream.chunks.reduce((sum, chunk) => sum + chunk.length, 0));
    let offset = 0;
    for (const chunk of stream.chunks) {
      bytes.set(chunk, offset);
      offset += chunk.length;
    }
    return bytes;
  }

  #openStream(params: Record<string, unknown>) {
    const stream = this.streams.get(str(params, "streamId"));
    if (!stream || stream.closed) throw invalid("`streamId` is not an open stream");
    return stream;
  }

  /** Connects one half of the sprout; `name` is "view" or "sidecar". */
  attach(name: string, endpoint: Endpoint): void {
    this.#endpoints.set(name, endpoint);
  }

  detach(name: string): void {
    this.#endpoints.delete(name);
    this.#subscriptions.delete(name);
    for (const [id, watch] of [...this.#watches])
      if (watch.endpoint === name) this.#watches.delete(id);
  }

  /** The `initialize` params the host sends to each half after it connects. */
  initializeParams(): ProtocolInitializeParams {
    return {
      apiVersion: API_VERSION,
      sprout: { id: this.manifest.id, version: this.manifest.version },
      field: { id: "software" },
      device: { id: "local" },
      locale: this.#options.locale ?? "en",
      theme: this.#options.theme ?? {},
    };
  }

  /** Sends `initialize`, then `initialized`, to one half (the view too, by ruling). */
  async start(name: string): Promise<unknown> {
    const endpoint = this.#endpoint(name);
    const result = await endpoint.request("initialize", this.initializeParams());
    endpoint.notify("initialized");
    return result;
  }

  /**
   * The host handing resources to this sprout's opener (`openers.handle`, ADR-67), as the file
   * tree, Open With or a drop does. Resolves with the sprout's answer.
   */
  async openUris(
    uris: string[],
    options: { openerId: string; viewId?: string; layoutId?: string; reason?: string },
  ): Promise<{ handled: boolean }> {
    const target = this.#endpoints.has("view") ? "view" : "sidecar";
    const result = await this.#endpoint(target).request("openers.handle", {
      uris,
      reason: "open",
      ...options,
    });
    return result as { handled: boolean };
  }

  /** Sends `shutdown`, then `exit`, to one half. */
  async stop(name: string): Promise<void> {
    const endpoint = this.#endpoints.get(name);
    if (!endpoint) return;
    try {
      await endpoint.request("shutdown");
    } finally {
      endpoint.notify("exit");
    }
  }

  /** Calls a method on one half of the sprout: how the host asks for `mcp.call`, `commands.execute`, ... */
  request(name: string, method: string, params?: unknown): Promise<unknown> {
    return this.#endpoint(name).request(method, params);
  }

  /** Sends a notification to one half of the sprout (`lifecycle.hidden`, `lifecycle.shown`, ...). */
  notify(name: string, method: string, params?: unknown): void {
    this.#endpoint(name).notify(method, params);
  }

  /** The user dragged the side area to `width` px: tells every view (`workbench.sideChanged`). */
  resizeSide(width: number): void {
    this.#sideWidth = Math.max(0, Math.round(width));
    this.#tellSide();
  }

  #requireSideView(): void {
    if (!this.manifest.views.some((view) => view.area === "side")) {
      throw unavailable("side area (the manifest declares no view in it)");
    }
  }

  #tellSide(): void {
    for (const endpoint of this.#endpoints.values()) {
      endpoint.notify("workbench.sideChanged", { open: this.#sideOpen, width: this.#sideWidth });
    }
  }

  /** Delivers a host event (`project.activated`, `theme.changed`, ...) to its subscribers. */
  emit(topic: string, payload: unknown): void {
    for (const [name, topics] of this.#subscriptions) {
      if (topics.has(topic)) this.#endpoints.get(name)?.notify("events.event", { topic, payload });
    }
  }

  /** Handles a call from a sprout. Throws an {@link RpcError} as the real host would answer. */
  async call(context: CallContext, method: string, params: unknown): Promise<unknown> {
    const record: CallRecord = { endpoint: context.endpoint, method, outcome: "ok" };
    this.calls.push(record);
    try {
      this.#check(method);
      const handler = this.#handlers[method];
      if (!handler) {
        throw new RpcError(
          ErrorCode.MethodNotFound,
          `${method} is not a method a sprout can call.`,
          {
            code: "croft-fake-host-methodNotFound",
          },
        );
      }
      const result = await handler(context, (params ?? {}) as Record<string, unknown>);
      return result === undefined ? null : result;
    } catch (error) {
      const rpc =
        error instanceof RpcError
          ? error
          : new RpcError(ErrorCode.InternalError, "Internal error", {
              code: "croft-fake-host-internal",
              detail: error instanceof Error ? error.message : String(error),
            });
      record.outcome = rpc.code === ErrorCode.PermissionDenied ? "denied" : "error";
      record.code = rpc.code;
      throw rpc;
    }
  }

  /** Reads a file of the project as text, for tests and the shell. */
  readText(path: string): string {
    return textDecoder.decode(this.fs.read(`${this.project.id}/${path}`));
  }

  /** A running job of this sprout, by the token in the params. */
  #job(params: Record<string, unknown>): {
    done: boolean;
    fraction?: number;
    message?: string;
    error?: string;
    title: string;
  } {
    const job = this.jobs.get(str(params, "token"));
    if (!job || job.done) {
      throw new RpcError(ErrorCode.NotFound, "No such job.", {
        code: "croft-fake-host-jobs-notFound",
      });
    }
    return job;
  }

  #declaredCompanion(params: Record<string, unknown>): string {
    const id = str(params, "viewId");
    if (!this.manifest.companions?.some((companion) => companion.id === id)) {
      throw new RpcError(ErrorCode.NotFound, "This sprout has no such companion.", {
        code: "croft-companions-call-notFound",
      });
    }
    return id;
  }

  #endpoint(name: string): Endpoint {
    const endpoint = this.#endpoints.get(name);
    if (!endpoint) {
      throw new RpcError(ErrorCode.NotAvailable, `The ${name} isn't connected.`, {
        code: "croft-fake-host-endpoint-missing",
      });
    }
    return endpoint;
  }

  /** The broker, in miniature: a method that needs a permission fails unless it was declared. */
  #check(method: string): void {
    const needed: Permission | undefined = permissionFor(method);
    if (needed && !this.#permissions.has(needed)) {
      throw new RpcError(ErrorCode.PermissionDenied, "Permission denied", {
        code: "croft-fake-host-broker-denied",
        detail: `${method} needs \`${needed}\`, which ${this.manifest.id} doesn't declare`,
      });
    }
  }

  /** `fs` is scoped to the open project. */
  #key(uri: string): string {
    const parsed = parseUri(uri);
    // A query names no file of its own: only an opener is handed one (the real host's rule).
    if (parsed.device !== "local" || parsed.project !== this.project.id || parsed.query) {
      throw new RpcError(ErrorCode.PermissionDenied, "Permission denied", {
        code: "croft-fake-host-broker-scope",
        detail: `${uri} is outside the project ${this.project.id}`,
      });
    }
    return parsed.path ? `${parsed.project}/${parsed.path}` : parsed.project;
  }

  #uriOf(key: string): string {
    const rest = key.slice(this.project.id.length + 1);
    return makeUri(this.project.id, rest);
  }

  #changed(kind: "created" | "modified" | "removed" | "renamed", key: string): void {
    for (const [watchId, watch] of this.#watches) {
      if (key !== watch.key && !key.startsWith(`${watch.key}/`)) continue;
      this.#endpoints.get(watch.endpoint)?.notify("fs.changed", {
        watchId,
        root: this.#uriOf(watch.key),
        paths: [this.#uriOf(key)],
        kind,
      });
    }
  }

  #buildHandlers(): Record<string, Handler> {
    const handlers: Record<string, Handler> = {
      "commands.register": (context, params) => {
        // As the real host: `owner.area.verb`, two or more dotted names (the manifest's pattern).
        if (!/^[a-z][A-Za-z0-9-]*(\.[A-Za-z][A-Za-z0-9-]*)+$/.test(str(params, "id"))) {
          throw invalid(`\`${str(params, "id")}\` isn't a command id (\`owner.area.verb\`)`);
        }
        this.commands.set(str(params, "id"), {
          title: str(params, "title"),
          endpoint: context.endpoint,
        });
        return null;
      },
      "commands.setChecked": (context, params) => {
        const id = str(params, "id");
        if (typeof params.checked !== "boolean") throw invalid("`checked` must be a boolean");
        if (this.commands.get(id)?.endpoint !== context.endpoint) {
          throw new RpcError(
            ErrorCode.PermissionDenied,
            "A sprout checks only the commands it owns.",
            {
              code: "croft-fake-host-commands-setChecked-owner",
            },
          );
        }
        if (params.checked) this.checkedCommands.add(id);
        else this.checkedCommands.delete(id);
        return null;
      },
      "commands.execute": async (_context, params) => {
        const command = this.commands.get(str(params, "id"));
        if (!command) {
          throw new RpcError(ErrorCode.NotFound, `No command ${str(params, "id")}.`, {
            code: "croft-fake-host-commands-notFound",
          });
        }
        return await this.#endpoint(command.endpoint).request("commands.execute", params);
      },

      "projects.list": () => ({ projects: [{ ...this.project, kinds: [...this.#kinds] }] }),
      "projects.active": () => ({ project: { ...this.project, kinds: [...this.#kinds] } }),
      "projects.roots": (_context, params) => {
        if (str(params, "projectId") !== this.project.id) {
          throw new RpcError(ErrorCode.NotFound, "No such project.", {
            code: "croft-fake-host-projects-notFound",
          });
        }
        return { roots: [makeUri(this.project.id, "")] };
      },
      "projects.selection": () => ({
        selection: { projectId: this.project.id, uris: [...this.#selection] },
      }),
      "projects.setSelection": (_context, params) => {
        const selection = params.selection as { projectId?: string; uris: string[] };
        if (selection.projectId !== undefined && selection.projectId !== this.project.id) {
          throw new RpcError(ErrorCode.NotFound, "That project isn't open here.", {
            code: "croft-fake-host-projects-notFound",
          });
        }
        for (const uri of selection.uris) {
          let inside = false;
          try {
            const parsed = parseUri(uri);
            inside =
              parsed.device === "local" && parsed.project === this.project.id && !parsed.query;
          } catch {
            // Not an address at all.
          }
          if (!inside) throw invalid("A selected address must be in that project");
        }
        this.#selection = [...selection.uris];
        this.emit("selection.changed", { projectId: this.project.id, uris: this.#selection });
        return null;
      },
      // The fake host has one project and nobody to ask: its own folder is the only one it opens,
      // as the real host does for a project the window already has; any other folder is a "no".
      // In a general field a sprout's folders are hidden projects, and the fake host has one.
      "projects.close": () => {
        if (this.#options.fieldMode !== "general") throw unavailable("projects.close");
        return {};
      },
      "projects.open": (_context, params) => {
        if (this.#options.fieldMode === "general") {
          return { project: { ...this.project, kinds: [...this.#kinds] } };
        }
        const uri = str(params, "uri");
        const folder = fileUriPath(uri);
        if (folder === null) {
          throw new RpcError(
            ErrorCode.InvalidParams,
            "`uri` is a file:// address of a folder on this device.",
            { code: "croft-projects-open-invalid" },
          );
        }
        const root = (this.#options.localRoot ?? `/croft-fake/${this.project.id}`).replace(
          /\/+$/,
          "",
        );
        if (folder.replace(/\/+$/, "") !== root) {
          throw new RpcError(ErrorCode.PermissionDenied, "Permission denied", {
            code: "croft-broker-call-denied",
          });
        }
        return { project: { ...this.project, kinds: [...this.#kinds] } };
      },
      // The fake host's project is not a repository: it has no worktrees to list.
      "projects.worktrees": (_context, params) => {
        const id = params.projectId;
        if (id !== undefined && id !== this.project.id) {
          throw new RpcError(ErrorCode.NotFound, "That project isn't open here.", {
            code: "croft-fake-host-projects-notFound",
          });
        }
        return { worktrees: [] };
      },
      "projects.addKind": (_context, params) => {
        if (str(params, "projectId") !== this.project.id) {
          throw new RpcError(ErrorCode.NotFound, "That project isn't open here.", {
            code: "croft-fake-host-projects-notFound",
          });
        }
        this.#kinds.add(str(params, "kind"));
        return null;
      },

      "events.subscribe": (context, params) => {
        const topics = this.#subscriptions.get(context.endpoint) ?? new Set<string>();
        topics.add(topicOf(params));
        this.#subscriptions.set(context.endpoint, topics);
        return null;
      },
      "events.unsubscribe": (context, params) => {
        this.#subscriptions.get(context.endpoint)?.delete(topicOf(params));
        return null;
      },
      "events.publish": (_context, params) => {
        const topic = topicOf(params);
        // Topics are namespaced by sprout id, so a sprout can't speak for the host or another sprout.
        if (!topic.startsWith(`${this.manifest.id}.`)) {
          throw new RpcError(ErrorCode.PermissionDenied, "Permission denied", {
            code: "croft-fake-host-events-namespace",
            detail: `topics of ${this.manifest.id} start with "${this.manifest.id}."`,
          });
        }
        this.emit(topic, params.payload);
        return null;
      },

      "fs.read": (_context, params) => {
        const bytes = this.fs.read(this.#key(str(params, "uri")));
        const offset = typeof params.offset === "number" ? params.offset : 0;
        const length = typeof params.length === "number" ? params.length : bytes.length - offset;
        const slice = bytes.slice(offset, offset + length);
        const encoding = optStr(params, "encoding") === "base64" ? "base64" : "utf8";
        return {
          content: encoding === "base64" ? toBase64(slice) : textDecoder.decode(slice),
          encoding,
          size: bytes.length,
        };
      },
      "fs.write": (_context, params) => {
        const key = this.#key(str(params, "uri"));
        const content = typeof params.content === "string" ? params.content : "";
        const bytes =
          optStr(params, "encoding") === "base64"
            ? fromBase64(content)
            : textEncoder.encode(content);
        const existed = this.fs.exists(key);
        this.fs.write(key, bytes, params.createParents === true);
        this.#changed(existed ? "modified" : "created", key);
        return null;
      },
      "fs.list": (_context, params) => {
        const key = this.#key(str(params, "uri"));
        return {
          entries: this.fs
            .list(key)
            .map((entry) => ({ ...entry, uri: this.#uriOf(`${key}/${entry.name}`) })),
        };
      },
      "fs.stat": (_context, params) => {
        const stat = this.fs.stat(this.#key(str(params, "uri")));
        return { kind: stat.kind, size: stat.size, modifiedMs: stat.modifiedMs, readonly: false };
      },
      "fs.delete": (_context, params) => {
        const key = this.#key(str(params, "uri"));
        this.fs.delete(key);
        this.#changed("removed", key);
        return null;
      },
      // The fake host has one project: there is no other project to copy into.
      "fs.copyTo": (_context, params) => {
        str(params, "uri");
        str(params, "to");
        throw new RpcError(ErrorCode.PermissionDenied, "Permission denied", {
          code: "croft-fs-call-denied",
        });
      },
      "fs.rename": (_context, params) => {
        const from = this.#key(str(params, "from"));
        const to = this.#key(str(params, "to"));
        this.fs.rename(from, to, params.overwrite === true);
        this.#changed("renamed", to);
        return null;
      },
      "fs.watch": (context, params) => {
        const key = this.#key(str(params, "uri"));
        this.fs.stat(key);
        const watchId = `w${this.#nextId++}`;
        this.#watches.set(watchId, { endpoint: context.endpoint, key });
        return { watchId };
      },
      "fs.unwatch": (_context, params) => {
        this.#watches.delete(str(params, "watchId"));
        return null;
      },
      "fs.streamUrl": (_context, params) => {
        if (this.#options.streamUrls === false) throw unavailable("stream URLs (as on Linux)");
        const bytes = this.fs.read(this.#key(str(params, "uri")));
        return { url: URL.createObjectURL(new Blob([bytes.slice().buffer])) };
      },
      "fs.imageUrl": (_context, params) => {
        const size = str(params, "size");
        if (size !== "grid" && size !== "carousel") throw invalid("`size` is `grid` or `carousel`");
        // The fake host makes no versions: the file itself is the answer, ready at once (the
        // real host answers pending first and sends fs.imageReady).
        const bytes = this.fs.read(this.#key(str(params, "uri")));
        return { state: "ready", url: URL.createObjectURL(new Blob([bytes.slice().buffer])) };
      },

      "process.spawn": (_context, params) => {
        // A path is a program kept in the sprout's storage: only `process = ["storage"]` allows it.
        if (/[/\\]/.test(str(params, "command")) && !this.#permissions.has("process.storage")) {
          throw new RpcError(ErrorCode.PermissionDenied, "Permission denied", {
            code: "croft-fake-host-broker-denied",
            detail: `process.spawn of a path needs \`process.storage\`, which ${this.manifest.id} doesn't declare`,
          });
        }
        throw unavailable("process runner");
      },
      "process.write": () => {
        throw unavailable("process runner");
      },
      "process.closeStdin": () => {
        throw unavailable("process runner");
      },
      "process.kill": () => {
        throw unavailable("process runner");
      },
      "terminal.open": () => {
        throw unavailable("terminal");
      },
      "terminal.write": () => {
        throw unavailable("terminal");
      },
      "terminal.resize": () => {
        throw unavailable("terminal");
      },
      "terminal.close": () => {
        throw unavailable("terminal");
      },
      "http.request": () => {
        throw unavailable("network");
      },
      "http.cancel": () => {
        throw unavailable("network");
      },

      "secrets.get": (_context, params) => ({
        value: this.#secrets.get(str(params, "name")) ?? null,
      }),
      "secrets.set": (_context, params) => {
        this.#secrets.set(str(params, "name"), String(params.value ?? ""));
        return null;
      },
      "secrets.delete": (_context, params) => {
        this.#secrets.delete(str(params, "name"));
        return null;
      },

      "ui.notify": (_context, params) => {
        const level = str(params, "level");
        const entry: { level: string; title?: string; message: string } = {
          level,
          message: str(params, "message"),
        };
        const title = optStr(params, "title");
        if (title !== undefined) entry.title = title;
        this.notifications.push(entry);
        return null;
      },
      "ui.quickPick": (_context, params) => {
        const items = Array.isArray(params.items) ? (params.items as Array<{ id: string }>) : [];
        const answer =
          this.#answers.quickPick.length > 0 ? this.#answers.quickPick.shift() : undefined;
        if (answer !== undefined) return { ids: answer };
        const first = items[0];
        return { ids: first ? [first.id] : null };
      },
      "ui.input": (_context, params) => {
        const answer = this.#answers.input.length > 0 ? this.#answers.input.shift() : undefined;
        return { value: answer !== undefined ? answer : (optStr(params, "value") ?? "") };
      },
      "ui.confirm": () => ({
        confirmed: this.#answers.confirm.length > 0 ? this.#answers.confirm.shift() === true : true,
      }),
      "ui.progress": (_context, params) => {
        const id = str(params, "id");
        if (params.done === true) this.progress.delete(id);
        else this.progress.set(id, params);
        return null;
      },
      "ui.badge": (_context, params) => {
        this.badge = {
          ...(typeof params.count === "number" ? { count: params.count } : {}),
          ...(typeof params.dot === "boolean" ? { dot: params.dot } : {}),
        };
        return null;
      },
      "ui.statusItem": (_context, params) => {
        this.statusItems.set(str(params, "id"), params);
        return null;
      },
      "ui.openWindow": (_context, params) => {
        const id = str(params, "id");
        const given = params.params;
        if (
          given !== undefined &&
          (typeof given !== "object" || given === null || Array.isArray(given))
        ) {
          throw invalid("`params` must be an object");
        }
        if (!this.manifest.windows?.some((window) => window.id === id)) {
          throw invalid(`this sprout has no tool window \`${id}\` in contributes.windows`);
        }
        this.windows.set(id, (given as Record<string, unknown> | undefined) ?? {});
        return null;
      },
      "ui.setTabs": (_context, params) => {
        const tabs = params.tabs;
        if (!Array.isArray(tabs) || tabs.length > 32)
          throw invalid("`tabs` must be at most 32 tabs");
        const ids = new Set<string>();
        for (const tab of tabs as Record<string, unknown>[]) {
          const id = tab.id;
          if (typeof id !== "string" || id === "" || id.length > 128 || ids.has(id)) {
            throw invalid("each tab needs its own `id` of 1 to 128 characters");
          }
          if (typeof tab.title !== "string" || tab.title.length > 64) {
            throw invalid("each tab needs a `title` of at most 64 characters");
          }
          ids.add(id);
        }
        if (params.activeId !== undefined && !ids.has(String(params.activeId))) {
          throw invalid("`activeId` must be one of the tabs' ids");
        }
        this.tabs = {
          tabs: tabs as Record<string, unknown>[],
          ...(typeof params.activeId === "string" ? { activeId: params.activeId } : {}),
        };
        return null;
      },

      "settings.get": (_context, params) => {
        if (!/^[A-Za-z0-9_-]+(\.[A-Za-z0-9_-]+)*$/.test(str(params, "key"))) {
          throw invalid("That isn't a setting name");
        }
        return { value: this.#settings.get(str(params, "key")) ?? null };
      },

      // The path is the sidecar's; a view reads files by address (ADR-58).
      "storage.path": (context) => {
        sidecarOnly(context, "storage.path");
        return { path: this.#options.storagePath ?? `/fake-host/storage/${this.manifest.id}` };
      },
      "storage.cachePath": (context) => {
        sidecarOnly(context, "storage.cachePath");
        return { path: this.#options.cachePath ?? `/fake-host/cache/${this.manifest.id}` };
      },
      "storage.usage": () => ({ dataBytes: 0, cacheBytes: 0 }),

      "fields.current": () => ({
        id: "fake-field",
        name: "Fake field",
        mode: this.#options.fieldMode ?? "project",
      }),

      // The fake sprout has one required part, always on.
      "parts.list": () => ({ parts: [{ id: "main", required: true, on: true }] }),

      "tools.ensure": () => {
        throw unavailable("tool cache");
      },

      "jobs.start": (_context, params) => {
        const token = `j${this.#nextId++}`;
        this.jobs.set(token, { title: str(params, "title"), done: false });
        return { token };
      },
      "jobs.update": (_context, params) => {
        const job = this.#job(params);
        if (typeof params.fraction === "number") {
          if (params.fraction < 0 || params.fraction > 1)
            throw invalid("`fraction` is between 0 and 1");
          job.fraction = params.fraction;
        }
        const message = optStr(params, "message");
        if (message !== undefined) job.message = message;
        return null;
      },
      "jobs.finish": (_context, params) => {
        const job = this.#job(params);
        job.done = true;
        const error = optStr(params, "error");
        if (error !== undefined) job.error = error;
        return null;
      },

      // The schema defines how a sidecar fills a stream, not how a view reads it, so the fake
      // host only keeps the bytes; tests read them through `streams` and `streamBytes`.
      "streams.open": (_context, params) => {
        const streamId = `st${this.#nextId++}`;
        const uri = optStr(params, "uri");
        if (uri === undefined) {
          this.streams.set(streamId, {
            kind: str(params, "kind"),
            chunks: [],
            closed: false,
            read: 0,
          });
          return { streamId };
        }
        // A stream on a file is filled at once, from the offset, and is closed with its bytes.
        const offset = typeof params.offset === "number" ? params.offset : 0;
        const bytes = this.fs.read(this.#key(uri)).slice(offset);
        this.streams.set(streamId, {
          kind: str(params, "kind"),
          chunks: [bytes],
          closed: true,
          read: 0,
          file: true,
        });
        return { streamId };
      },
      "streams.write": (_context, params) => {
        const stream = this.#openStream(params);
        let chunk: Uint8Array;
        try {
          chunk = fromBase64(str(params, "data"));
        } catch {
          throw invalid("`data` must be base64");
        }
        stream.chunks.push(chunk);
        return null;
      },
      "streams.close": (_context, params) => {
        const stream = this.streams.get(str(params, "streamId"));
        if (stream?.file) {
          this.streams.delete(str(params, "streamId"));
          return null;
        }
        this.#openStream(params).closed = true;
        return null;
      },

      "openers.open": (_context, params) => {
        const target = optStr(params, "target") ?? "sprout";
        const uri = str(params, "uri");
        if (target === "system") {
          if (!this.#permissions.has("system.open")) {
            throw new RpcError(ErrorCode.PermissionDenied, "Permission denied", {
              code: "croft-fake-host-broker-denied",
              detail: `openers.open with target "system" needs \`system.open\`, which ${this.manifest.id} doesn't declare`,
            });
          }
          this.#key(uri);
          this.openedBySystem.push(uri);
          return { opened: true };
        }
        return { opened: false };
      },

      // The fake host never waits: it returns what is there, empty while the sidecar is slow.
      "streams.read": (_context, params) => {
        const id = str(params, "streamId");
        const stream = this.streams.get(id);
        if (!stream) throw invalid("`streamId` is not a stream");
        const max =
          typeof params.maxBytes === "number" ? Math.min(params.maxBytes, 1 << 20) : 65536;
        const all = this.streamBytes(id) ?? new Uint8Array();
        const next = all.slice(stream.read, stream.read + max);
        stream.read += next.length;
        return { data: toBase64(next), done: stream.closed && stream.read >= all.length };
      },

      "sidecar.call": async (context, params) => {
        if (context.endpoint !== "view") {
          throw new RpcError(ErrorCode.PermissionDenied, "Permission denied", {
            code: "croft-fake-host-sidecar-viewOnly",
            detail: "sidecar.call goes from a view to its own sidecar",
          });
        }
        if (!this.manifest.sidecar || !this.#endpoints.has("sidecar")) {
          throw unavailable("sidecar for this sprout");
        }
        return await this.#endpoint("sidecar").request(str(params, "method"), params.params);
      },

      "fs.localPath": (context, params) => {
        if (context.endpoint !== "sidecar") {
          throw new RpcError(ErrorCode.PermissionDenied, "Permission denied", {
            code: "croft-fake-host-broker-sidecarOnly",
            detail: "fs.localPath is for sidecars; a view uses fs and streams",
          });
        }
        const uri = str(params, "uri");
        if (parseUri(uri).device !== "local") throw unavailable("device that holds that file");
        const key = this.#key(uri);
        const root = (this.#options.localRoot ?? `/croft-fake/${this.project.id}`).replace(
          /\/+$/,
          "",
        );
        return { path: `${root}${key.slice(this.project.id.length)}` };
      },
      "fs.reveal": (_context, params) => {
        const uri = str(params, "uri");
        this.#key(uri);
        this.revealed.push(uri);
        return null;
      },

      "ui.setFullScreen": (context, params) => {
        if (context.endpoint !== "view") {
          throw new RpcError(ErrorCode.PermissionDenied, "Permission denied", {
            code: "croft-fake-host-ui-viewOnly",
            detail: "only the focused view may ask for full screen",
          });
        }
        if (typeof params.on !== "boolean") throw invalid("`on` must be a boolean");
        if (this.fullScreen !== params.on) {
          this.fullScreen = params.on;
          this.#endpoints.get(context.endpoint)?.notify("ui.fullScreenChanged", { on: params.on });
        }
        return null;
      },
      "ui.resourceMenu": (_context, params) => {
        if (!Array.isArray(params.uris) || params.uris.length === 0)
          throw invalid("`uris` must be a non-empty array");
        this.menus.push(params);
        const chosen = this.#answers.resourceMenu.shift();
        return chosen ? { chosen } : {};
      },

      "clipboard.write": (_context, params) => {
        const items = Array.isArray(params.items)
          ? (params.items as Array<Record<string, unknown>>)
          : [];
        if (items.length === 0) throw invalid("`items` must be a non-empty array");
        for (const item of items) {
          if (item.type !== "text/plain") throw unavailable(`clipboard type ${String(item.type)}`);
          if (typeof item.data !== "string") throw invalid("`data` must be a string");
        }
        this.clipboardText = items.map((item) => item.data as string).join("\n");
        return null;
      },
      "clipboard.read": (_context, params) => {
        const types = Array.isArray(params.types) ? params.types : [];
        if (types.length === 0) throw invalid("`types` must be a non-empty array");
        const unsupported = types.find((type) => type !== "text/plain");
        if (unsupported !== undefined && !types.includes("text/plain"))
          throw unavailable(`clipboard type ${String(unsupported)}`);
        return {
          items:
            this.clipboardText === undefined || !types.includes("text/plain")
              ? []
              : [{ type: "text/plain", data: this.clipboardText }],
        };
      },

      "workbench.setLayout": (_context, params) => {
        const layoutId = str(params, "layoutId");
        if (!this.manifest.layouts?.some((layout) => layout.id === layoutId)) {
          throw invalid(`${this.manifest.id} declares no layout \`${layoutId}\``);
        }
        this.#layout = layoutId;
        this.layoutChanges.push({ layoutId, params: params.params });
        for (const endpoint of this.#endpoints.values()) {
          endpoint.notify("workbench.layoutChanged", {
            layoutId,
            ...(params.params === undefined ? {} : { params: params.params }),
          });
        }
        return null;
      },
      "workbench.setSide": (_context, params) => {
        if (typeof params.open !== "boolean") throw invalid("`open` must be a boolean");
        this.#requireSideView();
        this.sideChanges.push(params.open);
        this.#sideOpen = params.open;
        this.#tellSide();
        return { open: params.open };
      },
      "workbench.side": () => {
        this.#requireSideView();
        return { open: this.#sideOpen, width: this.#sideWidth };
      },
      "workbench.current": () => {
        if (!this.#layout) throw unavailable("layout (the manifest declares none)");
        return { layoutId: this.#layout };
      },
      "providers.call": () => {
        throw new RpcError(
          ErrorCode.NotAvailable,
          "No sprout provides that interface in the fake host.",
          {
            code: "croft-fake-host-providers-notAvailable",
          },
        );
      },
      "providers.available": () => ({ available: false }),
      // The fake host has no sprouts that provide an interface, so none may ask for extensions.
      "providers.extensions": () => {
        throw new RpcError(ErrorCode.PermissionDenied, "Permission denied", {
          code: "croft-providers-extensions-notProvider",
        });
      },

      "switchers.setItems": (_context, params) => {
        const id = str(params, "switcherId");
        const entry = this.switchers.get(id) ?? { items: [] };
        entry.items = Array.isArray(params.items) ? params.items : [];
        this.switchers.set(id, entry);
        return null;
      },
      "switchers.setCurrent": (_context, params) => {
        const id = str(params, "switcherId");
        const entry = this.switchers.get(id) ?? { items: [] };
        entry.current = str(params, "itemId");
        this.switchers.set(id, entry);
        return null;
      },

      // As the real host: only a companion the sprout declared, kept with the open project.
      "companions.show": (_context, params) => {
        this.companions.add(this.#declaredCompanion(params));
        return null;
      },
      "companions.hide": (_context, params) => {
        this.companions.delete(this.#declaredCompanion(params));
        return null;
      },

      "companions.dock": (_context, params) => {
        this.companions.add(this.#declaredCompanion(params));
        return null;
      },
      "companions.openWorkbench": (_context, params) => {
        this.companions.delete(this.#declaredCompanion(params));
        return null;
      },

      "integrations.available": () => ({ available: false }),
    };

    // Every method a sprout may call has a handler; the schema registry is the source.
    for (const [name, info] of Object.entries(METHODS)) {
      const callable = info.direction === "sproutToHost" || info.direction === "both";
      if (callable && !(name in handlers) && !name.startsWith("$/") && info.kind === "request") {
        handlers[name] = () => {
          throw unavailable(name);
        };
      }
    }
    return handlers;
  }
}
