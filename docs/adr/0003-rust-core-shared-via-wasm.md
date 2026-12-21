# 0003: A Rust core shared through WebAssembly, with a TypeScript UI

Status: accepted

## Context

Pack validation, vote resolution and timing analysis must behave identically in the browser, in a command-line pack linter and, later, in a desktop app or server. The interface needs browser media, canvas and file APIs, where the TypeScript ecosystem is strongest.

## Decision

- Put all rules in one pure Rust crate, `wtf-core`, with no I/O.
- Expose it to the browser through `wtf-wasm`, a narrow JSON-in, JSON-out bridge.
- Build the interface in TypeScript and React.
- Use no Node runtime outside the front-end build. There is no Node server.

## Consequences

- One source of truth for rules, so a pack cannot pass in one place and fail in another.
- Extra build setup for WebAssembly. The `wasm-bindgen` CLI version must match the crate version exactly, which is pinned in the workspace `Cargo.toml`.
- Contributors who only build packs need the CLI, not Rust knowledge.
- A Tauri desktop app can reuse the same core and the same UI later.
- A Rust-only front end (for example Leptos or Dioxus) stays a possible later change, since the core and pack format would not change.
