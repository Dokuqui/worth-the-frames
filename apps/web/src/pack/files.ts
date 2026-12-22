// Turns the files from a folder picker into a map of relative paths.

/** The largest manifest we will read, in bytes. */
export const MAX_MANIFEST_BYTES = 1024 * 1024;
/** The largest single media file we will read, in bytes. */
export const MAX_MEDIA_BYTES = 200 * 1024 * 1024;
/** The most files we will look at in one folder. */
export const MAX_FILES = 2000;

/** The part of `File` that the loader uses. A browser `File` fits, and so does a test double. */
export interface PackFile {
  readonly size: number;
  arrayBuffer(): Promise<ArrayBuffer>;
  text(): Promise<string>;
}

/** A file together with its path relative to the picked folder. */
export interface FolderEntry {
  readonly path: string;
  readonly file: PackFile;
}

/**
 * Converts the files of a `webkitdirectory` input into entries with paths relative to the
 * folder. The browser reports paths such as `my-pack/media/a.png`, so the first segment, which
 * is the folder itself, is removed.
 */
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

/** Looks up entries by relative path. A path that appears twice keeps the first file. */
export function indexEntries(entries: readonly FolderEntry[]): Map<string, PackFile> {
  const index = new Map<string, PackFile>();
  for (const entry of entries) {
    if (!index.has(entry.path)) {
      index.set(entry.path, entry.file);
    }
  }
  return index;
}
