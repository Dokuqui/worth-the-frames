# Architecture

Status: proposal. Everything here is open to revision after the pilot.

## Goal

Test one question with the smallest possible build: after a blind comparison, do people change their graphics settings? The first version is a static browser application. A reviewer prepares media and timings separately. Comparison and scoring run locally, with no service.

## Shape

```
          +--------------------------+
          |      wtf-core (Rust)     |
          | schema, loader, metrics, |
          |     policy, report       |
          +------------+-------------+
                       |
      +----------------+----------------+-----------------+
      |                |                |                 |
  wtf-wasm          wtf-cli         (later)           (later)
  browser           pack lint       Tauri desktop     Axum server
      |
   apps/web (TypeScript + React)
```

All rules that must be trustworthy live in `wtf-core`, which does no I/O. The browser, the CLI and any later desktop or server code run the same validation and the same decisions.

## Components

| Component | Responsibility |
|---|---|
| loader | Validate the pack manifest, media keys, timing provenance and allowed differences. The manifest part is implemented as the `pack` module, see [pack-format.md](pack-format.md). Timing provenance comes with the metrics module. |
| viewer | Show matched media at native size, randomize positions and record blind votes. Lives in the web app. |
| metrics | Parse timing rows and summarize repeated warm runs. |
| policy | Normalize sides, resolve votes and mark uncertain trade-offs. Implemented, see [policy.md](policy.md). |
| report | Export candidate settings and attach whole-preset measurements if supplied. |

## Data flow

| From | To | Payload |
|---|---|---|
| loader | viewer | Opaque variant IDs and matched media |
| loader | metrics | Timing files, profile and device metadata |
| viewer | policy | Votes resolved to variant IDs |
| metrics | policy | Median and p99 intervals per variant and hardware scope |
| policy | report | Candidate settings with reasons and uncertainty |
| metrics | report | Independent whole-preset result, when available |

## Records

- **Pair:** `pair_id`, `game_build`, `route`, `setting_key`, `variants`, `context`. Both variants share a capture configuration except for the declared setting.
- **Run:** `variant_id`, `device_label`, `driver`, `resolution`, `settings`, `warmup`, `intervals_ms`. One identified process and swap chain per run, with frame generation disabled.
- **Vote:** `pair_id`, `order`, `choice`, `repeat_index`. Stores the revealed variant ID or a tie, independent of screen position.
- **Preset:** `choices`, `unresolved`, `timing_scope`, `measured_full_run`. No extrapolated combined gain.

## Processing rules

1. Both clips use the same playback cadence. Benchmark runs are kept separate from recordings. Timing data stays hidden until voting is complete.
2. `MsBetweenPresents` is treated as an application presentation interval. It does not measure displayed-frame duration. Missing and nonpositive samples are excluded and counted. Per run, compute the median and the nearest-rank p99, then take the median of each statistic across three warm runs.
3. An unambiguous repeated preference is kept. On consistent ties, choose the lower median interval only when p99 is no worse. Conflicting choices or mixed performance trade-offs stay unresolved.
4. A final preset is compared with the target using fresh local runs. Reference hardware is shown separately.

## Boundaries

- **WASM bridge:** JSON strings in, JSON strings out. The bridge holds no rules. Implemented, see [bridge.md](bridge.md).
- **Storage:** votes and report state in browser storage. Media stays in the user-selected pack. Exports are versioned JSON without file paths.
- **Privacy:** no uploads. Data files only, media restricted to local files, process names removed from shared reports.

## Out of scope for the pilot

Automatic game configuration edits, cloud accounts and public rankings, real-time overlays, frame generation, multiple upscalers, a desktop app and a server. A desktop capture helper is considered only if contributors show that manual capture is the adoption bottleneck.

## Decisions

See [adr/](adr/).
