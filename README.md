# ah-payment-rails.rs

Payment rail abstraction and sandbox adapters for Atto Holdings.

## Mission and scope

Normalize rail capabilities, statuses, retry semantics and external references without pretending settlement is final. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-pay.rs](https://github.com/atto-holdings/ah-pay.rs)
- [ah-bank-partners.rs](https://github.com/atto-holdings/ah-bank-partners.rs)
- [ah-settlement.rs](https://github.com/atto-holdings/ah-settlement.rs)
- [ah-platform-sandbox.rs](https://github.com/atto-holdings/ah-platform-sandbox.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.
