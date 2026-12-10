// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

// Shared helpers of the budget measurements (NFR-1 to NFR-4): statistics and the private
// memory of a process tree on each OS.

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { platform } from "node:os";

export const MB = 1024 * 1024;

export function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.floor(sorted.length / 2)];
}

export const round = (value, digits = 1) => {
  const factor = 10 ** digits;
  return Math.round(value * factor) / factor;
};

export const osName = () =>
  ({ darwin: "macOS", win32: "Windows", linux: "Linux" })[platform()] ?? platform();

function run(command, args) {
  return execFileSync(command, args, { encoding: "utf8", maxBuffer: 64 * MB });
}

/** `[pid, ppid, command]` for every process, on macOS and Linux. */
function unixProcesses() {
  return run("ps", ["-axo", "pid=,ppid=,command="])
    .split("\n")
    .map((line) => /^\s*(\d+)\s+(\d+)\s+(.*)$/.exec(line))
    .filter(Boolean)
    .map((m) => [Number(m[1]), Number(m[2]), m[3]]);
}

function descendants(rows, root) {
  const out = new Set([root]);
  let grew = true;
  while (grew) {
    grew = false;
    for (const [pid, ppid] of rows) {
      if (out.has(ppid) && !out.has(pid)) {
        out.add(pid);
        grew = true;
      }
    }
  }
  return out;
}

/** macOS: `footprint` reports phys_footprint, the memory Activity Monitor calls "Memory". */
function macFootprint(pid) {
  try {
    const text = run("footprint", ["-p", String(pid)]);
    const total = /Footprint:\s*([\d.]+)\s*(KB|MB|GB)/i.exec(text);
    if (!total) return 0;
    const unit = { KB: 1 / 1024, MB: 1, GB: 1024 }[total[2].toUpperCase()];
    return Number(total[1]) * unit;
  } catch {
    return 0;
  }
}

/**
 * Linux: proportional set size (PSS) from smaps_rollup, as ruled for #107: a page shared by two
 * processes counts half in each, so the app plus its WebKitGTK children sum to what they
 * really use between them. The private part (`privateMb`, Private_Clean + Private_Dirty) is
 * logged beside it, because macOS and Windows report private memory only.
 */
function linuxMemory(pid) {
  try {
    const text = readFileSync(`/proc/${pid}/smaps_rollup`, "utf8");
    const kb = (key) => Number(new RegExp(`^${key}:\\s+(\\d+) kB`, "m").exec(text)?.[1] ?? 0);
    return { mb: kb("Pss") / 1024, privateMb: (kb("Private_Clean") + kb("Private_Dirty")) / 1024 };
  } catch {
    return { mb: 0, privateMb: 0 };
  }
}

const WEBKIT_SERVICE = /com\.apple\.WebKit\.(WebContent|Networking|GPU)/;

/** macOS: the WebKit service processes running now, so a later run can tell which are its own. */
export function webkitPids() {
  if (platform() !== "darwin") return new Set();
  return new Set(
    unixProcesses()
      .filter(([, , command]) => WEBKIT_SERVICE.test(command))
      .map(([pid]) => pid),
  );
}

/**
 * The private memory, in MB, of the app and everything it runs: its child processes on every OS,
 * and on macOS also the WebKit services (XPC, so not children) that started after `before` was
 * taken with `webkitPids()`, so other apps' web views aren't counted. Returns the total and the
 * per-process list.
 */
export function privateMemory(appPid, before = new Set()) {
  const os = platform();
  if (os === "win32") {
    const script = `
      $all = Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId, Name
      $ids = New-Object System.Collections.Generic.HashSet[int]
      [void]$ids.Add(${appPid})
      do { $n = $ids.Count
        foreach ($p in $all) { if ($ids.Contains([int]$p.ParentProcessId)) { [void]$ids.Add([int]$p.ProcessId) } }
      } while ($ids.Count -gt $n)
      $ids | ForEach-Object { $q = Get-Process -Id $_ -ErrorAction SilentlyContinue; if ($q) { [pscustomobject]@{ pid = $q.Id; name = $q.ProcessName; mb = [math]::Round($q.PrivateMemorySize64 / 1MB, 1) } } } | ConvertTo-Json -Compress`;
    const parsed = JSON.parse(run("powershell", ["-NoProfile", "-Command", script]) || "[]");
    const processes = Array.isArray(parsed) ? parsed : [parsed];
    return { totalMb: processes.reduce((sum, p) => sum + p.mb, 0), processes };
  }
  const rows = unixProcesses();
  const tree = descendants(rows, appPid);
  if (os === "darwin") {
    for (const [pid, , command] of rows) {
      if (WEBKIT_SERVICE.test(command) && !before.has(pid)) tree.add(pid);
    }
  }
  const processes = [...tree].map((pid) => {
    const linux = os === "darwin" ? undefined : linuxMemory(pid);
    return {
      pid,
      name: (rows.find(([p]) => p === pid)?.[2] ?? "").split(/\s/)[0].split("/").pop(),
      mb: round(linux ? linux.mb : macFootprint(pid)),
      ...(linux ? { privateMb: round(linux.privateMb) } : {}),
    };
  });
  return { totalMb: round(processes.reduce((sum, p) => sum + p.mb, 0)), processes };
}
