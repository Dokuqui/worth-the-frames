import { useCallback, useEffect, useRef, useState } from "react";
import { loadCore, versions } from "./bridge";
import { AppFrame } from "./components/AppFrame";
import type { CoreStatus } from "./components/CoreStatusLine";
import { LoaderScreen, type Screen } from "./components/LoaderScreen";
import { entriesFromFileList } from "./pack/files";
import { loadPack } from "./pack/loadPack";

export function App() {
  const [core, setCore] = useState<CoreStatus>({ state: "loading" });
  const [screen, setScreen] = useState<Screen>({ kind: "idle" });
  // Each pick gets a number, so a slow result from an earlier pick is ignored.
  const latestPick = useRef(0);

  useEffect(() => {
    let cancelled = false;
    loadCore()
      .then(() => {
        const result = versions();
        if (cancelled) return;
        setCore(
          result.ok
            ? {
                state: "ready",
                packSchema: result.value.pack_schema,
                coreVersion: result.value.core_version,
              }
            : { state: "failed", message: result.errors[0]?.message ?? "Unknown error" },
        );
      })
      .catch((error: unknown) => {
        if (!cancelled) {
          setCore({
            state: "failed",
            message: error instanceof Error ? error.message : String(error),
          });
        }
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const handlePick = useCallback((files: File[]) => {
    latestPick.current += 1;
    const pick = latestPick.current;
    setScreen({ kind: "loading", progress: null });

    loadPack(entriesFromFileList(files), {
      onProgress: (progress) => {
        if (pick === latestPick.current) {
          setScreen({ kind: "loading", progress });
        }
      },
    })
      .then((result) => {
        if (pick !== latestPick.current) return;
        setScreen(
          result.ok
            ? { kind: "loaded", pack: result.pack }
            : { kind: "failed", errors: result.errors },
        );
      })
      .catch((error: unknown) => {
        if (pick !== latestPick.current) return;
        setScreen({
          kind: "failed",
          errors: [
            {
              code: "internal",
              message: error instanceof Error ? error.message : String(error),
            },
          ],
        });
      });
  }, []);

  const handleReset = useCallback(() => {
    latestPick.current += 1;
    setScreen({ kind: "idle" });
  }, []);

  return (
    <AppFrame core={core} step="load">
      <h1 className="headline">
        How much performance are you willing to sacrifice for graphics you can actually appreciate?
      </h1>
      <LoaderScreen core={core} screen={screen} onPick={handlePick} onReset={handleReset} />
    </AppFrame>
  );
}
