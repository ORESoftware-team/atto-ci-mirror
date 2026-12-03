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

## Current implementation (December 3, 2026)

The default branch has a repository mission and architectural scope. The root `Cargo.toml` and standard `.github/workflows/ci.yml` were not found on `main` during the coverage audit. The capabilities above are planned, not verified working features. Next milestone: initialize the Rust 2024 crate, add domain-specific tests and wire verified CI.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns equity and warrant terms; cap-table owns aggregate reservations and ownership tracking; lending enforces the loan product rules; Financial coordinates agreements.

## Implementation baseline and next milestones

Design target: proposed minority participation, not issuance of securities.

Define exact basis-point/rational terms, dilution and expiry semantics, affiliate attribution and reservation integration; test the 100 bps ceiling.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
