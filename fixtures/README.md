# Fixtures

Synthetic test cases. The numbers are invented for testing and say nothing about real games or hardware.

| File | Covers |
|---|---|
| `shadows-tie.json` | Two consistent ties choose the variant with the lower median interval, only because its p99 is no worse. The result is not verified locally and has no combined FPS. |

These files become regression tests for the `policy` module in `wtf-core`.

Acceptance cases still to be turned into fixtures:

1. Choosing the same setting after reversing left and right keeps the preference consistent.
2. A repeated pair with opposite preferences marks the setting unresolved.
3. Two captures that change both shadows and resolution are rejected before display.
4. Runs that come only from another GPU keep the reference label and leave local performance unknown.
