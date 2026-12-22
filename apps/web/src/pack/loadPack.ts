// Loads a pack from a picked folder: reads the manifest, asks the Rust core to validate it, and
// checks every media file against the SHA-256 in the manifest.
//
// The rules about packs live in Rust. This file only reads files and compares hashes, because
// the core does no file access.

import { type ErrorItem, type PackInfo, readPack } from "../bridge";
import { loadError } from "./errors";
import {
  type FolderEntry,
  indexEntries,
  MAX_FILES,
  MAX_MANIFEST_BYTES,
  MAX_MEDIA_BYTES,
  type PackFile,
} from "./files";
import { sha256Hex } from "./sha256";

/** A pack that passed validation and whose files all match their hashes. */
export interface LoadedPack {
  info: PackInfo;
  /** The picked files by relative path, kept so the viewer can show them. */
  files: ReadonlyMap<string, PackFile>;
}

export type LoadResult = { ok: true; pack: LoadedPack } | { ok: false; errors: ErrorItem[] };

export interface LoadProgress {
  /** Files hashed so far. */
  done: number;
  /** Files to hash. */
  total: number;
}

export interface LoadOptions {
  /** Called after each file is hashed. */
  onProgress?: (progress: LoadProgress) => void;
}

/** Reads, validates and hash-checks the pack in a picked folder. */
export async function loadPack(
  entries: readonly FolderEntry[],
  options: LoadOptions = {},
): Promise<LoadResult> {
  if (entries.length > MAX_FILES) {
    return {
      ok: false,
      errors: [
        loadError(
          "too_many_files",
          `The folder has ${entries.length} files. A pack folder should hold at most ${MAX_FILES}.`,
        ),
      ],
    };
  }

  const files = indexEntries(entries);

  const manifestFile = files.get("manifest.json");
  if (!manifestFile) {
    return {
      ok: false,
      errors: [
        loadError(
          "no_manifest",
          "There is no manifest.json at the top of this folder. Pick the folder that contains it.",
        ),
      ],
    };
  }
  if (manifestFile.size > MAX_MANIFEST_BYTES) {
    return {
      ok: false,
      errors: [
        loadError("manifest_too_large", "manifest.json is larger than 1 MB, which is not a pack."),
      ],
    };
  }

  let manifestText: string;
  try {
    manifestText = await manifestFile.text();
  } catch {
    return {
      ok: false,
      errors: [loadError("unreadable_file", "manifest.json could not be read.")],
    };
  }

  const validated = readPack(manifestText, [...files.keys()]);
  if (!validated.ok) {
    return { ok: false, errors: validated.errors };
  }
  const info = validated.value;

  const problems = await checkHashes(info, files, options);
  if (problems.length > 0) {
    return { ok: false, errors: problems };
  }
  return { ok: true, pack: { info, files } };
}

interface Expected {
  path: string;
  sha256: string;
}

function expectedFiles(info: PackInfo): Expected[] {
  return info.pairs.flatMap((pair) =>
    pair.variants.map((variant) => ({
      path: variant.media.path,
      sha256: variant.media.sha256,
    })),
  );
}

async function checkHashes(
  info: PackInfo,
  files: ReadonlyMap<string, PackFile>,
  options: LoadOptions,
): Promise<ErrorItem[]> {
  const expected = expectedFiles(info);
  const problems: ErrorItem[] = [];
  let done = 0;
  options.onProgress?.({ done, total: expected.length });

  for (const { path, sha256 } of expected) {
    const file = files.get(path);
    if (!file) {
      // The core already rejects a missing file. This guards against a file that vanished.
      problems.push(loadError("unreadable_file", `${path} could not be read.`));
    } else if (file.size > MAX_MEDIA_BYTES) {
      problems.push(loadError("media_too_large", `${path} is larger than 200 MB.`));
    } else {
      try {
        const actual = await sha256Hex(await file.arrayBuffer());
        if (actual !== sha256) {
          problems.push(
            loadError(
              "hash_mismatch",
              `${path} does not match the SHA-256 in the manifest. The file was changed or is not the one the pack was made with.`,
            ),
          );
        }
      } catch (error) {
        problems.push(
          loadError(
            error instanceof Error && error.message.includes("Web Crypto")
              ? "hashing_unavailable"
              : "unreadable_file",
            error instanceof Error && error.message.includes("Web Crypto")
              ? error.message
              : `${path} could not be read.`,
          ),
        );
      }
    }
    done += 1;
    options.onProgress?.({ done, total: expected.length });
  }
  return problems;
}
