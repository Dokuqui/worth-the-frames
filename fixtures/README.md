# Fixtures

Synthetic test cases. The numbers are invented for testing and say nothing about real games or hardware.

| File | Covers |
|---|---|
| `shadows-tie.json` | Two consistent ties choose the variant with the lower median interval, only because its p99 is no worse. The result is not verified locally and has no combined FPS. |

`shadows-tie.json` is used by `crates/wtf-core/tests/policy_fixture.rs`. Its flat `normalized_votes` list is read as the votes of one pair: the first vote in the straight order and the second as its reversed repeat. The fixture does not record the order, so the test supplies it.

## Acceptance cases

| Case | Status |
|---|---|
| Choosing the same setting after reversing left and right keeps the preference consistent. | Covered by `tests/policy.rs` and a property test in `tests/policy_properties.rs`. |
| A repeated pair with opposite preferences marks the setting unresolved. | Covered by `tests/policy.rs` (`conflict`). |
| Two captures that change both shadows and resolution are rejected before display. | Not yet. Belongs to the pack loader. |
| Runs that come only from another GPU keep the reference label and leave local performance unknown. | Partly: the policy keeps the timing scope on its result. The full case belongs to the metrics and report modules. |
