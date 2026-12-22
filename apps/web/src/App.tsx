import { useEffect, useState } from "react";
import { loadCore, versions } from "./bridge";

type CoreStatus =
  | { state: "loading" }
  | { state: "ready"; packSchema: string; coreVersion: string }
  | { state: "failed"; message: string };

export function App() {
  const [core, setCore] = useState<CoreStatus>({ state: "loading" });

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

  return (
    <main className="shell">
      <h1>Worth the Frames?</h1>
      <p className="lead">
        How much performance are you willing to sacrifice for graphics you can actually appreciate?
      </p>
      <p>
        This project is at the proposal stage. The blind comparison pilot is not built yet, and this
        page shows no results.
      </p>
      <p className="status" role="status">
        {core.state === "loading" && "Loading the core..."}
        {core.state === "ready" &&
          `Core ${core.coreVersion} ready, pack format ${core.packSchema}.`}
        {core.state === "failed" && `The core could not be loaded: ${core.message}`}
      </p>
    </main>
  );
}
