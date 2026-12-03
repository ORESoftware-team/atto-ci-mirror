# ah-platform-conformance.rs

Cross-repository conformance harness for Atto Holdings.

## Mission and scope

Test conservation, authentication, payment lifecycle and failure/retry contracts. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-financial-core.rs](https://github.com/atto-holdings/ah-financial-core.rs)
- [ah-ledger.rs](https://github.com/atto-holdings/ah-ledger.rs)
- [ah-platform-sandbox.rs](https://github.com/atto-holdings/ah-platform-sandbox.rs)
- [ah-formal-verification.rs](https://github.com/atto-holdings/ah-formal-verification.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024 for Rust code; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add repository-specific invariant and integration tests; apply organization checks to non-Cargo repositories.

## Current implementation (December 3, 2026)

A Rust 2024 conformance crate with a checked-money, lending, ledger and authorization integration scenario. It uses copied source modules; independently versioned dependencies and exact-source CI verification remain necessary.

Root Cargo manifest and local CI configuration are present on `main`. CI includes tracked Python-artifact rejection; execution and complete coverage are not established by this audit.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.
