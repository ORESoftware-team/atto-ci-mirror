# ah-wealth.rs

Atto Wealth product orchestration for Atto Holdings.

## Mission and scope

Coordinate portfolio and investment workflows with risk and suitability boundaries; no investment-service claims. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-portfolio.rs](https://github.com/atto-holdings/ah-portfolio.rs)
- [ah-investments.rs](https://github.com/atto-holdings/ah-investments.rs)
- [ah-wealth-risk.rs](https://github.com/atto-holdings/ah-wealth-risk.rs)
- [ah-assets.rs](https://github.com/atto-holdings/ah-assets.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

The default branch has a repository mission and architectural scope. The root `Cargo.toml` and standard `.github/workflows/ci.yml` were not found on `main` during the coverage audit. The capabilities above are planned, not verified working features. Next milestone: initialize the Rust 2024 crate, add domain-specific tests and wire verified CI.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Orchestrates portfolio visibility and diversification; portfolio computes positions, investments supplies external instrument records, assets defines identifiers, wealth-risk measures exposure; ledger owns financial obligations.

## Implementation baseline and next milestones

Design target: wealth software, not regulated advice, custody or investment execution.

Build synthetic multi-currency portfolio dashboards, transparent valuation timestamps and concentration reports; add suitability and legal gates before any advisory service.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
