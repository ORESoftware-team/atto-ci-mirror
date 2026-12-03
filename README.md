# ah-blockchain-bitcoin.rs

Bitcoin network adapter for Atto Holdings.

## Mission and scope

Model UTXOs, fees, unsigned transaction construction and confirmations; use test networks and user-controlled signing. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-blockchain.rs](https://github.com/atto-holdings/ah-blockchain.rs)
- [ah-wallet.rs](https://github.com/atto-holdings/ah-wallet.rs)
- [ah-onchain-monitor.rs](https://github.com/atto-holdings/ah-onchain-monitor.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Checked integer fee arithmetic for testnet transaction sizing; no node or signing adapter. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-blockchain-bitcoin.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Implements Bitcoin-specific adapter under `ah-blockchain.rs`; wallet owns user review/signing boundary; currencies supplies network identity; monitor tracks confirmations and reorgs.

## Implementation baseline and next milestones

Design target: Bitcoin Signet integration; no claim of working mainnet operations.

Implement Signet-only read and unsigned transaction fixtures with vetted Rust libraries; verify addresses, fee units, UTXO selection and reorg handling; no key custody.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Bitcoin adapter. Blockchain contracts normalize results; wallet prepares user review; onchain monitor observes evidence.

### Representative scenario

A Signet UTXO disappears after a reorg; report updated state without executing a transfer.

### Next acceptance gate

Qualify vetted Rust libraries, testnet fixtures, UTXO/fee validation and reorg tests.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-data-connectors.rs](https://github.com/atto-xo/atto-xo-data-connectors.rs). Compare versioned external adapters, stable event IDs and reorganization-aware replay.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
