export const MAX_MANIFEST_BYTES = 1024 * 1024;
export const MAX_MEDIA_BYTES = 200 * 1024 * 1024;
export const MAX_FILES = 2000;

export interface PackFile {
  readonly size: number;
  arrayBuffer(): Promise<ArrayBuffer>;
  text(): Promise<string>;
}

export interface FolderEntry {
  readonly path: string;
  readonly file: PackFile;
}

export function entriesFromFileList(files: Iterable<File>): FolderEntry[] {
  const entries: FolderEntry[] = [];
  for (const file of files) {
    const full = file.webkitRelativePath || file.name;
    const segments = full.split("/");
    const path = segments.length > 1 ? segments.slice(1).join("/") : full;
    entries.push({ path, file });
  }
  return entries;
}

export function indexEntries(entries: readonly FolderEntry[]): Map<string, PackFile> {
  const index = new Map<string, PackFile>();
  for (const entry of entries) {
    if (!index.has(entry.path)) {
      index.set(entry.path, entry.file);
    }
  }
  return index;
}
