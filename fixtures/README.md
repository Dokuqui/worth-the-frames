# Fixtures

Synthetic test cases. The numbers and names are invented for testing and say nothing about real games or hardware. No real media exists for these manifests.

| File | Covers |
|---|---|
| `shadows-tie.json` | Two consistent ties choose the variant with the lower median interval, only because its p99 is no worse. The result is not verified locally and has no combined FPS. |
| `pack-manifest.json` | A valid two-pair pack manifest (`wtf.pack/v1`): one image pair and one video pair of the same setting. The loader tests copy it and break one rule at a time. |

`shadows-tie.json` is used by `crates/wtf-core/tests/policy_fixture.rs`. Its flat `normalized_votes` list is read as the votes of one pair: the first vote in the straight order and the second as its reversed repeat. The fixture does not record the order, so the test supplies it.

`pack-manifest.json` is used by `tests/pack.rs`, `tests/pack_policy.rs` and `tests/pack_schema.rs`. See [docs/pack-format.md](../docs/pack-format.md).

## Acceptance cases

| Case | Status |
|---|---|
| Choosing the same setting after reversing left and right keeps the preference consistent. | Covered by `tests/policy.rs` and a property test in `tests/policy_properties.rs`. |
| A repeated pair with opposite preferences marks the setting unresolved. | Covered by `tests/policy.rs` (`conflict`). |
| Two captures that change both shadows and resolution are rejected before display. | Covered by `tests/pack.rs` (`a_pair_that_changes_shadows_and_resolution_is_rejected`). |
| Runs that come only from another GPU keep the reference label and leave local performance unknown. | Partly: the policy keeps the timing scope on its result. The full case belongs to the metrics and report modules. |
