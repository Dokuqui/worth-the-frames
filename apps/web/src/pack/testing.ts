// Helpers for tests that need a pack folder on disk. Not used by the app.

import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import type { FolderEntry, PackFile } from "./files";

/** A file backed by bytes in memory. */
export function memoryFile(bytes: Uint8Array): PackFile {
  const copy = new Uint8Array(bytes);
  return {
    size: copy.byteLength,
    arrayBuffer: async () => copy.buffer.slice(0) as ArrayBuffer,
    text: async () => new TextDecoder().decode(copy),
  };
}

/** A file that reports a size but cannot be read. */
export function unreadableFile(size: number): PackFile {
  return {
    size,
    arrayBuffer: async () => {
      throw new Error("read failed");
    },
    text: async () => {
      throw new Error("read failed");
    },
  };
}

/** Reads every file under a folder, with paths relative to it and using `/`. */
export function readFolder(dir: string): FolderEntry[] {
  const entries: FolderEntry[] = [];
  const visit = (current: string) => {
    for (const name of readdirSync(current)) {
      const full = join(current, name);
      if (statSync(full).isDirectory()) {
        visit(full);
      } else {
        entries.push({
          path: relative(dir, full).split("\\").join("/"),
          file: memoryFile(readFileSync(full)),
        });
      }
    }
  };
  visit(dir);
  return entries;
}

/** Returns a copy of the entries with one file replaced, removed or added. */
export function withEntry(
  entries: readonly FolderEntry[],
  path: string,
  file: PackFile | null,
): FolderEntry[] {
  const rest = entries.filter((entry) => entry.path !== path);
  return file ? [...rest, { path, file }] : rest;
}
