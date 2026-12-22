import type { ErrorItem } from "../bridge";

export type LoadErrorCode =
  | "no_manifest"
  | "manifest_too_large"
  | "media_too_large"
  | "too_many_files"
  | "unreadable_file"
  | "hash_mismatch"
  | "hashing_unavailable";

export function loadError(code: LoadErrorCode, message: string): ErrorItem {
  return { code, message };
}
