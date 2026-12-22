import type { ErrorItem } from "../bridge";

interface ErrorListProps {
  errors: readonly ErrorItem[];
}

/** Every problem found with a folder. Messages are plain text, so React escapes them. */
export function ErrorList({ errors }: ErrorListProps) {
  return (
    <section className="card card-error" role="alert">
      <h2>This folder cannot be used as a pack</h2>
      <p>
        {errors.length === 1 ? "One problem was" : `${errors.length} problems were`} found. Fix{" "}
        {errors.length === 1 ? "it" : "them"} and pick the folder again.
      </p>
      <ul className="errors">
        {errors.map((error, index) => (
          // The list is rebuilt on every load, so the index is a stable key here.
          // biome-ignore lint/suspicious/noArrayIndexKey: errors have no unique id
          <li key={`${error.code}-${index}`}>
            <code>{error.code}</code> {error.message}
          </li>
        ))}
      </ul>
    </section>
  );
}
