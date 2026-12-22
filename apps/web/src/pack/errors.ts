import type { ErrorItem } from "../bridge";

/**
 * Problems found while reading a folder in the browser. They use the same shape as the errors
 * from the Rust core, with codes that the core does not produce.
 */
export type LoadErrorCode =
  | "no_manifest"
  | "manifest_too_large"
  | "media_too_large"
  | "too_many_files"
  | "unreadable_file"
  | "hash_mismatch"
  | "hashing_unavailable";

/** Builds an error item with a web-level code. */
export function loadError(code: LoadErrorCode, message: string): ErrorItem {
  return { code, message };
}
