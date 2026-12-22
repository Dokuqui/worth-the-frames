# Bridge: how the browser calls the Rust core

Status: implemented in `crates/wtf-core/src/bridge.rs` and `crates/wtf-wasm`. This is a proposal for the pilot and is open to revision.

The web app holds no rules. It calls the Rust core compiled to WebAssembly, passing JSON text in and getting JSON text back. The same rules therefore run in the browser, in tests and in the CLI (see [ADR 0003](adr/0003-rust-core-shared-via-wasm.md)).

```
apps/web (TypeScript)  ->  src/bridge.ts  ->  wtf-wasm  ->  wtf_core::bridge  ->  pack, policy
        types from schemas/wtf.bridge.v1.schema.json, generated from the Rust types
```

## Functions

| Function | Input | Result value |
|---|---|---|
| `versions()` | none | `Versions`: pack and report format identifiers and the core version |
| `readPack(manifest, paths)` | manifest text and the list of media paths that were provided | `PackInfo`: the validated pack, reduced to what the interface needs |
| `resolveSetting(input)` | `ResolveInput`: raw votes per pair, and timings if available | `SettingResolution`: candidate, reason, timing scope, verification |

`PackInfo` is deliberately smaller than the manifest. It leaves out the capture settings and the route, because the settings map would show which variant is which. The variant identifiers and the compared setting are still included because the app needs them to send votes back. **The interface must not show them before voting is complete.**

## One envelope for every result

A call never throws. It returns either a value or every problem found:

```json
{ "ok": true,  "value":  { } }
{ "ok": false, "errors": [ { "code": "capture_mismatch", "message": "..." } ] }
```

- `code` is stable and in `snake_case`. The interface can match on it. Pack errors and policy errors each have a `code()` method in Rust, and a test checks that the codes are distinct.
- `message` is for people and may change.
- Malformed input to the bridge itself gives the code `invalid_input`.

## Types

The shapes are described by [`schemas/wtf.bridge.v1.schema.json`](../schemas/wtf.bridge.v1.schema.json), generated from the Rust types. A test fails if the committed file drifts. The web build turns it into TypeScript types in `apps/web/src/generated`, so the browser and Rust cannot disagree about a field name.

After changing a bridge type, regenerate the schema:

```sh
UPDATE_SCHEMA=1 cargo test -p wtf-core --test bridge committed_bridge
```

## Building

```sh
cargo install wasm-bindgen-cli --version 0.2.130 --locked   # once; must match Cargo.toml exactly
pnpm install
pnpm build:wasm      # builds the core, runs wasm-bindgen, generates TypeScript types
```

`pnpm build:wasm` writes `apps/web/src/wasm` and `apps/web/src/generated`. Both are ignored by git, so run it after cloning and after any Rust change that touches the bridge. It stops with a clear message if the installed `wasm-bindgen` version does not match the one pinned in `Cargo.toml`.

When you update the `wasm-bindgen` crate, change three places together: the `=` pin in `Cargo.toml`, the version in `.github/workflows/ci.yml`, and your local CLI.

## Testing

- **Rust:** `crates/wtf-core/tests/bridge.rs` tests every bridge function natively.
- **TypeScript:** `apps/web/src/bridge.test.ts` loads the real compiled WebAssembly under Vitest, so it checks the actual boundary, not a mock.
