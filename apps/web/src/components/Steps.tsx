const STEPS = [
  { id: "load", label: "Load pack" },
  { id: "compare", label: "Compare" },
  { id: "results", label: "Results" },
] as const;

export type StepId = (typeof STEPS)[number]["id"];

interface StepsProps {
  current: StepId;
}

/** The three stages of a session. Only the current one is available so far. */
export function Steps({ current }: StepsProps) {
  const currentIndex = STEPS.findIndex((step) => step.id === current);
  return (
    <nav aria-label="Progress">
      <ol className="steps">
        {STEPS.map((step, index) => (
          <li
            key={step.id}
            className="step"
            aria-current={index === currentIndex ? "step" : undefined}
          >
            <span className="step-number" aria-hidden="true">
              {index + 1}
            </span>
            <span>{step.label}</span>
            {index > currentIndex && <span className="visually-hidden"> (not available yet)</span>}
          </li>
        ))}
      </ol>
    </nav>
  );
}
