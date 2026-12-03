# ah-financial.rs

Atto Financial product orchestration for Atto Holdings.

## Mission and scope

Coordinate lending and financing workflows while retaining distinct credit and accounting boundaries. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-lending.rs](https://github.com/atto-holdings/ah-lending.rs)
- [ah-underwriting.rs](https://github.com/atto-holdings/ah-underwriting.rs)
- [ah-credit-risk.rs](https://github.com/atto-holdings/ah-credit-risk.rs)
- [ah-ledger.rs](https://github.com/atto-holdings/ah-ledger.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

The default branch has a repository mission and architectural scope. The root `Cargo.toml` and standard `.github/workflows/ci.yml` were not found on `main` during the coverage audit. The capabilities above are planned, not verified working features. Next milestone: initialize the Rust 2024 crate, add domain-specific tests and wire verified CI.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.
