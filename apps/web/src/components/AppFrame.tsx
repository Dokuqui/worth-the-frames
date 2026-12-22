import type { ReactNode } from "react";
import { type CoreStatus, CoreStatusLine } from "./CoreStatusLine";
import { type StepId, Steps } from "./Steps";

interface AppFrameProps {
  core: CoreStatus;
  step: StepId;
  children: ReactNode;
}

/** The page around every screen: header with the steps, the content, and a footer. */
export function AppFrame({ core, step, children }: AppFrameProps) {
  return (
    <div className="page">
      <header className="header">
        <p className="wordmark">Worth the Frames?</p>
        <Steps current={step} />
      </header>
      <main className="main">{children}</main>
      <footer className="footer">
        <CoreStatusLine core={core} />
        <p>Files stay on your machine.</p>
      </footer>
    </div>
  );
}
