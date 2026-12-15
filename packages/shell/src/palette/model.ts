// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The palette's decisions as plain functions: what a query asks for, and how matches rank. */

export type PaletteKind = "files" | "commands" | "projects" | "fields";

const PREFIXES: Record<string, PaletteKind> = { ">": "commands", "@": "projects", "#": "fields" };

export function parseQuery(query: string): { kind: PaletteKind; term: string } {
  const kind = PREFIXES[query.charAt(0)];
  return kind ? { kind, term: query.slice(1).trim() } : { kind: "files", term: query.trim() };
}

/**
 * How well `term`'s letters appear in order in `text`: `null` if they don't. Higher is better:
 * runs of letters and word starts count most, and shorter texts win ties.
 */
export function score(text: string, term: string): number | null {
  const haystack = text.toLowerCase();
  let total = 0;
  let previous = -2;
  const letters = term.toLowerCase().replaceAll(" ", "");
  for (const letter of letters) {
    let at = haystack.indexOf(letter, Math.max(previous + 1, 0));
    if (at < 0) return null;
    // A later word start is a better home for this letter than a letter inside a word.
    if (at !== previous + 1) {
      for (let i = at; i >= 0; i = haystack.indexOf(letter, i + 1)) {
        if (startsWord(text, i)) {
          at = i;
          break;
        }
      }
    }
    total += at === previous + 1 ? 5 : startsWord(text, at) ? 4 : 1;
    previous = at;
  }
  // A text that begins with what was typed is what was meant.
  const prefix = letters && haystack.replaceAll(" ", "").startsWith(letters) ? 1000 : 0;
  return total * 100 + prefix - haystack.length;
}

function startsWord(text: string, at: number): boolean {
  if (at === 0) return true;
  const before = text.charAt(at - 1);
  const here = text.charAt(at);
  return (
    "/\\ ._-".includes(before) || (here !== here.toLowerCase() && before === before.toLowerCase())
  );
}

/** Items matching `term`, best first; with no term, the given order. */
export function rank<T>(items: readonly T[], term: string, text: (item: T) => string): T[] {
  if (!term) return [...items];
  return items
    .flatMap((item, order) => {
      const s = score(text(item), term);
      return s === null ? [] : [{ item, s, order }];
    })
    .sort((a, b) => b.s - a.s || a.order - b.order)
    .map((x) => x.item);
}

/** Files rank by their name first, then by the whole path. */
export function rankFiles(paths: readonly string[], term: string): string[] {
  if (!term) return [...paths];
  return paths
    .flatMap((path) => {
      const name = path.slice(path.lastIndexOf("/") + 1);
      const inName = score(name, term);
      const s = inName === null ? score(path, term) : inName + 1_000_000;
      return s === null ? [] : [{ path, s }];
    })
    .sort((a, b) => b.s - a.s || a.path.localeCompare(b.path))
    .map((x) => x.path);
}
