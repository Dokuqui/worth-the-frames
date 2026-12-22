# Bridge: how the browser calls the Rust core

Status: implemented in `crates/wtf-core/src/bridge.rs` and `crates/wtf-wasm`.

The web app holds no rules. It passes JSON text to the Rust core compiled to WebAssembly and gets JSON text back, so the browser, the tests and the CLI run the same rules ([ADR 0003](adr/0003-rust-core-shared-via-wasm.md)).

## Functions

| Function | Input | Result value |
|---|---|---|
| `versions()` | none | `Versions`: format identifiers and the core version |
| `readPack(manifest, paths)` | manifest text and the media paths provided | `PackInfo`: the validated pack, reduced to what the interface needs |
| `resolveSetting(input)` | `ResolveInput`: raw votes per pair, and timings if available | `SettingResolution`: candidate, reason, timing scope, verification |

`PackInfo` leaves out the capture settings and the route, because those would show which variant is which. It still carries variant IDs and the compared setting, which the app needs to send votes back. **The interface must not show them before voting is complete.**

## Results

A call never throws. It returns one of:

```json
{ "ok": true,  "value":  { } }
{ "ok": false, "errors": [ { "code": "capture_mismatch", "message": "..." } ] }
```

`code` is stable `snake_case` and safe to match on. `message` is for people and may change. Malformed input gives `invalid_input`.

## Types

[`schemas/wtf.bridge.v1.schema.json`](../schemas/wtf.bridge.v1.schema.json) is generated from the Rust types, and a test fails if it drifts. The web build turns it into TypeScript in `apps/web/src/generated`. To regenerate it:

```sh
UPDATE_SCHEMA=1 cargo test -p wtf-core --test bridge committed_bridge
```

## Building

```sh
cargo install wasm-bindgen-cli --version 0.2.130 --locked   # once
pnpm build:wasm
```

`pnpm build:wasm` writes `apps/web/src/wasm` and `apps/web/src/generated`, both ignored by git. Run it after cloning and after any change to the bridge. It stops if the CLI version differs from the pin in `Cargo.toml`. To update `wasm-bindgen`, change the `=` pin in `Cargo.toml`, the version in `.github/workflows/ci.yml`, and your local CLI together.

## Testing

`crates/wtf-core/tests/bridge.rs` tests each function natively. `apps/web/src/bridge.test.ts` runs the real compiled WebAssembly under Vitest.
