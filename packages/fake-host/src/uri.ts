// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { ErrorCode, RpcError } from "@srctool/sprout";

/** A parsed resource address: `croft://<device>/<project>/<path>` (ADR-58). */
export interface ParsedUri {
  device: string;
  project: string;
  /** Path inside the project, without a leading or trailing slash; "" for the root. */
  path: string;
  /** What follows a `?`, kept as written: data for an opener, never part of the path. */
  query?: string;
}

export function parseUri(uri: string): ParsedUri {
  // The query comes off first, so a `/` or `..` inside it is data, not a path to check.
  const at = uri.indexOf("?");
  const query = at < 0 ? "" : uri.slice(at + 1);
  const withoutQuery = at < 0 ? uri : uri.slice(0, at);
  const match = /^croft:\/\/([^/]+)\/([^/]+)(?:\/(.*))?$/.exec(withoutQuery);
  if (!match) {
    throw new RpcError(ErrorCode.InvalidParams, `Not a croft:// address: ${uri}`, {
      code: "croft-fake-host-uri-invalid",
    });
  }
  const [, device, project, rest = ""] = match;
  // The real host's rule (`croft-core` address.rs): a backslash is a separator on Windows and a
  // NUL ends a path, so either could climb there.
  const climbs = (text: string) => /[\\\0]/.test(text) || text.split("/").includes("..");
  // An address that leaves its project is one outside it, so it is denied like any other
  // (-32000), the same as the real host answers (contract suite, FR-80).
  if (project === ".." || climbs(rest)) {
    throw new RpcError(ErrorCode.PermissionDenied, "Permission denied", {
      code: "croft-fake-host-broker-scope",
      detail: "An address can't climb out of its project.",
    });
  }
  const parts: string[] = [];
  for (const part of rest.split("/")) {
    if (part === "" || part === ".") continue;
    parts.push(part);
  }
  const parsed: ParsedUri = {
    device: device ?? "local",
    project: project ?? "",
    path: parts.join("/"),
  };
  if (query && !query.includes("\0")) parsed.query = query;
  return parsed;
}

export function makeUri(project: string, path: string, device = "local"): string {
  return `croft://${device}/${project}/${path}`;
}
