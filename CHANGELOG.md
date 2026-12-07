# Changelog

Releases of the `srctool/croft` repository. The plugin API's own changes are in [`crates/croft-protocol/CHANGELOG.md`](crates/croft-protocol/CHANGELOG.md), which comes first: a change to the contract is written there before anything uses it.

## v0.1.1, 2026-12-07: sidecar commands

A fix release for plugin API v0; the contract is unchanged, so `api = "^0.1"` keeps working.

- `srctool-sprout`: `Sprout::on_initialized`, so a Rust sidecar can register its commands when it starts.
- `sprout dev` and its assets: commands declared in the manifest are registered and run.

## v0.1.0, 2026-12-06: plugin API v0

The contract, the SDKs, the fake host and the `sprout` tools, for sprout tracks to build against. Nothing here is the desktop app yet (L1 and L2).

- **Rust crates** (by git tag): `croft-protocol`, `srctool-sprout`, `sprout-cli` (the `sprout` command).
- **npm package** (a tarball on the GitHub release): `@srctool/sprout`. The fake host is only in the dev assets.
- **`sprout dev` assets** (tarball on the release): the built fake host and SDK that `sprout dev --browser` serves; pass its folder with `--assets`.

See [Using plugin API v0](README.md#using-plugin-api-v0).
