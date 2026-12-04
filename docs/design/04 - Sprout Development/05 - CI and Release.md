---
tags: [croft, sprout-development, ci, release]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 05 - CI and Release

How a srctool sprout is checked on every change and released as signed `.sprout` files ([Distribution](../01%20-%20Foundations/09%20-%20Distribution.md)).

## CI (`.github/workflows/ci.yml`)

| Job | Runs on | Steps |
|---|---|---|
| `check` | macOS, Windows, Linux | `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`; `pnpm check` (Biome, `tsc`, Vitest); generated protocol types up to date |
| `e2e` | Linux (Chromium, WebKit), macOS (WebKit) | builds views and sidecar, `pnpm e2e` against the fake host, `axe-core` |
| `manifest` | Linux | `sprout validate`: schema, permissions used in code are declared, every view and command in `sprout.toml` exists |
| `licenses` | Linux | `cargo deny`, the JS license checker; fails on a license not allowed in [Conventions](03%20-%20Conventions.md) |
| `dco` | Linux | every commit signed off |
| `nightly-perf` | Linux, nightly | the large-input cases against the NFR budgets |
| `nightly-croft` | Windows, Linux, nightly | smoke tests inside real Croft |

**Required to merge:** `check` (3 OSes), `e2e`, `manifest`, `licenses`, `dco`.

## Versions

- SemVer, tag `v1.4.0`. Pre-releases `v1.5.0-beta.1` are published but not offered as updates unless the user opts in for that sprout.
- `api = "^1.0"` in `sprout.toml` is checked against the plugin API the code uses; raising it is a breaking change for users on older Croft, so it's called out in the changelog.

## Release (`.github/workflows/release.yml`, on a tag)

```mermaid
flowchart LR
    T["tag v1.4.0"] --> B["build sidecar for 5 targets"]
    B --> P["sprout pack per target"]
    P --> S["sprout sign (minisign key from CI secret)"]
    S --> R["GitHub Release: .sprout files, checksums, changelog"]
    R --> L["PR to the listings repo if the summary or key changed"]
```

| Target | Triple |
|---|---|
| macOS Apple silicon | `aarch64-apple-darwin` |
| macOS Intel | `x86_64-apple-darwin` |
| Windows | `x86_64-pc-windows-msvc` |
| Linux x64 | `x86_64-unknown-linux-gnu` |
| Linux ARM | `aarch64-unknown-linux-gnu` |

A sprout without a sidecar ships one `.sprout` for all platforms.

**Signing keys:** each sprout has its own minisign key. The secret key is a GitHub Actions secret in an environment that needs approval; a printed backup is kept offline. A leaked key is handled like Graft's runbook: revoke in the listing, publish a key-change notice, release with the new key (Release Runbook).

**macOS sidecars** are signed with the Developer ID and notarized inside the `.sprout`, so Gatekeeper doesn't block them when Croft starts them.

## Release checklist (in the release issue)

- [ ] Milestone's acceptance checks (`AC-n`) all pass.
- [ ] Changelog "Unreleased" moved under the version, with user-facing wording.
- [ ] NFR budgets re-checked on the reference machine.
- [ ] Manual checks: macOS in real Croft, VoiceOver and NVDA on new screens.
- [ ] Upgrade from the previous version keeps settings and project data.
- [ ] Permissions changed? The changelog says so, and Croft will ask again (ADR-31).
- [ ] Listing updated if the name, summary, screenshots or key changed.

## Hotfixes

Branch from the release tag, fix, tag `v1.4.1`; the same workflow builds and signs it. Security fixes get a GitHub advisory, and the listing shows "update recommended" until the fixed version is the latest.
