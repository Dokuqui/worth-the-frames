import type { ErrorItem } from "../bridge";

interface ErrorListProps {
  errors: readonly ErrorItem[];
  /** The heading. Defaults to the text for a folder that cannot be used. */
  title?: string;
}

/** What to do about the problems people are most likely to meet. */
const FIXES: Readonly<Record<string, string>> = {
  no_manifest: "Pick the folder that directly contains manifest.json.",
  missing_media: "Add the missing file next to the manifest, at the path it names.",
  hash_mismatch: "Restore the original file, or build the pack again so the checksum matches.",
  parse: "Check that manifest.json is valid JSON and follows the pack format.",
  unsupported_schema: "This app reads wtf.pack/v1 packs. Rebuild the pack in that format.",
  capture_mismatch: "Capture both versions of the comparison with the same settings except one.",
  undeclared_difference: "Both versions may differ only in the setting the comparison names.",
};

/** Every problem found with a folder. Messages are plain text, so React escapes them. */
export function ErrorList({
  errors,
  title = "This folder cannot be used as a pack",
}: ErrorListProps) {
  return (
    <section className="frame frame-error" role="alert">
      <h2>{title}</h2>
      <p>
        {errors.length === 1 ? "One problem was" : `${errors.length} problems were`} found. Fix{" "}
        {errors.length === 1 ? "it" : "them"} and pick the folder again.
      </p>
      <ul className="errors">
        {errors.map((error, index) => {
          const fix = FIXES[error.code];
          return (
            // The list is rebuilt on every load, so the index is a stable key here.
            // biome-ignore lint/suspicious/noArrayIndexKey: errors have no unique id
            <li key={`${error.code}-${index}`}>
              <code className="error-code">{error.code}</code>
              <span>{error.message}</span>
              {fix && <span className="error-fix">{fix}</span>}
            </li>
          );
        })}
      </ul>
    </section>
  );
}
