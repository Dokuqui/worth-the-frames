import type { PackInfo } from "../bridge";

interface PackSummaryProps {
  info: PackInfo;
  onReset: () => void;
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
  return (
    <section className="card">
      <h2>{info.title}</h2>
      <dl className="facts">
        <div>
          <dt>Game</dt>
          <dd>
            {info.game_name}, build {info.game_build}
          </dd>
        </div>
        <div>
          <dt>Media license</dt>
          <dd>{info.media_license}</dd>
        </div>
        <div>
          <dt>Redistributable</dt>
          <dd>{info.redistributable ? "Yes" : "No, local use only"}</dd>
        </div>
        <div>
          <dt>Provenance</dt>
          <dd>{info.provenance}</dd>
        </div>
      </dl>
      <p className="ready" role="status">
        The pack is valid. All {comparisons * 2} files match their checksums, and there{" "}
        {comparisons === 1 ? "is 1 comparison" : `are ${comparisons} comparisons`} ready.
      </p>
      <p className="hint">
        What each comparison changes stays hidden until you have voted. The comparison screen is not
        built yet, so for now this page only checks that your pack is sound.
      </p>
      <button type="button" onClick={onReset}>
        Pick another folder
      </button>
    </section>
  );
}
