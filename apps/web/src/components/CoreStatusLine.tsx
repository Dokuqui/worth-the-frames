export type CoreStatus =
  | { state: "loading" }
  | { state: "ready"; packSchema: string; coreVersion: string }
  | { state: "failed"; message: string };

interface CoreStatusLineProps {
  core: CoreStatus;
}

export function CoreStatusLine({ core }: CoreStatusLineProps) {
  return (
    <p role="status">
      {core.state === "loading" && "Loading the core..."}
      {core.state === "ready" && `Core ${core.coreVersion} ready, pack format ${core.packSchema}.`}
      {core.state === "failed" && "The core is not loaded."}
    </p>
  );
}
