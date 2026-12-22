import type { ErrorItem } from "../bridge";
import type { LoadedPack, LoadProgress } from "../pack/loadPack";
import type { CoreStatus } from "./CoreStatusLine";
import { ErrorList } from "./ErrorList";
import { PackPicker } from "./PackPicker";
import { PackSummary } from "./PackSummary";

/** What the loader screen is showing. */
export type Screen =
  | { kind: "idle" }
  | { kind: "loading"; progress: LoadProgress | null }
  | { kind: "loaded"; pack: LoadedPack }
  | { kind: "failed"; errors: ErrorItem[] };

interface LoaderScreenProps {
  core: CoreStatus;
  screen: Screen;
  onPick: (files: File[]) => void;
  onReset: () => void;
}

export function LoaderScreen({ core, screen, onPick, onReset }: LoaderScreenProps) {
  const busy = core.state !== "ready" || screen.kind === "loading";

  return (
    <>
      {core.state === "failed" && (
        <ErrorList
          title="The core could not be loaded"
          errors={[{ code: "core_unavailable", message: core.message }]}
        />
      )}

      {screen.kind !== "loaded" && <PackPicker disabled={busy} onPick={onPick} />}

      {screen.kind === "loading" && (
        <p className="progress" role="status">
          {screen.progress
            ? `Checking files, ${screen.progress.done} of ${screen.progress.total}`
            : "Reading the folder"}
          <progress
            max={screen.progress?.total ?? 1}
            value={screen.progress?.done ?? 0}
            aria-label="Checking files"
          />
        </p>
      )}

      {screen.kind === "failed" && <ErrorList errors={screen.errors} />}
      {screen.kind === "loaded" && <PackSummary info={screen.pack.info} onReset={onReset} />}
    </>
  );
}
