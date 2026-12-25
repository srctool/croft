# Croft

**Croft** is an open, modular desktop workspace. It starts empty, and you plant the tools you need as **sprouts**: small apps such as Farmhand (agent chat), Graft (Git), Tend (code), Pollen (API testing) and Greenhouse (devices), or ones anyone can write and share without a server. You set Croft up per kind of work as **fields**.

> [!NOTE]
> Croft is early software. The app runs on macOS today (Windows and Linux installers are being added) and the plugin API is `0.x`, so it can change between minor versions. Download it from the [latest release](https://github.com/srctool/croft/releases/latest). The first sprouts are in their own repositories; see the plans in [`plans/`](plans/) for the current milestone.

## Stack

A Rust host on **Tauri 2**, with UI from **Camouflage Web** (TypeScript, Lit 3) in its Material skin. Sprouts are sandboxed web views plus optional sidecar processes that speak JSON-RPC over stdio.

## Repository

| Path | Holds |
|---|---|
| `crates/croft-protocol` | the plugin API contract: types, schemas, JSON-RPC codec |
| `crates/croft-core` | the host's core, without Tauri |
| `crates/croft-cli` | the `croft` command (`mcp`, `action`, `serve`, `open`) |
| `crates/sprout` | `srctool-sprout`, the Rust SDK for sidecars |
| `crates/sprout-cli` | the `sprout` command for sprout authors |
| `packages/sprout` | `@srctool/sprout`, the TypeScript SDK |
| `packages/fake-host` | the in-memory plugin API for `sprout dev --browser` |
| `packages/shell` | the shell UI |
| `sprouts/sample-*` | sample sprouts |
| `docs/design` | the design docs, mirrored from the author's notes |
| `plans` | milestone plans and the progress ledger |

The Tauri app is `crates/croft-host`.

## Build

```sh
cargo test --workspace
corepack enable && pnpm install
pnpm -r build
pnpm lint
```

## Using plugin API v0

Plugin API v0 is published as git tags (the latest is `v0.8.1`) (the [changelog](crates/croft-protocol/CHANGELOG.md) lists what it holds). It isn't on crates.io or npm: v0 may change between minor versions until 1.0.

```toml
# Cargo.toml of a sidecar
croft-protocol = { git = "https://github.com/srctool/croft", tag = "v0.8.1" }
srctool-sprout = { git = "https://github.com/srctool/croft", tag = "v0.8.1" }
```

```sh
# The TypeScript SDK: a tarball on the GitHub release
pnpm add https://github.com/srctool/croft/releases/download/v0.8.1/srctool-sprout-0.8.1.tgz

# The sprout command, and the assets its dev server serves (the fake host is in them)
cargo install --git https://github.com/srctool/croft --tag v0.8.1 sprout-cli
curl -L https://github.com/srctool/croft/releases/download/v0.8.1/sprout-dev-assets-0.8.1.tgz | tar xz -C ~/.croft-dev-assets
sprout dev --browser . --assets ~/.croft-dev-assets
```

In a sprout's `sprout.toml`, declare `api = "^0.8"`.

## Design

Start with [`docs/design/00 - Overview.md`](docs/design/00%20-%20Overview.md). The host's development docs are in [`docs/design/05 - Host Development`](docs/design/05%20-%20Host%20Development/01%20-%20Requirements.md).

## License

Apache-2.0 ([`LICENSE`](LICENSE)). The names and logos of Croft and srctool's sprouts are trademarks; see [`TRADEMARKS.md`](TRADEMARKS.md).
