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

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.
