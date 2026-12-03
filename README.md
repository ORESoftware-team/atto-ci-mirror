# ah-equity.rs

Equity instrument and ownership domain for Atto Holdings.

## Mission and scope

Model instrument identity, issuance events and ownership changes without conflating equity with cash balances. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-cap-table.rs](https://github.com/atto-holdings/ah-cap-table.rs)
- [ah-assets.rs](https://github.com/atto-holdings/ah-assets.rs)
- [ah-contracts.rs](https://github.com/atto-holdings/ah-contracts.rs)
- [ah-audit.rs](https://github.com/atto-holdings/ah-audit.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.
