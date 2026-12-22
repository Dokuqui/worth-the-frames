# Contributing

Thanks for your interest. The project is at an early stage, so the most useful contributions right now are feedback on the design, careful bug reports and, later, comparison packs.

## Before you start

- Read the [README](README.md) and [docs/architecture.md](docs/architecture.md).
- For anything larger than a small fix, open an issue first so we can agree on the approach.
- Decisions that shape the project are recorded in [docs/adr](docs/adr). Proposals to change one should be a new ADR.

## Development setup

See the Development section of the [README](README.md). Before opening a pull request, run:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check

pnpm install
pnpm build:wasm
pnpm lint
pnpm typecheck
pnpm test
pnpm build
```

## Pull requests

- Branch from `main` and use names like `feat/policy-tie-rule` or `fix/csv-header-check`.
- Use [Conventional Commits](https://www.conventionalcommits.org/) for the PR title, for example `feat(core): add tie rule`. PRs are squash-merged, so the title becomes the commit message.
- Keep one concern per PR and add or update tests with the change.
- Rules that decide votes, ties or verification states must have a test that names the acceptance case it covers.

## Project rules that tests must protect

- A combined FPS is never predicted from per-setting results.
- A resolved choice does not change when the left and right sides are swapped.
- Pairs that differ in more than one declared setting are rejected before display.
- Reference data and local data stay labeled and separate.

## Comparison packs

Packs are not accepted yet. When they are, a submission needs provenance, a matching scene and encoding, timing metadata and a blind side-swap check. The rights rules in [ASSETS.md](ASSETS.md) apply. Never attach footage you do not have the right to share.

## Security

Do not report vulnerabilities in public issues. See [SECURITY.md](SECURITY.md).

## Conduct

By taking part you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
