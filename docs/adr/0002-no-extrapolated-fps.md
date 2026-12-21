# 0002: Never extrapolate a combined FPS

Status: accepted

## Context

Per-setting gains rarely add up, and results from another GPU do not transfer to a player's machine. A confident but wrong FPS number would damage trust in everything else.

## Decision

- The data model has no field for a predicted total. A combined result exists only as `measured_full_run`, which can be set only from a real measurement of the whole preset.
- Every timing result carries a scope, `reference` or `local`, and its provenance.
- A preset is shown as verified only after a matching local full run.

## Consequences

- Mixed presets show performance as unknown until measured.
- Reports are less impressive, but they cannot be wrong in this way.
- Rust types in `wtf-core` should make the invalid state unrepresentable, for example with an `Option` that only the measurement path can fill.
