# ah-blockchain-ethereum.rs

Ethereum network adapter for Atto Holdings.

## Mission and scope

Model chain IDs, gas, nonces and transaction intents; distinguish token contracts and native assets. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-blockchain.rs](https://github.com/atto-holdings/ah-blockchain.rs)
- [ah-wallet.rs](https://github.com/atto-holdings/ah-wallet.rs)
- [ah-stablecoins.rs](https://github.com/atto-holdings/ah-stablecoins.rs)
- [ah-onchain-monitor.rs](https://github.com/atto-holdings/ah-onchain-monitor.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Sepolia chain-ID admission and checked maximum gas fee arithmetic; no signature or transaction validator. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-blockchain-ethereum.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Implements Ethereum-specific adapter under `ah-blockchain.rs`; wallet controls user signing; stablecoins supplies token metadata; monitor records confirmations; currencies distinguishes mainnet and Sepolia.

## Implementation baseline and next milestones

Design target: Sepolia integration, not mainnet execution.

Implement Sepolia-only read and unsigned transaction fixtures; verify chain IDs, nonce and fee units, token contract identity and reorgs; no private keys.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Ethereum adapter. Blockchain and asset registry define network/token identity; wallet and monitor consume observations.

### Representative scenario

A Sepolia request with mainnet chain ID or wrong token address must fail.

### Next acceptance gate

Test chain ID, nonce, fee, address and reorg behavior against synthetic or testnet evidence.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-event-streams.rs](https://github.com/atto-xo/atto-xo-event-streams.rs). Compare event ordering, duplicate detection and finalized versus provisional observations.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
