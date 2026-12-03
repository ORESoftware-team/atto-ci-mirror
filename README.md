# ah-onchain-monitor.rs

Read-only on-chain event observation for Atto Holdings.

## Mission and scope

Track confirmations, reorgs and duplicate events; do not treat observation as final settlement. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-blockchain.rs](https://github.com/atto-holdings/ah-blockchain.rs)
- [ah-wallet.rs](https://github.com/atto-holdings/ah-wallet.rs)
- [ah-reconciliation.rs](https://github.com/atto-holdings/ah-reconciliation.rs)
- [ah-settlement.rs](https://github.com/atto-holdings/ah-settlement.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Checked confirmation count from caller-provided observations; reorgs and unknown heights fail closed. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-onchain-monitor.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns read-only observation and normalization of blockchain events; network adapters provide evidence; settlement and reconciliation compare confirmations with internal ledger; wallet consumes status.

## Implementation baseline and next milestones

Design target: read-only monitoring, not transaction execution or independent ledger authority.

Model confirmation levels, reorgs, duplicate events, stale observations and provider disagreement; add deterministic testnet fixtures.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
