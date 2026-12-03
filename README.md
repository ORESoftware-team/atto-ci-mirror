# ah-formal-verification.rs

Formal assurance and property-based verification for Atto Holdings.

## Mission and scope

Prove bounded accounting conservation, checked arithmetic and authorization invariants; distinguish proofs from randomized testing. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-financial-core.rs](https://github.com/atto-holdings/ah-financial-core.rs)
- [ah-ledger.rs](https://github.com/atto-holdings/ah-ledger.rs)
- [ah-authorization.rs](https://github.com/atto-holdings/ah-authorization.rs)
- [ah-platform-conformance.rs](https://github.com/atto-holdings/ah-platform-conformance.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.
