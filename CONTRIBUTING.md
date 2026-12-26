# Contributing

Thanks for helping. Croft is designed in notes first: read [`AGENTS.md`](AGENTS.md) (it applies to people too) and the design docs in `docs/design/` before starting.

- **Discuss first.** Open an issue before a change that isn't already a task in the current milestone.
- **Branches and pull requests.** Branch from `develop`, keep changes small, and open the pull request against `develop`. CI must pass on macOS, Windows and Linux.
- **Commits.** Conventional Commits (`feat(protocol): …`, `fix(cli): …`), each signed off for the [DCO](https://developercertificate.org/): `git commit -s`.
- **License headers.** Every source file starts with `SPDX-License-Identifier: Apache-2.0` and `Copyright (C) <year> Croft contributors`.
- **Dependencies.** Apache-2.0, MIT, BSD, ISC or MPL-2.0 only. Say why in the pull request.
- **Checks before a pull request:** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm lint`, `pnpm -r build`.
