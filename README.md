# Worth the Frames?

> How much performance are you willing to sacrifice for graphics you can actually appreciate?

Worth the Frames? is an open-source project for finding out which graphics settings are worth their cost. You compare two versions of the same game scene without knowing which settings are on. Afterwards, the app shows what each choice costs in frame time and builds a personal settings plan from your own preferences.

**Status: early.** The core rules, the pack loader and the loader screen work. The voting flow is next. The first goal is a small pilot that tests one question: do people change their graphics settings after a blind comparison?

## Principles

- **Blind first.** Labels and timings stay hidden until you have voted.
- **Votes follow variants, not screen sides.** A preference must survive a left/right swap.
- **No extrapolated FPS.** A combined preset is never predicted by adding up per-setting gains. It counts as verified only after a full measurement on matching hardware.
- **Reference is not local.** Results from another GPU are labeled as reference data. Your own performance stays unknown until you test it.
- **Local by default.** No uploads and no accounts. Media and timing files stay on your machine.

## How it is built

A single Rust core holds every rule that must be trustworthy: pack validation, vote resolution, the tie rule, timing analysis and report assembly. The same core runs in the browser through WebAssembly and in a native command-line tool. A TypeScript and React app provides the interface.

| Part | Path | Purpose |
|---|---|---|
| Core | `crates/wtf-core` | Pure logic with no I/O |
| WASM bindings | `crates/wtf-wasm` | Narrow JSON-in, JSON-out bridge for the browser |
| CLI | `crates/wtf-cli` | Pack builder and linter (binary name `wtf`) |
| Web app | `apps/web` | Static browser UI |
| Packs | `packs/` | The synthetic CC0 demo pack. Real game packs stay local |
| Tools | `tools/` | Demo pack generator, contrast check |
| Docs | `docs/` | Architecture, pack format, policy, bridge, web app, capture recipe, decision records |
| Schemas | `schemas/` | JSON Schema for packs and for the browser bridge, generated from the Rust types |

See [docs/architecture.md](docs/architecture.md) for details.

## Development

Requirements: the Rust toolchain from `rust-toolchain.toml` (via [rustup](https://rustup.rs)), Node 22 or newer, pnpm, and the `wasm-bindgen` CLI at the exact version pinned in `Cargo.toml`.

```sh
# Rust
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

# One-time: the CLI must match the crate version exactly (0.2.130 at the time of writing)
cargo install wasm-bindgen-cli --version 0.2.130 --locked

# Web
pnpm install
pnpm build:wasm      # builds the Rust core for the browser and generates TypeScript types
pnpm lint
pnpm typecheck
pnpm test
pnpm --filter @wtf/web dev
```

`pnpm build:wasm` has to run after cloning and after any change to the Rust bridge. See [docs/bridge.md](docs/bridge.md).

To try the app, run the dev server, choose **Choose a pack folder** and pick `packs/demo`. See [docs/web-app.md](docs/web-app.md).

## Roadmap

1. **Capture spike.** Produce one matched pair and check it blind.
2. **Policy.** Vote resolution and the tie rule, tested against the fixtures. Implemented, see [docs/policy.md](docs/policy.md).
3. **Pack loader.** Manifest validation and rejection of mismatched pairs. Implemented, see [docs/pack-format.md](docs/pack-format.md).
4. **Bridge.** The browser calls the Rust core as WebAssembly. Implemented, see [docs/bridge.md](docs/bridge.md).
5. **Viewer.** Loading a pack folder with a checksum check is implemented, see [docs/web-app.md](docs/web-app.md). The randomized blind comparison with a reversed repeat is next.
6. **Measurements and report.** PresentMon CSV import and preset export.
7. **Pilot.** 20 players. Later phases depend on the result.

Desktop app, community submissions and upscaler comparisons are deliberately deferred until the pilot shows they are worth building.

## Licenses

Code is released under the [MIT License](LICENSE). Game media, screenshots and timing data are **not** covered by that license. See [ASSETS.md](ASSETS.md).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).
