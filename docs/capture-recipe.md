# Capture recipe

Status: **draft skeleton.** The details below are filled in during the capture spike. Anything marked TODO is not decided.

A comparison pack is only as good as its captures. A vote is useful only if the one declared setting is what the player actually sees changing.

## Requirements for a matched pair

- Same game build, scene and camera path for both variants.
- Same capture tool, codec, frame rate, resolution and exposure.
- Exactly one declared setting differs. Pairs that change more than one are rejected.
- Same playback cadence for both clips.

## Timing runs

- Benchmark runs are separate from the recordings, because capturing video changes performance.
- Three warm runs per variant, after a warmup period.
- Frame generation disabled.
- A single identified process and swap chain per run.
- Timing data is a process-filtered PresentMon CSV. The hardware, driver and resolution are recorded with it.

TODO: confirm the current PresentMon version, capture flags and CSV columns against its documentation before pinning anything.

## Open questions from the review

- Can volunteers reproduce the same camera path without custom tools?
- How often does preference change between static and moving scenes?

## Steps

TODO: written after the first capture spike.
