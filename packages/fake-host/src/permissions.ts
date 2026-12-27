// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The permissions of Security and Permissions, and which API methods need which. The real
 * broker (L2-3) is the reference; the fake host checks that a permission was declared, so
 * a sprout author sees a denial in `sprout dev --browser` before the real host shows one.
 */

export type Permission =
  | "fs.read"
  | "fs.write"
  | "fs.direct"
  | "system.open"
  | "ui.pictureInPicture"
  | "process"
  | "process.storage"
  | "network"
  | "secrets"
  | "clipboard.read"
  | "clipboard.write"
  | "terminal";

const METHOD_PERMISSION: Record<string, Permission> = {
  "fs.read": "fs.read",
  "fs.list": "fs.read",
  "fs.stat": "fs.read",
  "fs.watch": "fs.read",
  "fs.unwatch": "fs.read",
  "fs.streamUrl": "fs.read",
  "fs.imageUrl": "fs.read",
  "projects.worktrees": "fs.read",
  "fs.reveal": "fs.read",
  "fs.localPath": "fs.direct",
  "clipboard.write": "clipboard.write",
  "clipboard.read": "clipboard.read",
  "fs.write": "fs.write",
  "fs.delete": "fs.write",
  "fs.rename": "fs.write",
  "process.spawn": "process",
  "process.write": "process",
  "process.kill": "process",
  "process.closeStdin": "process",
  "terminal.open": "terminal",
  "terminal.write": "terminal",
  "terminal.resize": "terminal",
  "terminal.close": "terminal",
  "http.request": "network",
  "http.cancel": "network",
  "secrets.get": "secrets",
  "secrets.set": "secrets",
  "secrets.delete": "secrets",
};

/** The permission a method needs, or `undefined` when any sprout may call it. */
export function permissionFor(method: string): Permission | undefined {
  return METHOD_PERMISSION[method];
}
