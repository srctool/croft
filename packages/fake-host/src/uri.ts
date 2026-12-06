// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { ErrorCode, RpcError } from "@srctool/sprout";

/** A parsed resource address: `croft://<device>/<project>/<path>` (ADR-58). */
export interface ParsedUri {
  device: string;
  project: string;
  /** Path inside the project, without a leading or trailing slash; "" for the root. */
  path: string;
}

export function parseUri(uri: string): ParsedUri {
  const match = /^croft:\/\/([^/]+)\/([^/]+)(?:\/(.*))?$/.exec(uri);
  if (!match) {
    throw new RpcError(ErrorCode.InvalidParams, `Not a croft:// address: ${uri}`, {
      code: "croft-fake-host-uri-invalid",
    });
  }
  const [, device, project, rest = ""] = match;
  const parts: string[] = [];
  for (const part of rest.split("/")) {
    if (part === "" || part === ".") continue;
    if (part === "..") {
      throw new RpcError(ErrorCode.InvalidParams, "An address can't climb out of its project.", {
        code: "croft-fake-host-uri-traversal",
      });
    }
    parts.push(part);
  }
  return { device: device ?? "local", project: project ?? "", path: parts.join("/") };
}

export function makeUri(project: string, path: string, device = "local"): string {
  return `croft://${device}/${project}/${path}`;
}
