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

Simulation-only wealth capability gate, denying live trading and custody. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-wealth.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Orchestrates portfolio visibility and diversification; portfolio computes positions, investments supplies external instrument records, assets defines identifiers, wealth-risk measures exposure; ledger owns financial obligations.

## Implementation baseline and next milestones

Design target: wealth software, not regulated advice, custody or investment execution.

Build synthetic multi-currency portfolio dashboards, transparent valuation timestamps and concentration reports; add suitability and legal gates before any advisory service.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
