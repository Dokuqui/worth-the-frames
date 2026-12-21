# Policy: how votes become a setting recommendation

Status: implemented in `crates/wtf-core/src/policy`. The rules below are a proposal for the pilot and are open to revision once there is data. Rows marked *provisional* depend on open questions.

The policy module turns votes and, optionally, timing summaries into one of two things for each setting: a candidate variant with a reason, or "unresolved" with a reason. It never predicts a combined FPS and never marks a result as verified (see [ADR 0002](adr/0002-no-extrapolated-fps.md)).

## Vocabulary

- **Variant:** one side of a pair, such as `high` or `ultra`, referenced by an opaque ID.
- **Pair:** two variants of one setting in one matched scene. A setting normally has one pair per scene.
- **Order:** which variant was shown on the left. `straight` means the first variant was on the left, `swapped` means it was on the right.
- **Vote:** a raw screen choice (`left`, `right`, `tie`) plus the order shown. Normalizing it gives a variant or a tie, independent of screen position.

## Normalization

| Raw choice | Order | Normalized |
|---|---|---|
| left | straight | first variant |
| right | swapped | first variant |
| right | straight | second variant |
| left | swapped | second variant |
| tie | any | tie |

The same underlying preference therefore survives a left/right swap.

## Per pair

A pair is judged from its votes, which should be an initial vote plus at least one repeat shown in the opposite order.

| Votes | Result |
|---|---|
| Fewer than two, or not shown in both orders | `insufficient_votes` (unresolved) |
| Same variant every time | Preferred(variant) |
| Tie every time | Tie |
| Two different variants | `conflict` (unresolved) |
| A variant at least once and a tie at least once | `inconsistent` (unresolved) |

A single vote is never enough. The reversed repeat is the project's check against random clicking and side bias.

The last row is conservative. "Preferred once, tie once" is a weak signal, and treating it as a tie would let it trigger the cost rule. *Provisional:* revisit with pilot data.

## Per setting

All pairs of a setting must use the same two variants. Otherwise the input is an error.

| Pairs | Candidate | Reason |
|---|---|---|
| Any pair unresolved | none | the most severe pair reason (see order below) |
| Every pair prefers the same variant | that variant | `preference` |
| Some pairs prefer one variant, the rest tie | that variant | `preference_one_scene` *(provisional)* |
| Pairs prefer different variants | none | `scene_conflict` |
| Every pair ties, cheaper median and p99 no worse | cheaper variant | `tie_lower_cost` |
| Every pair ties, cheaper median but worse p99 | none | `mixed_tradeoff` |
| Every pair ties, timing missing for either variant | none | `no_timing` |
| Every pair ties, equal medians | none | `no_cost_difference` |
| No pairs at all | none | `insufficient_votes` |

When several pairs are unresolved, the reported reason is the most severe one, in this order: `conflict`, `inconsistent`, `insufficient_votes`. The result does not depend on the order in which pairs are listed.

`preference_one_scene` bears on the open question of whether preference differs between static and moving scenes. It keeps a preference seen in some scenes and a tie in the others, and does not claim the preference holds everywhere.

## Rules that always hold

- **A stated preference is never overridden by cost.** If someone prefers Ultra, the candidate is Ultra. Cost is reported by other modules.
- **Timing scope is kept.** If timing data is supplied, its scope (`reference` or `local`) is carried on the result.
- **Verification is always `unverified`.** Only a measured full-preset run, handled by the report module later, can verify a preset.
- **There is no field for a combined FPS.** The invalid state cannot be represented.

## Input errors

These are caller errors, not unresolved settings: identical variants in a pair, a vote for a variant that is not part of its pair, pairs of one setting with different variants, and a timing value that is not a finite number greater than zero.

## Tests

- `tests/policy.rs`: one test per row above, plus the error cases.
- `tests/policy_fixture.rs`: the synthetic shadows-tie fixture.
- `tests/policy_properties.rs`: swapping every side never changes the result, listing pairs in a different order never changes the result, and a candidate exists exactly when the reason is a resolved one.
