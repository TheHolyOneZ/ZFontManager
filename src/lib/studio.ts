import type { FontFace } from "./ipc.ts";

export const STUDIO_URL = "https://zsync.eu/zfontstudio/";

export function studioPaths(faces: readonly FontFace[]): string[] {
  const best = [...faces].sort((a, b) => Number(a.italic) - Number(b.italic) || Math.abs(a.weight - 400) - Math.abs(b.weight - 400) || a.weight - b.weight || Number(Boolean(b.preferred)) - Number(Boolean(a.preferred)))[0];
  return best ? [best.path] : [];
}

export function editorPath(faces: readonly FontFace[]): string | null {
  return studioPaths(faces)[0] ?? null;
}
