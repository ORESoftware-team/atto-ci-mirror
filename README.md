# ah-bank-partners.rs

Banking partner integration boundary for Atto Holdings.

## Mission and scope

Normalize partner interfaces and sandbox adapters; reconcile external reports and handle retries. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-bank.rs](https://github.com/atto-holdings/ah-bank.rs)
- [ah-payment-rails.rs](https://github.com/atto-holdings/ah-payment-rails.rs)
- [ah-reconciliation.rs](https://github.com/atto-holdings/ah-reconciliation.rs)
- [ah-contracts.rs](https://github.com/atto-holdings/ah-contracts.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.
