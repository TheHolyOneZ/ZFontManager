import type { FileCheck, FontFace } from "./ipc";
import { isWebFormat } from "./familyState.ts";

export interface FontConflict {
  key: string;
  paths: string[];
}

export interface SameNames {
  conflicts: Map<string, FontConflict[]>;
  aliases: Map<string, FontConflict[]>;
}

export function sameNames(fonts: FontFace[]): SameNames {
  const byKey = new Map<string, { paths: Set<string>; files: Set<string>; families: Set<string> }>();
  for (const f of fonts) {
    if (isWebFormat(f.format)) continue;
    const key = f.postscriptName ?? `${f.family} ${f.style}`;
    let entry = byKey.get(key);
    if (!entry) {
      entry = { paths: new Set(), files: new Set(), families: new Set() };
      byKey.set(key, entry);
    }
    entry.paths.add(f.path);
    entry.files.add(f.fileKey ?? f.path);
    entry.families.add(f.family);
  }
  const out: SameNames = { conflicts: new Map(), aliases: new Map() };
  for (const [key, { paths, files, families }] of byKey) {
    if (paths.size < 2) continue;
    const target = files.size > 1 ? out.conflicts : out.aliases;
    for (const family of families) {
      const list = target.get(family) ?? [];
      list.push({ key, paths: [...paths] });
      target.set(family, list);
    }
  }
  return out;
}

export type CopyState = "checking" | "failed" | "alias" | "duplicate" | "different";

export interface FontCopy {
  path: string;
  aliases: string[];
  twins: string[];
  size: number | null;
  sha256: string | null;
  isLink: boolean;
  inPlace: boolean;
  state: CopyState;
}

const pending = (path: string, state: CopyState): FontCopy => ({
  path,
  aliases: [],
  twins: [],
  size: null,
  sha256: null,
  isLink: false,
  inPlace: false,
  state,
});

export function fontCopies(paths: string[], checks: Map<string, FileCheck> | null | "failed"): FontCopy[] {
  if (checks === "failed") return paths.map((path) => pending(path, "failed"));
  if (!checks || paths.some((path) => !checks.has(path))) return paths.map((path) => pending(path, "checking"));

  const files = new Map<string, FileCheck[]>();
  for (const path of paths) {
    const check = checks.get(path)!;
    const key = check.fileKey ?? `unknown:${path}`;
    files.set(key, [...(files.get(key) ?? []), check]);
  }
  const groups = [...files.values()].map((names) => [...names].sort((a, b) => Number(a.isLink) - Number(b.isLink)));
  const leads = groups.map((names) => names[0]);
  const unread = (c: FileCheck) =>
    c.fileKey === null || c.size === null || (c.sha256 === null && leads.some((o) => o !== c && o.size === c.size));
  const anyUnread = leads.some(unread);

  return groups.map(([lead, ...rest]) => {
    const twins = leads.filter((o) => o !== lead && lead.sha256 !== null && o.sha256 === lead.sha256);
    const state: CopyState =
      twins.length > 0 ? "duplicate" : anyUnread ? "failed" : leads.length === 1 ? "alias" : "different";
    return {
      path: lead.path,
      aliases: rest.map((c) => c.path),
      twins: twins.map((c) => c.path),
      size: lead.size,
      sha256: lead.sha256,
      isLink: lead.isLink,
      inPlace: lead.inPlace,
      state,
    };
  });
}

export function removal(copy: FontCopy, protectedFile: boolean): "duplicate" | "file" | null {
  if (protectedFile || copy.isLink || copy.aliases.length > 0) return null;
  if (copy.state === "duplicate") return "duplicate";
  return copy.state === "different" ? "file" : null;
}
