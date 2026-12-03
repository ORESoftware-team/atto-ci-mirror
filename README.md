# ah-compliance.rs

Compliance workflow and evidence interfaces for Atto Holdings.

## Mission and scope

Track rule versions, review decisions and evidence; do not claim regulatory approval or automated legal compliance. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-audit.rs](https://github.com/atto-holdings/ah-audit.rs)
- [ah-privacy.rs](https://github.com/atto-holdings/ah-privacy.rs)
- [ah-underwriting.rs](https://github.com/atto-holdings/ah-underwriting.rs)
- [ah-fraud-detection.rs](https://github.com/atto-holdings/ah-fraud-detection.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

The root `Cargo.toml` and standard `.github/workflows/ci.yml` were not found on `main` during the coverage audit. The capabilities above are planned, not verified working features. Next milestone: initialize the Rust 2024 crate and add domain-specific tests and verified CI.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.
