# ah-bank-web.rs

Banking customer-facing web interface for Atto Holdings.

## Mission and scope

Provide accessible account and transaction experiences backed by authenticated APIs; never bypass domain validation. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-bank-api.rs](https://github.com/atto-holdings/ah-bank-api.rs)
- [ah-identity.rs](https://github.com/atto-holdings/ah-identity.rs)
- [ah-platform-sdk.rs](https://github.com/atto-holdings/ah-platform-sdk.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.
