# Asset policy

The [MIT License](LICENSE) covers the source code in this repository. It does **not** cover game media, screenshots, video clips or timing data. Those have their own owners and terms.

## What the repository contains

- **Code, schemas and docs:** MIT.
- **Synthetic fixtures** in `fixtures/`: invented test data, MIT.
- **The demo pack** in `packs/demo/`: procedural images made by `tools/generate-demo-pack.mjs`, released under CC0-1.0. They are not captured from a game.
- **Other packs and media:** none. Media is added only after its rights are confirmed (see below).

## Rules for packs and media

1. **Provenance is required.** Every pack states who captured the media, with which game build, settings and capture tool.
2. **Redistribution must be allowed.** Footage of a commercial game is not committed to this repository unless the publisher's terms clearly permit it. Otherwise the pack is local-only: you build it on your own machine and it never leaves it.
3. **A license is stated per pack.** Demo content that the project owns or creates can use a permissive content license such as CC BY 4.0 or CC0. The chosen license is recorded in the pack manifest and in this file.
4. **No personal data.** Timing files must not contain process names or paths that identify a person or machine. The tooling strips these from shared reports.

## Real game footage

A pack made from a real game stays in a local folder outside git, with `redistributable` set to `false`. The app reads it the same way, and nothing leaves your machine.

## Third-party names

Game titles, engine names and tool names mentioned in the docs belong to their respective owners. Mentioning them does not imply endorsement or affiliation.
