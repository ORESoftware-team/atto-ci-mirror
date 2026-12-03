# ah-investments.rs

Investment instruments and lifecycle for Atto Holdings.

## Mission and scope

Model orders, holdings and instrument lifecycle with explicit execution and valuation boundaries. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-assets.rs](https://github.com/atto-holdings/ah-assets.rs)
- [ah-portfolio.rs](https://github.com/atto-holdings/ah-portfolio.rs)
- [ah-wealth.rs](https://github.com/atto-holdings/ah-wealth.rs)
- [ah-private-credit.rs](https://github.com/atto-holdings/ah-private-credit.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

The default branch has a repository mission and architectural scope. The root `Cargo.toml` and standard `.github/workflows/ci.yml` were not found on `main` during the coverage audit. The capabilities above are planned, not verified working features. Next milestone: initialize the Rust 2024 crate, add domain-specific tests and wire verified CI.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns adapter contracts for future investment providers; portfolio consumes normalized positions and valuation facts; reconciliation compares external and internal records; Wealth orchestrates approved displays.

## Implementation baseline and next milestones

Design target: no trading, securities custody or investment solicitation.

Implement mock provider, instrument mapping, corporate action events and stale-data tests; require licensing and partner approval before execution.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
