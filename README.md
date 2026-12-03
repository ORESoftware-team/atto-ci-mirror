# ah-blockchain-solana.rs

Solana network adapter for Atto Holdings.

## Mission and scope

Model accounts, instructions, fees and blockhash expiry; preserve network and signer boundaries. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-blockchain.rs](https://github.com/atto-holdings/ah-blockchain.rs)
- [ah-wallet.rs](https://github.com/atto-holdings/ah-wallet.rs)
- [ah-stablecoins.rs](https://github.com/atto-holdings/ah-stablecoins.rs)
- [ah-onchain-monitor.rs](https://github.com/atto-holdings/ah-onchain-monitor.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Inclusive last-valid-block-height predicate; no RPC or blockhash authentication. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-blockchain-solana.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Implements Solana-specific adapters under `ah-blockchain.rs`; wallet owns user approval, assets identifies token mints and networks, monitor tracks commitments.

## Implementation baseline and next milestones

Design target: Solana devnet adapter; no mainnet execution.

Implement devnet-only read and unsigned transaction fixtures, blockhash expiration, fee and mint validation, explicit commitment levels and failure tests.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
