import type { PackInfo } from "../bridge";

interface PackSummaryProps {
  info: PackInfo;
  onReset: () => void;
}

function CheckIcon() {
  return (
    <svg width="12" height="12" viewBox="0 0 12 12" fill="none" aria-hidden="true">
      <path
        d="M2 6.5 4.75 9 10 3"
        stroke="currentColor"
        strokeWidth="1.75"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

/**
 * What the player sees after a pack loads.
 *
 * This screen is deliberately blind. It shows how many comparisons there are, but never which
 * settings they compare, the variant names, the scene names or any file path, because those
 * would tell the player which side is which before they have voted.
 */
export function PackSummary({ info, onReset }: PackSummaryProps) {
  const comparisons = info.pairs.length;
  const files = comparisons * 2;
  return (
    <section className="frame" aria-labelledby="pack-title">
      <div className="frame-head">
        <h2 id="pack-title">{info.title}</h2>
        <div className="chips">
          <span className="chip chip-ok">
            <CheckIcon />
            Valid, {files} files verified
          </span>
          <span className="chip chip-neutral">
            {info.redistributable ? "Shareable media" : "Local use only"}
          </span>
        </div>
      </div>

      <dl className="facts">
        <dt>Game</dt>
        <dd>
          {info.game_name}, build {info.game_build}
        </dd>
        <dt>Media license</dt>
        <dd>{info.media_license}</dd>
        <dt>Provenance</dt>
        <dd>{info.provenance}</dd>
      </dl>

      <p>
        {comparisons} {comparisons === 1 ? "comparison is" : "comparisons are"} ready. What each one
        changes stays hidden until you have voted.
      </p>

      <div className="actions">
        <button type="button" className="button-primary" disabled aria-describedby="start-hint">
          Start comparing
        </button>
        <button type="button" onClick={onReset}>
          Pick another folder
        </button>
      </div>
      <p id="start-hint" className="hint">
        The comparison screen is not built yet. For now this page only checks that your pack is
        sound.
      </p>
    </section>
  );
}
