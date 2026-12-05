// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { ErrorCode, RpcError } from "@srctool/sprout";

export type EntryKind = "file" | "dir";

export interface Stat {
  kind: EntryKind;
  size: number;
  modifiedMs: number;
}

const notFound = (path: string) =>
  new RpcError(ErrorCode.NotFound, `Not found: ${path}`, { code: "croft-fake-host-fs-notFound" });

/** A small in-memory file tree keyed by `<project>/<path>`. */
export class MemoryFs {
  readonly #files = new Map<string, { bytes: Uint8Array; modifiedMs: number }>();
  readonly #dirs = new Set<string>();
  readonly #now: () => number;

  constructor(now: () => number = Date.now) {
    this.#now = now;
  }

  /** Creates a project root and every parent folder of `key`. */
  mkdirs(key: string): void {
    const parts = key.split("/").filter(Boolean);
    for (let i = 1; i <= parts.length; i++) this.#dirs.add(parts.slice(0, i).join("/"));
  }

  exists(key: string): boolean {
    return this.#files.has(key) || this.#dirs.has(key);
  }

  stat(key: string): Stat {
    const file = this.#files.get(key);
    if (file) return { kind: "file", size: file.bytes.length, modifiedMs: file.modifiedMs };
    if (this.#dirs.has(key)) return { kind: "dir", size: 0, modifiedMs: 0 };
    throw notFound(key);
  }

  read(key: string): Uint8Array {
    const file = this.#files.get(key);
    if (!file) throw notFound(key);
    return file.bytes;
  }

  write(key: string, bytes: Uint8Array, createParents: boolean): void {
    const parent = key.includes("/") ? key.slice(0, key.lastIndexOf("/")) : "";
    if (parent && !this.#dirs.has(parent)) {
      if (!createParents) throw notFound(parent);
      this.mkdirs(parent);
    }
    if (this.#dirs.has(key)) {
      throw new RpcError(ErrorCode.Conflict, `${key} is a folder`, {
        code: "croft-fake-host-fs-isDirectory",
      });
    }
    this.#files.set(key, { bytes, modifiedMs: this.#now() });
  }

  list(key: string): Array<{ name: string; kind: EntryKind; size: number }> {
    if (!this.#dirs.has(key)) throw notFound(key);
    const prefix = `${key}/`;
    const out = new Map<string, { name: string; kind: EntryKind; size: number }>();
    for (const [path, file] of this.#files) {
      if (!path.startsWith(prefix)) continue;
      const rest = path.slice(prefix.length);
      const name = rest.split("/")[0] ?? rest;
      if (rest.includes("/")) out.set(name, { name, kind: "dir", size: 0 });
      else out.set(name, { name, kind: "file", size: file.bytes.length });
    }
    for (const dir of this.#dirs) {
      if (!dir.startsWith(prefix)) continue;
      const name = dir.slice(prefix.length).split("/")[0] ?? "";
      if (name) out.set(name, { name, kind: "dir", size: 0 });
    }
    return [...out.values()].sort((a, b) => a.name.localeCompare(b.name));
  }

  /** Removes a file or a folder with everything in it (the real host moves it to the trash). */
  delete(key: string): void {
    if (this.#files.delete(key)) return;
    if (!this.#dirs.has(key)) throw notFound(key);
    const prefix = `${key}/`;
    for (const path of [...this.#files.keys()])
      if (path.startsWith(prefix)) this.#files.delete(path);
    for (const dir of [...this.#dirs])
      if (dir === key || dir.startsWith(prefix)) this.#dirs.delete(dir);
  }

  rename(from: string, to: string, overwrite: boolean): void {
    if (!this.exists(from)) throw notFound(from);
    if (this.exists(to) && !overwrite) {
      throw new RpcError(ErrorCode.Conflict, `${to} already exists`, {
        code: "croft-fake-host-fs-exists",
      });
    }
    const file = this.#files.get(from);
    if (file) {
      this.mkdirs(to.includes("/") ? to.slice(0, to.lastIndexOf("/")) : "");
      this.#files.delete(from);
      this.#files.set(to, file);
      return;
    }
    const prefix = `${from}/`;
    for (const [path, value] of [...this.#files]) {
      if (path.startsWith(prefix)) {
        this.#files.delete(path);
        this.#files.set(`${to}/${path.slice(prefix.length)}`, value);
      }
    }
    for (const dir of [...this.#dirs]) {
      if (dir === from || dir.startsWith(prefix)) {
        this.#dirs.delete(dir);
        this.#dirs.add(dir === from ? to : `${to}/${dir.slice(prefix.length)}`);
      }
    }
    this.mkdirs(to);
  }
}
